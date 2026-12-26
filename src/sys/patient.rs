//! Pipes that do not block. The program at the other end may have made them so, and then "nothing there yet" and
//! "no room yet" look like failures.
use std::io::{ErrorKind, Read, Result, Write};
use std::thread::sleep;
use std::time::Duration;

/// A wait begins with short pauses. A server may wait for hours, so they get longer.
const FIRST_PAUSE: Duration = Duration::from_millis(5);
const LONGEST_PAUSE: Duration = Duration::from_millis(50);

/// Reads and writes as if the pipe did block.
pub struct Patient<T>(pub T);

impl<T: Read> Read for Patient<T> {
    fn read(&mut self, into: &mut [u8]) -> Result<usize> {
        wait(|| self.0.read(into))
    }
}

impl<T: Write> Write for Patient<T> {
    fn write(&mut self, from: &[u8]) -> Result<usize> {
        wait(|| self.0.write(from))
    }

    fn flush(&mut self) -> Result<()> {
        wait(|| self.0.flush())
    }
}

fn wait<T>(mut act: impl FnMut() -> Result<T>) -> Result<T> {
    let mut pause = FIRST_PAUSE;
    loop {
        match act() {
            Err(e) if e.kind() == ErrorKind::WouldBlock => sleep(pause),
            done => return done,
        }
        pause = LONGEST_PAUSE.min(pause * 2);
    }
}
