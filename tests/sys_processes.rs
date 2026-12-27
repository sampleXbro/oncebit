//! Locks and session files between running processes. The regular tests start this program several
//! times; the ignored ones mix it with AgentsMesh:
//! `ONCEBIT_AGENTSMESH_CLI=AGENTSMESH/dist/cli.js cargo test --test sys_processes -- --include-ignored`
mod common;

use common::{TempDir, set_age};
use oncebit::js::{Json, parse_json, to_json};
use oncebit::lessons::graph::lock::acquire_lessons_lock;
use oncebit::lessons::session::store::{SeenWrite, read_seen_store, update_seen_store};
use oncebit::sys::lock::state::{LockState, inspect};
use oncebit::sys::lock::{HeldLock, LockError, LockOptions, acquire};
use oncebit::sys::{env, fs, path::dirname};
use std::fs::File;
use std::io::{BufRead, BufReader, Write, stdin};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::{scope, sleep, spawn};
use std::time::{Duration, Instant};

const LOCK: &str = ".x.lock";
/// Holds the folder of the test in a process that this program started.
const PEER: &str = "ONCEBIT_PEER";
const PATIENCE: Duration = Duration::from_secs(300);

// ------------------------------------------------------------------------------------ other processes

fn take(dir: &str, retries: usize, stale_ms: i64) -> Result<HeldLock, LockError> {
    acquire(&format!("{dir}/{LOCK}"), &LockOptions {
        label: "test lock",
        retries,
        retry_delay_ms: 1,
        max_retry_delay_ms: 8,
        stale_ms,
        on_wait: &|_| {},
        wait_notice_ms: 2_000,
    })
}

/// Does one thing with the files in `dir` and answers. `sys_peer.mts` does the same.
fn obey(dir: &str, held: &mut Option<HeldLock>, line: &str) -> Result<String, Box<dyn std::error::Error>> {
    let file = |name: &str| format!("{dir}/{name}");
    // Nobody works for long here, and `count_together` tells why a lock can be left without an owner.
    let patient = || take(dir, 1_000_000, 5_000);
    let answer = match line.split(' ').collect::<Vec<_>>()[..] {
        ["take", retries, stale_ms] => {
            *held = Some(take(dir, retries.parse()?, stale_ms.parse()?)?);
            "taken"
        }
        ["lessons"] => {
            *held = Some(acquire_lessons_lock(dir, None)?);
            "taken"
        }
        ["held"] => return Ok(held.as_ref().unwrap().is_held().to_string()),
        ["release"] => {
            held.take().unwrap().release();
            "released"
        }
        // Only the lock keeps two processes from reading the same number.
        ["add", rounds] => {
            let mut left: usize = rounds.parse()?;
            while left > 0 {
                let mine = patient()?;
                let count: usize = fs::read_text(&file("counter"))?.parse()?;
                // As before every write to the graph: a lock can be lost.
                if mine.is_held() {
                    fs::write_text(&file("counter"), &(count + 1).to_string())?;
                    left -= 1;
                }
            }
            "added"
        }
        ["crash"] => {
            let _mine = patient()?;
            std::process::exit(9)
        }
        ["see", ref ids @ ..] => {
            for id in ids {
                update_seen_store(&file("seen/s.json"), |latest| Some(match latest.stamps.clone() {
                    Some(mut stamps) => {
                        stamps.insert(*id, 1.0);
                        SeenWrite::Stamps(stamps)
                    }
                    None => SeenWrite::Ids(latest.ids.iter().cloned().chain([id.to_string()]).collect()),
                }));
                // A recall writes once. Without a pause one process keeps the lock for all its ids, and on a slow computer
                // the others wait longer than the two seconds after which they go on without it.
                sleep(Duration::from_millis(10));
            }
            "seen"
        }
        _ => panic!("{line}"),
    };
    Ok(answer.into())
}

/// Not a test, but the main function of the processes that `Peer::oncebit` starts.
#[test]
fn worker() {
    let Ok(dir) = std::env::var(PEER) else { return };
    let mut held = None;
    for line in stdin().lines() {
        let answer = obey(&dir, &mut held, &line.unwrap()).unwrap_or_else(|error| error.to_string());
        println!("\n> {answer}");
    }
}

/// A process that does what it is told.
struct Peer {
    process: Child,
    orders: ChildStdin,
    answers: Receiver<String>,
    errors: String,
}

type Start = fn(&TempDir) -> Peer;

const FOUR: [Start; 4] = [Peer::oncebit; 4];

impl Peer {
    fn oncebit(dir: &TempDir) -> Self {
        let mut program = Command::new(std::env::current_exe().unwrap());
        program.args(["worker", "--exact", "--nocapture"]);
        Self::start(program, dir)
    }

    fn agentsmesh(dir: &TempDir) -> Self {
        let cli = std::env::var("ONCEBIT_AGENTSMESH_CLI").expect("the dist/cli.js of an AgentsMesh checkout");
        let mut program = Command::new("node");
        program.args(["--import", "tsx", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sys_peer.mts")]);
        program.current_dir(dirname(&dirname(&cli)));
        Self::start(program, dir)
    }

    fn start(mut program: Command, dir: &TempDir) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let errors = dir.join(&format!("stderr-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        program.env(PEER, dir.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(File::create(&errors).unwrap());
        let mut process = program.spawn().unwrap();
        let output = BufReader::new(process.stdout.take().unwrap());
        let (send, answers) = channel();
        // The test program prints lines of its own too.
        spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if let Some(answer) = line.strip_prefix("> ") {
                    let _ = send.send(answer.to_string());
                }
            }
        });
        Self { orders: process.stdin.take().unwrap(), process, answers, errors }
    }

    fn pid(&self) -> u32 {
        self.process.id()
    }

    fn tell(&mut self, order: &str) {
        writeln!(self.orders, "{order}").unwrap();
    }

    fn answer(&self) -> String {
        let answer = self.answers.recv_timeout(PATIENCE);
        answer.unwrap_or_else(|e| panic!("no answer ({e}): {}", std::fs::read_to_string(&self.errors).unwrap()))
    }

    fn ask(&mut self, order: &str) -> String {
        self.tell(order);
        self.answer()
    }

    /// Ends the process and collects it: one that nobody collected still counts as running.
    fn kill(&mut self) {
        let _ = self.process.kill();
        self.process.wait().unwrap();
    }

    /// Dies while it has the lock.
    fn crash(mut self) {
        self.tell("crash");
        self.process.wait().unwrap();
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.kill();
    }
}

// ------------------------------------------------------------------------------------- two processes

/// What there is of the lock, with folders that were set aside.
fn names(dir: &TempDir) -> Vec<String> {
    fs::list_dir(&dir.path()).unwrap().into_iter().filter(|name| name.contains(LOCK)).collect()
}

fn busy(holder: &Peer) -> String {
    format!("currently held by {}:pid {} (running ", env::host_name(), holder.pid())
}

fn a_held_lock_keeps_others_out(holder: Start, waiter: Start) {
    let dir = TempDir::of_agentsmesh();
    let (mut holder, mut waiter) = (holder(&dir), waiter(&dir));
    assert_eq!(holder.ask("take 0 60000"), "taken");
    let refused = waiter.ask("take 0 60000");
    assert!(refused.starts_with(&format!("Could not acquire test lock at {}/{LOCK}", dir.path())) && refused.contains(&busy(&holder)), "{refused}");
    waiter.tell("take 1000000 60000");
    assert!(waiter.answers.recv_timeout(Duration::from_millis(40)).is_err());
    assert_eq!(holder.ask("held"), "true");
    assert_eq!(holder.ask("release"), "released");
    assert_eq!(waiter.answer(), "taken");
    assert_eq!(waiter.ask("release"), "released");
    assert_eq!(names(&dir), [""; 0]);
}

fn the_lock_of_a_dead_process_is_free(holder: Start, waiter: Start) {
    let dir = TempDir::of_agentsmesh();
    let (mut holder, mut waiter) = (holder(&dir), waiter(&dir));
    assert_eq!(holder.ask("take 0 60000"), "taken");
    holder.kill();
    assert_eq!(names(&dir), [LOCK]);
    assert_eq!(waiter.ask("take 0 60000"), "taken");
    assert_eq!(waiter.ask("held"), "true");
    assert_eq!(waiter.ask("release"), "released");
    assert_eq!(names(&dir), [""; 0]);
}

fn an_old_lock_passes_on_and_its_holder_sees_it(holder: Start, waiter: Start) {
    let dir = TempDir::of_agentsmesh();
    let (mut holder, mut waiter) = (holder(&dir), waiter(&dir));
    assert_eq!(holder.ask("take 0 60000"), "taken");
    sleep(Duration::from_millis(30));
    assert_eq!(waiter.ask("take 0 20"), "taken");
    assert_eq!(holder.ask("held"), "false");
    assert_eq!(holder.ask("release"), "released");
    assert_eq!(waiter.ask("held"), "true");
    assert!(holder.ask("take 0 60000").contains(&busy(&waiter)));
}

/// Both programs must read the same start time for a process, or each would take the locks of the other.
fn a_holder_is_known_by_its_start_time(holder: Start, waiter: Start) {
    if cfg!(windows) {
        // It does not tell the start time.
        return;
    }
    let dir = TempDir::of_agentsmesh();
    let (mut holder, mut waiter) = (holder(&dir), waiter(&dir));
    assert_eq!(holder.ask("take 0 60000"), "taken");
    let record = parse_json(&dir.read(".x.lock/holder.json")).unwrap();
    let mut record = record.as_obj().unwrap().clone();
    assert_eq!(record.keys().collect::<Vec<_>>(), ["pid", "started", "hostname", "token", "procStart"]);

    // Old enough for a look at the start time.
    let started = record.get("started").and_then(Json::as_num).unwrap();
    record.insert("started", Json::Num(started - 5000.0));
    dir.write(".x.lock/holder.json", &to_json(&Json::Obj(record.clone())));
    assert!(waiter.ask("take 0 60000").contains(&busy(&holder)));

    record.insert("procStart", Json::from("another process"));
    dir.write(".x.lock/holder.json", &to_json(&Json::Obj(record)));
    assert_eq!(waiter.ask("take 0 60000"), "taken");
    assert_eq!(holder.ask("held"), "false");
}

const SCENARIOS: [fn(Start, Start); 4] = [
    a_held_lock_keeps_others_out,
    the_lock_of_a_dead_process_is_free,
    an_old_lock_passes_on_and_its_holder_sees_it,
    a_holder_is_known_by_its_start_time,
];

#[test]
fn two_processes_share_a_lock() {
    for scenario in SCENARIOS {
        scenario(Peer::oncebit, Peer::oncebit);
    }
}

#[test]
#[ignore = "needs AgentsMesh"]
fn a_lock_is_shared_with_agentsmesh() {
    for scenario in SCENARIOS {
        // With AgentsMesh on both sides it is the scenario that is tested.
        scenario(Peer::agentsmesh, Peer::agentsmesh);
        scenario(Peer::agentsmesh, Peer::oncebit);
        scenario(Peer::oncebit, Peer::agentsmesh);
    }
}

/// After two seconds a waiting process says so, once.
fn a_long_wait_is_announced(holder: Start, waiter: Start) {
    let dir = TempDir::of_agentsmesh();
    let (mut holder, mut waiter) = (holder(&dir), waiter(&dir));
    assert_eq!(holder.ask("lessons"), "taken");
    assert!(fs::is_dir(&dir.join(".agentsmesh/lessons/.lessons.lock")));
    waiter.tell("lessons");
    let started = Instant::now();
    while std::fs::read_to_string(&waiter.errors).unwrap().is_empty() && started.elapsed() < Duration::from_secs(30) {
        sleep(Duration::from_millis(10));
    }
    assert!(waiter.answers.try_recv().is_err());
    sleep(Duration::from_millis(300));
    assert_eq!(holder.ask("release"), "released");
    assert_eq!(waiter.answer(), "taken");
    let notice = std::fs::read_to_string(&waiter.errors).unwrap();
    let start = format!("⚠ Waiting for the lessons lock, held by {}:pid {} (running ", env::host_name(), holder.pid());
    let end = "ms); a lock older than 60 s is taken over.\n";
    let time = notice.strip_prefix(&start).and_then(|rest| rest.strip_suffix(end));
    assert!(time.is_some_and(|ms| ms.parse::<u64>().is_ok_and(|ms| ms >= 2000)), "{notice}");
}

#[test]
fn a_long_wait_for_the_lessons_lock_is_announced() {
    a_long_wait_is_announced(Peer::oncebit, Peer::oncebit);
}

#[test]
#[ignore = "needs AgentsMesh"]
fn a_long_wait_is_announced_as_agentsmesh_does() {
    a_long_wait_is_announced(Peer::oncebit, Peer::agentsmesh);
    a_long_wait_is_announced(Peer::agentsmesh, Peer::oncebit);
}

// ------------------------------------------------------------------------------------ many processes

/// Starts processes that count together, and others that die while they have the lock.
///
/// Whoever finds a lock without an owner moves it aside to check it. When that hits a new claim of
/// another process instead, the claim comes back after its process gave it up. Then everyone waits
/// until it is old.
fn count_together(dir: &TempDir, counting: &[Start], rounds: usize, crashes: usize) {
    dir.write("counter", "0");
    let mut peers: Vec<Peer> = counting.iter().map(|start| start(dir)).collect();
    peers.iter_mut().for_each(|peer| peer.tell(&format!("add {rounds}")));
    for n in 0..crashes {
        counting[n % counting.len()](dir).crash();
    }
    for peer in &peers {
        assert_eq!(peer.answer(), "added");
    }
    assert_eq!(dir.read("counter"), (counting.len() * rounds).to_string());
}

#[test]
fn many_processes_and_crashes_lose_no_count() {
    let dir = TempDir::of_agentsmesh();
    // Windows starts a program for each look at the holder of a lock.
    count_together(&dir, &FOUR, if cfg!(windows) { 5 } else { 40 }, 6);
}

/// What a process leaves when it dies while it takes or returns the lock.
fn leave_broken_lock(lock: &str, kind: usize) -> std::io::Result<()> {
    std::fs::create_dir(lock)?;
    let holder = format!("{lock}/holder.json");
    match kind % 4 {
        0 => {}
        1 => std::fs::create_dir(format!("{lock}/owner-dead"))?,
        2 => std::fs::write(holder, "{\"pid\":")?,
        // From a version without markers: free as soon as it is complete.
        _ => return std::fs::write(holder, "{\"pid\":4000000000,\"started\":1}"),
    }
    // On Windows it becomes old while the others wait.
    set_age(lock, 5_000).map(|_| ())
}

#[test]
fn a_broken_lock_goes_to_one_of_many() {
    for kind in 0..4 {
        let dir = TempDir::of_agentsmesh();
        leave_broken_lock(&dir.join(LOCK), kind).unwrap();
        count_together(&dir, &FOUR, 5, 0);
    }
}

/// A process that stalled while it took the lock wakes up in a folder that another one has by now.
fn arrive_late(lock: &str) {
    let held = matches!(inspect(lock), Ok(LockState::Held { .. }));
    if held && fs::make_dir(&format!("{lock}/owner-late")).is_ok() {
        let _ = fs::remove_dir(&format!("{lock}/owner-late"));
        let _ = fs::remove_dir(lock);
    }
}

#[test]
#[ignore = "needs AgentsMesh and takes a minute"]
fn a_crowd_with_agentsmesh_loses_no_count() {
    let dir = TempDir::of_agentsmesh();
    let (lock, started) = (dir.join(LOCK), Instant::now());
    scope(|threads| {
        let (_running, stopped) = channel::<()>();
        threads.spawn(move || {
            let mut turn = 0;
            // Until `_running` is gone, also after a failure.
            while stopped.recv_timeout(Duration::from_millis(1)) == Err(RecvTimeoutError::Timeout) {
                arrive_late(&lock);
                if turn % 40 == 0 {
                    // Fails where another process is in the way.
                    let _ = leave_broken_lock(&lock, turn / 40);
                }
                turn += 1;
            }
        });
        let crowd: [Start; 8] = std::array::from_fn(|n| if n % 2 == 0 { Peer::oncebit } else { Peer::agentsmesh });
        count_together(&dir, &crowd, 1000, 40);
    });
    println!("{:?}, {} folders left behind", started.elapsed(), names(&dir).len());
}

// ------------------------------------------------------------------------------------- session files

fn see_together(starting: &[Start], ids: usize, file: Option<&str>) {
    let dir = TempDir::of_agentsmesh();
    if let Some(text) = file {
        dir.write("seen/s.json", text);
    }
    let mut peers: Vec<Peer> = starting.iter().map(|start| start(&dir)).collect();
    let mut want = Vec::new();
    for (n, peer) in peers.iter_mut().enumerate() {
        let mine: Vec<String> = (0..ids).map(|i| format!("id-{n}-{i:03}")).collect();
        peer.tell(&format!("see {}", mine.join(" ")));
        want.extend(mine);
    }
    for peer in &peers {
        assert_eq!(peer.answer(), "seen");
    }
    let stored = read_seen_store(&dir.join("seen/s.json"));
    let mut got = stored.ids;
    got.sort();
    assert_eq!(got, want);
    assert_eq!(stored.stamps.is_some(), file.is_some());
    assert_eq!(fs::list_dir(&dir.join("seen")).unwrap(), ["s.json"]);
}

const TIMED: Option<&str> = Some("{\"v\":2,\"seen\":{}}");

#[test]
fn overlapping_recalls_keep_the_ids_of_each_other() {
    // Nobody waits longer than two seconds, and files are slower on Windows.
    let ids = if cfg!(windows) { 5 } else { 25 };
    see_together(&FOUR, ids, None);
    see_together(&FOUR, ids, TIMED);
}

#[test]
#[ignore = "needs AgentsMesh"]
fn overlapping_recalls_of_both_programs_keep_all_ids() {
    let both: [Start; 4] = [Peer::oncebit, Peer::agentsmesh, Peer::oncebit, Peer::agentsmesh];
    see_together(&both, 200, None);
    see_together(&both, 200, TIMED);
}

#[test]
fn a_session_file_that_stays_locked_is_written_anyway() {
    let dir = TempDir::of_agentsmesh();
    let (path, lock) = (dir.join("seen/s.json"), dir.join("seen/s.json.lock"));
    let add = |id: &str| update_seen_store(&path, |latest| {
        Some(SeenWrite::Ids(latest.ids.iter().cloned().chain([id.to_string()]).collect()))
    });
    fs::make_dirs(&lock).unwrap();
    let started = Instant::now();
    add("a");
    let waited = started.elapsed();
    assert!(waited >= Duration::from_secs(2), "{waited:?}");
    assert!(fs::is_dir(&lock), "the lock belongs to another process");

    // After ten seconds it was left by a crash.
    if !set_age(&lock, 11_000).unwrap() {
        return;
    }
    add("b");
    assert!(!fs::exists(&lock));
    update_seen_store(&path, |_| None);
    assert_eq!(dir.read("seen/s.json"), "[\"a\",\"b\"]");
}
