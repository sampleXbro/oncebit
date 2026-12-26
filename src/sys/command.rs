//! Runs a program, waits for it and collects what it prints.
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

const MAX_OUTPUT_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// The exit code; -1 when the program did not start, ran too long or printed too much.
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    pub fn ok(&self) -> bool {
        self.status == 0
    }
}

pub fn run(command: &mut Command, timeout: Option<Duration>) -> Output {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let Ok(mut child) = command.spawn() else {
        return Output { status: -1, ..Output::default() };
    };
    let (stdout, stderr) = (collect(child.stdout.take()), collect(child.stderr.take()));
    let Some(status) = wait(&mut child, timeout) else {
        // Not joining the readers: a grandchild can hold the pipes open for long.
        return Output { status: -1, ..Output::default() };
    };
    let (stdout, stderr) = (stdout.join().unwrap_or_default(), stderr.join().unwrap_or_default());
    let whole = stdout.len() as u64 <= MAX_OUTPUT_BYTES && stderr.len() as u64 <= MAX_OUTPUT_BYTES;
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    Output { status: if whole { status } else { -1 }, stdout: text(stdout), stderr: text(stderr) }
}

fn collect(pipe: Option<impl Read + Send + 'static>) -> JoinHandle<Vec<u8>> {
    spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = pipe {
            // A failed read keeps what came before it.
            let _ = pipe.take(MAX_OUTPUT_BYTES + 1).read_to_end(&mut bytes);
        }
        bytes
    })
}

/// The exit code, or `None` after the time limit.
fn wait(child: &mut Child, timeout: Option<Duration>) -> Option<i32> {
    let Some(limit) = timeout else {
        return Some(child.wait().ok().and_then(|status| status.code()).unwrap_or(-1));
    };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.code().unwrap_or(-1)),
            Ok(None) if started.elapsed() < limit => sleep(Duration::from_millis(2)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}
