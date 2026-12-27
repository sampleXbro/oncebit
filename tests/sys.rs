//! Locks, link checks, leftovers, JSONL logs and session files against answers of AgentsMesh.
//! Locks between running processes are in `sys_processes.rs`.
mod common;

use common::{Report, TempDir, dead_pid, field, golden, is_root, list, set_age, set_mode, symlink, text};
use oncebit::js::{Json, Map, Regex, to_json};
use oncebit::lessons::graph::dir_guard::assert_lessons_dir_inside_project;
use oncebit::lessons::graph::leftovers::sweep_leftovers;
use oncebit::lessons::graph::lock::{acquire_lessons_lock, assert_lock_held, lessons_lock_path};
use oncebit::lessons::logs::jsonl::{self, Limits};
use oncebit::lessons::session::store::{
    SeenWrite, read_seen_store, remove_seen_store, seen_store_path, short_hash, write_seen_store,
};
use oncebit::sys::contain::{path_inside_root, resolves_inside_root};
use oncebit::sys::lock::identity::{Process, from_kill, from_proc, linux_start_identity, look_up, self_identity};
use oncebit::sys::lock::state::{LockState, inspect, owner_path, owner_tokens};
use oncebit::sys::lock::{self, LockError, LockOptions, acquire, ops};
use oncebit::sys::{env, fs, fs::IoResult, path::resolve};
use std::cell::Cell;
use std::collections::HashSet;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};

fn number(value: &Json) -> f64 {
    value.as_num().unwrap_or_else(|| panic!("not a number: {value:?}"))
}

fn items(value: &Json) -> &[Json] {
    value.as_arr().unwrap_or_else(|| panic!("not a list: {value:?}"))
}

fn options(stale_ms: i64) -> LockOptions<'static> {
    LockOptions {
        label: "test lock",
        retries: 0,
        retry_delay_ms: 1,
        max_retry_delay_ms: 1,
        stale_ms,
        on_wait: &|_| {},
        wait_notice_ms: 2_000,
    }
}

// ------------------------------------------------------------------------------------ lock folders

/// Builds the folders that the golden file describes. The exporter explains the placeholders.
struct LockPlace {
    dir: TempDir,
    dead: u32,
    id: Regex,
    running: Regex,
}

impl LockPlace {
    fn new() -> Self {
        Self {
            dir: TempDir::new(),
            dead: dead_pid(),
            id: Regex::new("[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", ""),
            running: Regex::new(r"running ([\w.+]+)ms", ""),
        }
    }

    fn lock(&self) -> String {
        self.dir.join(".x.lock")
    }

    /// `None` for a holder that Windows never has: it does not tell when a process started.
    fn fill(&self, raw: &str, now: i64) -> Option<String> {
        let mut text = raw.replace('\'', "\"");
        while let Some(at) = text.find("<now") {
            let end = at + text[at..].find('>').unwrap();
            let time = now + text[at + 4..end].parse::<i64>().unwrap();
            text.replace_range(at..=end, &time.to_string());
        }
        let text = match self_identity() {
            Some(start) => text.replace("<start>", start),
            None => text.replace(",\"procStart\":\"<start>\"", ""),
        };
        let text = text.replace("<pid>", &env::pid().to_string()).replace("<dead>", &self.dead.to_string());
        let known = self_identity().is_some() || !text.contains("procStart");
        known.then(|| text.replace("<host>", env::host_name()))
    }

    /// `None` for what cannot be on Windows.
    fn build(&self, folder: &Json, now: i64) -> Option<()> {
        for name in fs::list_dir(&self.dir.path()).unwrap() {
            fs::remove_all(&self.dir.join(&name)).unwrap();
        }
        match field(folder, "kind") {
            Some("none") => return Some(()),
            Some("file") => return fs::write_text(&self.lock(), "").ok(),
            _ => fs::make_dir(&self.lock()).unwrap(),
        }
        for token in folder.get("tokens").map_or(&[][..], items) {
            fs::make_dir(&format!("{}/owner-{}", self.lock(), text(token))).unwrap();
        }
        if let Some(raw) = field(folder, "raw") {
            self.dir.write(".x.lock/holder.json", &self.fill(raw, now)?);
        }
        let age = folder.get("age").map_or(0, |age| number(age) as i64) + env::now_ms() - now;
        (set_age(&self.lock(), age).unwrap() || folder.get("age").is_none()).then_some(())
    }

    /// A message without the values that differ from run to run.
    fn clean(&self, message: &str) -> String {
        // The name first: a computer can have an id in it.
        let text = message.replace(&self.dir.path(), "<parent>").replace(&format!("{}:pid", env::host_name()), "<host>:pid");
        let text = self.id.replace_all(&text, "<id>");
        let text = text
            .replace(&format!("pid {} ", env::pid()), "pid <pid> ")
            .replace(&format!("pid {} ", self.dead), "pid <dead> ");
        self.running.replace_with(&text, |groups| {
            let (from, to) = groups[1].unwrap();
            let short = text[from..to].parse::<f64>().is_ok_and(|ms| ms < 4000.0);
            format!("running {}ms", if short { "<no>" } else { "<some>" })
        })
    }

    /// Every path below the folder of the lock, which is written as `L`.
    fn listing(&self) -> String {
        fn walk(dir: &str, prefix: &str, out: &mut Vec<String>) {
            for name in fs::list_dir(dir).unwrap() {
                out.push(format!("{prefix}{name}"));
                let path = format!("{dir}/{name}");
                if fs::is_dir(&path) {
                    walk(&path, &format!("{prefix}{name}/"), out);
                }
            }
        }
        let mut paths = Vec::new();
        walk(&self.dir.path(), "", &mut paths);
        let mut paths: Vec<_> = paths.iter().map(|path| self.id.replace_all(path, "<id>").replace(".x.lock", "L")).collect();
        paths.sort();
        paths.join(" ")
    }
}

#[test]
fn lock_folders_are_judged_and_taken_as_the_host_does() {
    let golden = golden("sys");
    let cases = list(&golden, "locks");
    // Most of the time goes into `ps`.
    scope(|threads| {
        for part in cases.chunks(cases.len().div_ceil(4)) {
            threads.spawn(|| check_lock_folders(&golden, part));
        }
    });
}

fn check_lock_folders(golden: &Json, cases: &[Json]) {
    let (place, mut report) = (LockPlace::new(), Report::default());
    let (unreadable, busy) = (text(golden.get("unreadable").unwrap()), text(golden.get("busy").unwrap()));
    for case in cases {
        let folder = case.get("folder").unwrap();
        let stale_ms = case.get("staleMs").map_or(60_000, |ms| number(ms) as i64);
        let input = |what: &str| format!("{what} {} stale after {stale_ms}", to_json(folder));

        if place.build(folder, env::now_ms()).is_none() {
            assert!(cfg!(windows), "{}", input("cannot build"));
            continue;
        }
        let (kind, holder, stale) = match inspect(&place.lock()) {
            Ok(state) => {
                let (kind, stale) = match &state {
                    LockState::Gone => ("gone", None),
                    LockState::Young => ("young", None),
                    LockState::Orphan { .. } => ("orphan", None),
                    LockState::Held { holder, .. } => ("held", Some(holder.is_stale(stale_ms))),
                    LockState::Legacy { holder, .. } => ("legacy", Some(holder.is_stale(stale_ms))),
                };
                (kind.to_string(), place.clean(&state.holder_text()), stale)
            }
            Err(fail) => (place.clean(&fail.message), String::new(), None),
        };
        report.check(input("kind"), kind.as_str(), field(case, "kind").unwrap());
        report.check(input("holder"), holder.as_str(), field(case, "holder").unwrap_or(unreadable));
        report.check(input("stale"), stale, case.get("stale").and_then(Json::as_bool));

        place.build(folder, env::now_ms()).unwrap();
        let taken = acquire(&place.lock(), &options(stale_ms));
        let during = place.listing();
        let result = match taken {
            Ok(lock) => {
                assert!(lock.is_held());
                lock.release();
                "acquired".to_string()
            }
            Err(error) => place.clean(&error.to_string()),
        };
        let want = match text(case.get("result").unwrap()) {
            "busy" => busy.replace("<holder>", &holder),
            other => other.to_string(),
        };
        report.check(input("result"), result, want);
        report.check(input("during"), during.as_str(), field(case, "during").unwrap());
        let after = field(case, "after").unwrap_or(&during);
        report.check(input("after"), place.listing().as_str(), after);
    }
}

#[test]
fn a_takeover_leaves_a_lock_that_changed_since_it_was_judged() {
    let (golden, place, mut report) = (golden("sys"), LockPlace::new(), Report::default());
    for case in list(&golden, "evictions") {
        let (judged, found) = (case.get("judged").unwrap(), case.get("found").unwrap());
        let now = env::now_ms();
        let state = place.build(judged, now).map(|()| inspect(&place.lock()).unwrap());
        let Some((state, ())) = state.zip(place.build(found, now)) else {
            assert!(cfg!(windows), "{judged:?} {found:?}");
            continue;
        };
        let error = ops::evict(&place.lock(), &state).err().map(|fail| place.clean(&fail.message));
        let input = format!("{} then {}", to_json(judged), to_json(found));
        // Below a file nothing can be, so Windows says "missing", also to Node.js. Then there is nothing to remove.
        let want = field(case, "error").filter(|error| !(cfg!(windows) && error.starts_with("ENOTDIR")));
        report.check(format!("error {input}"), error.as_deref(), want);
        report.check(format!("after {input}"), place.listing().as_str(), field(case, "after").unwrap());
    }
}

#[test]
fn a_folder_without_write_access_is_a_failure_unless_it_opens_soon() {
    if is_root() {
        return;
    }
    let (golden, place) = (golden("sys"), LockPlace::new());
    let parent = place.dir.path();
    set_mode(&parent, 0o555);
    let error = acquire(&place.lock(), &options(60_000)).unwrap_err();
    assert_eq!(place.clean(&error.to_string()), text(golden.get("denied").unwrap()));
    let patient = LockOptions { retry_delay_ms: 100, max_retry_delay_ms: 100, ..options(60_000) };
    let lock = closed_for_a_moment(&parent, || acquire(&place.lock(), &patient)).unwrap();
    assert!(lock.is_held());
}

/// Runs `call` while nothing in `folder` can be changed; it opens again after 10 ms.
fn closed_for_a_moment<T>(folder: &str, call: impl FnOnce() -> T) -> T {
    set_mode(folder, 0o555);
    scope(|threads| {
        threads.spawn(|| {
            sleep(Duration::from_millis(10));
            set_mode(folder, 0o755);
        });
        call()
    })
}

#[test]
fn a_lock_that_cannot_be_removed_yet_is_tried_again() {
    if is_root() {
        return;
    }
    let place = LockPlace::new();
    let lock = acquire(&place.lock(), &options(60_000)).unwrap();
    closed_for_a_moment(&place.lock(), || lock.release());
    assert_eq!(place.listing(), "");

    fs::make_dir(&place.lock()).unwrap();
    set_age(&place.lock(), 5_000).unwrap();
    let lock = closed_for_a_moment(&place.dir.path(), || acquire(&place.lock(), &options(60_000)));
    assert!(lock.unwrap().is_held());
}

#[test]
fn a_wait_is_announced_once_and_only_if_there_is_one() {
    let place = LockPlace::new();
    let _held = acquire(&place.lock(), &options(60_000)).unwrap();
    for (retries, want) in [(0, 0), (1, 1), (5, 1)] {
        let told = Cell::new(0);
        let on_wait = |holder: &str| {
            assert!(holder.starts_with(&format!("{}:pid {} (running ", env::host_name(), env::pid())), "{holder}");
            told.set(told.get() + 1);
        };
        let options = LockOptions { retries, on_wait: &on_wait, wait_notice_ms: 0, ..options(60_000) };
        let refused = acquire(&place.lock(), &options);
        assert!(matches!(refused, Err(LockError::Held(_))));
        assert_eq!(told.get(), want, "{retries} retries");
    }
}

/// macOS has its own error for a folder that vanishes during a call inside it. Windows refuses for a moment, and
/// `acquire` tries again.
#[test]
fn a_claim_whose_folder_vanishes_is_lost_and_not_a_failure() {
    if cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    let lock = dir.join(".x.lock");
    let claim = |who: usize| {
        let claims = (0..10_000).map(|n| {
            let token = format!("{who}-{n}");
            let claimed = ops::try_acquire(&lock, &token, "{}")?;
            ops::evict_owners(&lock, &[token]).map(|()| claimed)
        });
        claims.collect::<Vec<_>>()
    };
    let results: Vec<_> = scope(|threads| {
        let claiming: Vec<_> = (0..4).map(|who| threads.spawn(move || claim(who))).collect();
        while claiming.iter().any(|thread| !thread.is_finished()) {
            let _ = fs::remove_dir(&lock);
        }
        claiming.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
    });
    let failures: Vec<_> = results.iter().filter_map(|result| result.as_ref().err()).collect();
    assert_eq!(failures.first(), None, "{} failures", failures.len());
    assert!(results.contains(&Ok(true)) && results.contains(&Ok(false)));
}

/// A process that stalled between the folder and its marker can wake up in the folder of the next one. This race needs a
/// system that never refuses for a moment.
#[test]
fn a_claim_gives_way_to_a_marker_that_was_there_first() {
    if cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    let lock = dir.join(".x.lock");
    let late = owner_path(&lock, "late");
    let (started, mut gave_way) = (Instant::now(), 0);
    while gave_way < 20 && started.elapsed() < Duration::from_secs(3) {
        let claimed = AtomicBool::new(false);
        let (first, won) = scope(|threads| {
            let marker = threads.spawn(|| {
                while fs::make_dir(&late).is_err() {
                    if claimed.load(Ordering::Relaxed) {
                        return false;
                    }
                }
                owner_tokens(&lock).unwrap() == Some(vec!["late".into()])
            });
            let won = ops::try_acquire(&lock, "a", "{}").unwrap();
            claimed.store(true, Ordering::Relaxed);
            (marker.join().unwrap(), won)
        });
        assert!(!(first && won));
        gave_way += usize::from(first);
        fs::remove_all(&lock).unwrap();
    }
    assert!(gave_way > 0);
}

#[test]
fn delays_and_start_identities_equal_the_host() {
    let (golden, mut report) = (golden("sys"), Report::default());
    for case in list(&golden, "delays") {
        let [attempt, base, cap, random, want] = items(case) else { panic!("{case:?}") };
        let (retry_delay_ms, max_retry_delay_ms) = (number(base) as u64, number(cap) as u64);
        let options = LockOptions { retry_delay_ms, max_retry_delay_ms, ..options(0) };
        report.check(case, lock::retry_delay_ms(number(attempt) as usize, &options, number(random)), number(want));
    }
    for case in list(&golden, "starts") {
        let [stat, boot, want] = items(case) else { panic!("{case:?}") };
        report.check(case, linux_start_identity(text(stat), text(boot)).as_deref(), want.as_str());
    }
}

#[test]
fn processes_are_found_with_their_start_time() {
    let me = f64::from(env::pid());
    assert_eq!(look_up(me), Process::Running(self_identity().map(str::to_string)));
    assert_eq!(self_identity().is_some_and(|start| !start.is_empty()), !cfg!(windows));
    for gone in [f64::from(dead_pid()), 0.0, -1.0, 1.5, 4e9, f64::NAN, f64::INFINITY] {
        assert_eq!(look_up(gone), Process::Gone, "{gone}");
    }
    if cfg!(windows) {
        return;
    }
    assert_ne!(look_up(1.0), Process::Gone);
    // Small images have no program `kill`. Then every process counts as running.
    let has_kill = Command::new("kill").args(["-0", &env::pid().to_string()]).output().is_ok();
    let (alive, ended) = (Process::Running(None), if has_kill { Process::Gone } else { Process::Running(None) });
    // Pid 1 belongs to root, who does not take our signals.
    assert_eq!([env::pid(), 1, dead_pid()].map(from_kill), [alive.clone(), alive, ended]);
}

#[test]
fn proc_tells_who_runs_unless_it_hides_others() {
    let dir = TempDir::new();
    let running = |start: Option<&str>| Some(Process::Running(start.map(str::to_string)));
    let stat = "42 (node) S 1 42 42 0 -1 4194560 120 0 0 0 7 3 0 0 20 0 1 0 987654 1234567 89";
    dir.write("42/stat", stat);
    assert_eq!(from_proc(&dir.path(), 42), running(None), "no boot id");
    dir.write("sys/kernel/random/boot_id", "boot-abc\n");
    assert_eq!(from_proc(&dir.path(), 42), running(Some("boot-abc:987654")));
    assert_eq!(from_proc(&dir.path(), 43), None, "pid 1 is hidden, so 43 can be too");
    dir.write("1/stat", stat);
    assert_eq!(from_proc(&dir.path(), 43), Some(Process::Gone));
    fs::make_dirs(&dir.join("44/stat")).unwrap();
    assert_eq!(from_proc(&dir.path(), 44), None, "not readable");
}

#[test]
fn a_path_is_made_absolute_as_from_the_working_folder() {
    for path in ["/a/b", "/a/../b/", "//a//b/.", "/", "a/b", "../a", ".", "", "C:/a", "~/a"] {
        assert_eq!(env::absolute(path), resolve(&env::cwd(), path), "{path}");
    }
}

#[test]
fn random_ids_are_uuids_and_differ() {
    let form = Regex::new("^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$", "");
    let ids: HashSet<String> = (0..1000).map(|_| env::random_id()).collect();
    assert_eq!(ids.len(), 1000);
    assert!(ids.iter().all(|id| form.is_match(id)));
}

// ------------------------------------------------------------------------------------ lessons lock

#[test]
fn the_lessons_lock_has_the_texts_and_codes_of_the_host() {
    let (golden, dir) = (golden("sys"), TempDir::of_agentsmesh());
    let root = dir.path();
    let path = dir.join(".agentsmesh/lessons/.lessons.lock");
    assert_eq!(lessons_lock_path(&root), path);
    let lock = acquire_lessons_lock(&root, None).unwrap();
    assert!(fs::is_dir(&path));
    assert_lock_held(&lock).unwrap();

    let busy = acquire_lessons_lock(&root, Some(0)).unwrap_err();
    assert_eq!(busy.code(), Some("AM_LOCK_ACQUISITION_FAILED"));
    let me = format!("{}:pid {} (running ", env::host_name(), env::pid());
    let start = format!("Could not acquire lessons lock at {path}: currently held by {me}");
    assert!(busy.message.starts_with(&start), "{}", busy.message);

    fs::remove_all(&path).unwrap();
    let lost = assert_lock_held(&lock).unwrap_err();
    assert_eq!((lost.message.as_str(), lost.code()), (text(golden.get("lost").unwrap()), None));

    fs::write_text(&path, "").unwrap();
    let file = acquire_lessons_lock(&root, None).unwrap_err();
    assert!(file.message.starts_with(&format!("{path} is a file, but agentsmesh keeps")) && file.code().is_none());
}

#[test]
fn nothing_is_made_behind_a_link_out_of_the_project() {
    if cfg!(windows) {
        return;
    }
    for (mark, folder) in [("agentsmesh.yaml", ".agentsmesh"), ("keep", ".oncebit")] {
        let dir = TempDir::new();
        dir.write(&format!("proj/{mark}"), "");
        fs::make_dirs(&dir.join("outside")).unwrap();
        symlink("../outside", dir.join(&format!("proj/{folder}")));
        let refused = acquire_lessons_lock(&dir.join("proj"), None).unwrap_err();
        assert_eq!(refused.code(), Some("LESSONS_DIR_OUTSIDE_PROJECT"));
        assert_eq!(fs::list_dir(&dir.join("outside")).unwrap(), [""; 0]);
    }
}

// ------------------------------------------------------------------------------------------- links

/// Makes `[link, where it leads]` below `dir`; a leading `/` means `base`.
fn make_links(pairs: &[Json], dir: &str, base: &str) {
    for pair in pairs {
        let [name, to] = items(pair) else { panic!("{pair:?}") };
        let (path, to) = (format!("{dir}/{}", text(name)), text(to));
        fs::make_parent(&path).unwrap();
        symlink(if to.starts_with('/') { format!("{base}{to}") } else { to.to_string() }, &path);
    }
}

#[test]
fn links_are_followed_as_the_host_does() {
    if is_root() {
        return;
    }
    let (golden, dir, mut report) = (golden("sys"), TempDir::new(), Report::default());
    let layout = golden.get("layout").unwrap();
    let base = dir.path();
    for name in list(layout, "folders") {
        fs::make_dirs(&dir.join(text(name))).unwrap();
    }
    for name in list(layout, "files") {
        dir.write(text(name), "");
    }
    make_links(list(layout, "links"), &base, &base);
    let modes = layout.get("modes").and_then(Json::as_obj).unwrap();
    for (name, mode) in modes.iter() {
        set_mode(&dir.join(name), number(mode) as u32);
    }
    for (root, answers) in layout.get("contained").and_then(Json::as_obj).unwrap().iter() {
        for (target, want) in list(layout, "targets").iter().zip(text(answers).chars()) {
            let (r, t) = (dir.join(root), dir.join(text(target)));
            let got = match (resolves_inside_root(&r, &t), path_inside_root(&r, &t)) {
                (true, true) => 'i',
                (true, false) => 's',
                (false, true) => 'm',
                (false, false) => 'o',
            };
            report.check((root, target), got, want);
        }
    }
    let make: [(&str, fn(&str) -> IoResult<()>); 2] = [("mkdir", fs::make_dirs_in_steps), ("mkdirSync", fs::make_dirs)];
    for (name, make) in make {
        for case in list(layout.get("madeFolders").unwrap(), name) {
            let [path, want] = items(case) else { panic!("{case:?}") };
            let error = make(&dir.join(text(path))).err().map(|fail| fail.message.replace(&base, "<base>"));
            report.check((name, path), error.as_deref(), want.as_str());
        }
    }
    for (name, _) in modes.iter() {
        set_mode(&dir.join(name), 0o755);
    }
}

#[test]
fn a_lessons_folder_outside_the_project_is_refused() {
    if cfg!(windows) {
        return;
    }
    let (golden, mut report) = (golden("sys"), Report::default());
    for case in list(&golden, "guards") {
        let dir = TempDir::new();
        dir.write("proj/shared/file", "");
        dir.write("proj/agentsmesh.yaml", "");
        fs::make_dirs(&dir.join("outside/deep")).unwrap();
        make_links(items(case.get("links").unwrap()), &dir.join("proj"), &dir.path());
        let error = assert_lessons_dir_inside_project(&dir.join("proj")).err();
        let message = error.as_ref().map(|e| e.message.replace(&dir.path(), "<base>"));
        report.check(case, message.as_deref(), field(case, "message"));
        report.check(case, error.and_then(|e| e.code()), field(case, "code"));
    }
}

// --------------------------------------------------------------------------------------- leftovers

#[test]
fn old_leftovers_are_swept_and_nothing_else() {
    let (golden, dir, mut report) = (golden("sys"), TempDir::of_agentsmesh(), Report::default());
    let folder = dir.join(".agentsmesh/lessons");
    let place = |name: &str| format!("{folder}/{name}");
    let minutes = 60_000;
    // Windows has no names with a line break.
    let cases = || list(&golden, "leftovers").iter().map(items).filter(|case| !(cfg!(windows) && text(&case[0]).contains('\n')));
    for case in cases() {
        let name = text(&case[0]);
        dir.write(&format!(".agentsmesh/lessons/{name}"), "");
        set_age(&place(name), 5 * minutes).unwrap();
    }
    // A full folder, an entry that is too young, and links: only the link itself may go.
    dir.write(".agentsmesh/lessons/lock.a-1.stale/owner-x/file", "");
    let is_old = set_age(&place("lock.a-1.stale"), 5 * minutes).unwrap();
    dir.write(".agentsmesh/lessons/fresh.7.tmp", "");
    set_age(&place("fresh.7.tmp"), minutes / 2).unwrap();
    dir.write("kept/file", "");
    set_age(&dir.join("kept"), 5 * minutes).unwrap();
    if !cfg!(windows) {
        symlink(dir.join("kept"), place("link.a.stale"));
        symlink(dir.join("missing"), place("dangling.a.stale"));
    }

    sweep_leftovers(&dir.path());

    let left = fs::list_dir(&folder).unwrap();
    for case in cases() {
        let [name, want] = case else { panic!("{case:?}") };
        report.check(name, left.iter().any(|left| left == text(name)), want.as_bool().unwrap());
    }
    let others = [("lock.a-1.stale", !is_old), ("fresh.7.tmp", true), ("link.a.stale", false), ("dangling.a.stale", !cfg!(windows))];
    for (name, want) in others {
        report.check(name, left.iter().any(|left| left == name), want);
    }
    assert!(fs::exists(&dir.join("kept/file")));
    sweep_leftovers(&dir.join("missing"));
}

// ------------------------------------------------------------------------------------------- files

/// A file of this size that takes no room on the disk.
fn make_large(path: &str, size: u64) {
    std::fs::File::create(path).unwrap().set_len(size).unwrap();
}

#[test]
fn what_cannot_be_removed_does_not_keep_the_rest() {
    if is_root() {
        return;
    }
    let dir = TempDir::new();
    for file in ["top/a", "top/locked/b", "top/z/c"] {
        dir.write(file, "");
    }
    set_mode(&dir.join("top/locked"), 0o555);
    let top = dir.join("top");
    assert_eq!(fs::remove_all(&top).unwrap_err().message, format!("ENOTEMPTY, Directory not empty: '{top}'"));
    assert_eq!(fs::list_dir(&top).unwrap(), ["locked"]);
    let inner = dir.join("top/locked/b");
    assert_eq!(fs::remove_all(&inner).unwrap_err().message, format!("EACCES, Permission denied: '{inner}'"));
    set_mode(&dir.join("top/locked"), 0o755);
    fs::remove_all(&top).unwrap();
    fs::remove_all(&top).unwrap();
    assert!(!fs::exists(&top));
}

#[test]
fn a_file_too_long_for_a_text_of_node_is_refused() {
    let dir = TempDir::new();
    let path = dir.join("large");
    make_large(&path, 0x1fff_ffe8);
    let refused = fs::read_text(&path).err().expect("a failure");
    assert_eq!(refused.code, "ERR_STRING_TOO_LONG");
    assert_eq!(refused.message, "Cannot create a string longer than 0x1fffffe8 characters");
}

// -------------------------------------------------------------------------------------------- logs

/// A byte as one character, as the golden file holds file contents.
fn to_bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| u8::try_from(c as u32).unwrap()).collect()
}

fn contents(path: &str) -> Option<String> {
    Some(std::fs::read(path).ok()?.iter().map(|byte| char::from(*byte)).collect())
}

#[test]
fn logs_get_the_same_bytes_and_records() {
    let (golden, mut report) = (golden("sys"), Report::default());
    for case in list(&golden, "logs") {
        let dir = TempDir::new();
        let path = dir.join("deep/log.jsonl");
        if let Some(start) = field(case, "start") {
            dir.write("deep/log.jsonl", "");
            std::fs::write(&path, to_bytes(start)).unwrap();
        }
        let bytes = |value: &Json| value.as_num().map_or(u64::MAX, |n| n as u64);
        for (step, want) in list(case, "steps").iter().zip(list(case, "results")) {
            let got = match items(step) {
                [Json::Str(op), record, records, trigger] if op == "append" => {
                    let (max_records, trim_trigger_bytes) = (number(records) as usize, number(trigger) as u64);
                    jsonl::append(&path, std::slice::from_ref(record), Limits { max_records, trim_trigger_bytes });
                    contents(&path).map(Json::from)
                }
                [Json::Str(op), records, max] if op == "cap" => {
                    jsonl::cap(&path, number(records) as usize, bytes(max)).unwrap();
                    contents(&path).map(Json::from)
                }
                [Json::Str(op), max] if op == "read" => {
                    let record = |value: &Json| value.get("n").and_then(Json::as_num).map(|_| to_json(value));
                    Some(Json::strings(jsonl::read(&path, bytes(max), record)))
                }
                other => panic!("{other:?}"),
            };
            report.check(to_json(case), to_json(&got.unwrap_or_default()), to_json(want));
            assert!(!fs::exists(&fs::temp_name(&path)));
        }
    }
}

#[test]
fn a_log_that_cannot_be_used_is_no_problem() {
    if is_root() {
        return;
    }
    let dir = TempDir::new();
    let limits = Limits { max_records: 5, trim_trigger_bytes: 100 };
    let (record, any) = ([Json::from("x")], |value: &Json| Some(value.clone()));
    fs::make_dirs(&dir.join("folder.jsonl")).unwrap();
    jsonl::append(&dir.join("folder.jsonl"), &record, limits);
    assert_eq!(jsonl::read(&dir.join("folder.jsonl"), 100, any), []);
    dir.write("file", "");
    jsonl::append(&dir.join("file/log.jsonl"), &record, limits);
    let locked = dir.write("locked.jsonl", "1\n");
    set_mode(&locked, 0);
    jsonl::append(&locked, &record, limits);
    assert_eq!(jsonl::read(&locked, 100, any), []);
    set_mode(&locked, 0o444);
    jsonl::append(&locked, &record, limits);
    assert_eq!(jsonl::read(&locked, 100, any), [Json::Num(1.0)]);
}

// ---------------------------------------------------------------------------------------- sessions

#[test]
fn session_files_have_the_same_names() {
    let (golden, mut report) = (golden("sys"), Report::default());
    for case in list(&golden, "hashes") {
        let [value, want] = items(case) else { panic!("{case:?}") };
        report.check(value, short_hash(text(value)).as_str(), text(want));
    }
    for case in list(&golden, "paths") {
        let [id, root, want] = items(case) else { panic!("{case:?}") };
        // The folder gets a drive there, and with it another hash.
        if cfg!(windows) && root.as_str().is_some() {
            continue;
        }
        let path = seen_store_path(text(id), root.as_str());
        report.check(case, path, format!("{}/{}", env::temp_dir(), text(want)));
    }
}

#[test]
fn session_files_have_the_same_content() {
    let (golden, dir, mut report) = (golden("sys"), TempDir::new(), Report::default());
    let path = dir.join("deep/s.json");
    for case in list(&golden, "seen") {
        remove_seen_store(&path);
        if let Some(text) = field(case, "text") {
            dir.write("deep/s.json", text);
        }
        let seen = read_seen_store(&path);
        let stamps = seen.stamps.map(|stamps| {
            Json::Arr(stamps.iter().map(|(id, at)| Json::Arr(vec![Json::from(id), Json::Num(*at)])).collect())
        });
        report.check(case, to_json(&Json::strings(&seen.ids)), to_json(case.get("ids").unwrap()));
        report.check(case, stamps.unwrap_or_default(), case.get("stamps").unwrap().clone());
        report.check(case, seen.last_at, case.get("lastAt").and_then(Json::as_num));
    }
    for case in list(&golden, "writes") {
        let data = match case.get("ids") {
            Some(ids) => SeenWrite::Ids(items(ids).iter().map(|id| text(id).to_string()).collect()),
            None => {
                let stamps = items(case.get("stamps").unwrap()).iter().map(items);
                SeenWrite::Stamps(stamps.map(|pair| (text(&pair[0]), number(&pair[1]))).collect::<Map<f64>>())
            }
        };
        let before = env::now_ms();
        write_seen_store(&path, &data);
        let written = dir.read("deep/s.json");
        let written = match read_seen_store(&path).last_at {
            Some(at) => {
                assert!((before as f64..=env::now_ms() as f64).contains(&at));
                written.replace(&format!("\"lastAt\":{at}"), "\"lastAt\":777")
            }
            None => written,
        };
        report.check(case, written.as_str(), field(case, "text").unwrap());
        assert_eq!(fs::list_dir(&dir.join("deep")).unwrap(), ["s.json"]);
    }
}

/// A graph can be a pipe in tests and odd setups; a check must not wait for a reader.
#[test]
fn looking_whether_a_pipe_is_writable_does_not_wait() {
    if cfg!(windows) {
        return;
    }
    let dir = TempDir::new();
    let pipe = dir.join("pipe");
    assert!(Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || tell.send(fs::is_writable(&pipe)));
    assert_eq!(told.recv_timeout(std::time::Duration::from_secs(10)), Ok(true));
}
