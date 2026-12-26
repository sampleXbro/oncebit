//! Tells whether a process still runs and when it started. The start goes into a lock and is
//! compared as text, so it must read the same here and in AgentsMesh.
use crate::js::text::trim;
use crate::sys::{command, env, fs};
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq)]
pub enum Process {
    Gone,
    /// With its start identity where the system tells it: a later process with the same pid
    /// has another one.
    Running(Option<String>),
}

/// A process that cannot be looked up counts as running, so its lock is left alone.
pub fn look_up(pid: f64) -> Process {
    if pid.fract() != 0.0 || pid < 1.0 || pid > f64::from(i32::MAX) {
        return Process::Gone;
    }
    let pid = pid as u32;
    match std::env::consts::OS {
        "windows" => from_tasklist(pid),
        "linux" => from_proc("/proc", pid).unwrap_or_else(|| from_kill(pid)),
        _ => from_ps(pid).unwrap_or_else(|| from_kill(pid)),
    }
}

/// The start identity of this process, asked once. Windows has no cheap way to tell it.
pub fn self_identity() -> Option<&'static str> {
    static START: LazyLock<Option<String>> = LazyLock::new(|| match look_up(f64::from(env::pid())) {
        Process::Running(start) => start,
        Process::Gone => None,
    });
    if cfg!(windows) { None } else { START.as_deref() }
}

/// Reads `/proc`, given as `proc`. `None` when that does not tell: it can hide the processes of
/// other users, and pid 1 with them.
pub fn from_proc(proc: &str, pid: u32) -> Option<Process> {
    match fs::read_text(&format!("{proc}/{pid}/stat")) {
        Ok(stat) => {
            let boot_id = fs::read_text(&format!("{proc}/sys/kernel/random/boot_id")).unwrap_or_default();
            Some(Process::Running(linux_start_identity(&stat, &boot_id)))
        }
        Err(fail) if fail.code == "ENOENT" && fs::exists(&format!("{proc}/1")) => Some(Process::Gone),
        Err(_) => None,
    }
}

/// `<boot id>:<start ticks>`: setting the clock does not change it.
pub fn linux_start_identity(stat: &str, boot_id: &str) -> Option<String> {
    // The third field follows "(name) ", and the start time is the 22nd.
    let start = stat.get(stat.rfind(')')? + 2..)?.split(' ').nth(19)?;
    let boot = trim(boot_id);
    let known = !start.is_empty() && start.bytes().all(|b| b.is_ascii_digit()) && !boot.is_empty();
    known.then(|| format!("{boot}:{start}"))
}

fn from_ps(pid: u32) -> Option<Process> {
    let found = ask("ps", &["-o", "lstart=", "-p", &pid.to_string()]);
    let start = trim(&found.stdout);
    (found.ok() && !start.is_empty()).then(|| Process::Running(Some(start.to_string())))
}

/// Also works in a macOS sandbox, where `ps` may not start. A process of another user refuses
/// the signal, but it is there.
pub fn from_kill(pid: u32) -> Process {
    let gone = ask("kill", &["-0", &pid.to_string()]).stderr.contains("No such process");
    if gone { Process::Gone } else { Process::Running(None) }
}

/// Prints a row with the quoted pid, or a sentence in the language of the system.
fn from_tasklist(pid: u32) -> Process {
    let found = ask("tasklist", &["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
    let gone = found.ok() && !found.stdout.contains(&format!("\"{pid}\""));
    if gone { Process::Gone } else { Process::Running(None) }
}

fn ask(program: &str, args: &[&str]) -> command::Output {
    // UTC and the C locale keep the printed start time equal in every shell.
    command::run(Command::new(program).args(args).env("LC_ALL", "C").env("TZ", "UTC"), Some(PROBE_TIMEOUT))
}
