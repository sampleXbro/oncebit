//! A log with one JSON object per line. It is only for diagnosis, so no failure here ever
//! reaches the caller, and readers skip lines that a crash or an edit left broken.
use crate::js::text::trim;
use crate::js::{Json, parse_json, to_json};
use crate::sys::fs::{self, IoResult};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

/// How large a log may grow.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The newest records stay when the log is cut.
    pub max_records: usize,
    /// A larger file is cut to the records that fit in half of this size.
    pub trim_trigger_bytes: u64,
}

/// Adds one record, or drops it when the log cannot be written.
pub fn append(path: &str, record: &Json, limits: Limits) {
    let _ = try_append(path, record, limits);
}

fn try_append(path: &str, record: &Json, limits: Limits) -> IoResult<()> {
    fs::make_parent(path)?;
    // After a line that was cut off, the record needs a new one, or both are lost.
    let open_line = read_tail(path, 1).is_ok_and(|(last, _)| !matches!(last.as_slice(), [] | b"\n"));
    fs::append_text(path, &format!("{}{}\n", if open_line { "\n" } else { "" }, to_json(record)))?;
    if std::fs::metadata(path).is_ok_and(|meta| meta.len() > limits.trim_trigger_bytes) {
        cap(path, limits.max_records, limits.trim_trigger_bytes / 2)?;
    }
    Ok(())
}

/// Cuts the log to its newest records: at most `max_records` that fit in `max_bytes`. A record
/// that is too large on its own is dropped.
pub fn cap(path: &str, max_records: usize, max_bytes: u64) -> IoResult<()> {
    if !fs::exists(path) {
        return Ok(());
    }
    let text = fs::read_text(path)?;
    let lines: Vec<&str> = text.split('\n').filter(|line| !trim(line).is_empty()).collect();
    let mut kept = Vec::new();
    let mut room = max_bytes;
    for line in lines.iter().rev().filter(|line| (line.len() as u64) < max_bytes) {
        let size = line.len() as u64 + 1;
        if kept.len() >= max_records || size > room {
            break;
        }
        room -= size;
        kept.push(*line);
    }
    if kept.len() == lines.len() {
        return Ok(());
    }
    let newest: String = kept.iter().rev().flat_map(|line| [line, "\n"]).collect();
    fs::replace_text(path, &newest)
}

/// The records in the last `max_bytes` for which `accept` gives a value, oldest first. Empty
/// when the log is missing or cannot be read.
pub fn read<T>(path: &str, max_bytes: u64, accept: impl Fn(&Json) -> Option<T>) -> Vec<T> {
    let Ok((bytes, cut)) = read_tail(path, max_bytes) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    // The first line after a cut is not complete.
    let from = if cut { text.find('\n').map_or(0, |at| at + 1) } else { 0 };
    let lines = text[from..].split('\n').filter(|line| !trim(line).is_empty());
    lines.filter_map(|line| accept(&parse_json(line).ok()?)).collect()
}

/// The last `max_bytes` of a file, and whether there is more before them.
fn read_tail(path: &str, max_bytes: u64) -> io::Result<(Vec<u8>, bool)> {
    let mut file = File::open(path)?;
    let before = file.metadata()?.len().saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(before))?;
    let mut bytes = Vec::new();
    file.take(max_bytes).read_to_end(&mut bytes)?;
    Ok((bytes, before > 0))
}
