//! A log with one JSON object per line. It is only for diagnosis, so no failure here ever
//! reaches the caller, and readers skip lines that a crash or an edit left broken.
use crate::js::text::trim;
use crate::js::{Json, parse_json, to_json};
use crate::lessons::work::note;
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

/// Adds records, or drops them when the log cannot be written.
pub fn append(path: &str, records: &[Json], limits: Limits) {
    let _ = try_append(path, records, limits);
}

fn try_append(path: &str, records: &[Json], limits: Limits) -> IoResult<()> {
    if records.is_empty() {
        return Ok(());
    }
    fs::make_parent(path)?;
    // After a line that was cut off, a record needs a new one, or both are lost.
    let open_line = read_tail(path, 1).is_ok_and(|(last, _)| !matches!(last.as_slice(), [] | b"\n"));
    let mut lines = String::from(if open_line { "\n" } else { "" });
    for record in records {
        lines += &to_json(record);
        lines.push('\n');
    }
    let size = || std::fs::metadata(path).map_or(0, |meta| meta.len());
    if records.len() > 1 && size() + lines.len() as u64 > limits.trim_trigger_bytes {
        // The log is cut right after the record that makes it too large, and the next ones go behind the cut.
        records.iter().for_each(|record| append(path, std::slice::from_ref(record), limits));
        return Ok(());
    }
    note(|work| work.logs_written += 1);
    fs::append_text(path, &lines)?;
    if size() > limits.trim_trigger_bytes {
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
    read_text(path, max_bytes).split('\n').filter_map(|line| read_line(line, &accept)).collect()
}

/// The record in one line, if it is a whole one that `accept` takes.
pub fn read_line<T>(line: &str, accept: impl Fn(&Json) -> Option<T>) -> Option<T> {
    note(|work| work.rows_parsed += 1);
    accept(&parse_json(line).ok()?)
}

/// The lines in the last `max_bytes`, without parsing them.
pub fn read_text(path: &str, max_bytes: u64) -> String {
    let Ok((bytes, cut)) = read_tail(path, max_bytes) else { return String::new() };
    note(|work| work.logs_read += 1);
    let mut text = String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    // The first line after a cut is not complete.
    if let Some(end) = text.find('\n').filter(|_| cut) {
        text.drain(..=end);
    }
    text
}

/// The last `max_bytes` of a file, and whether there is more before them.
fn read_tail(path: &str, max_bytes: u64) -> io::Result<(Vec<u8>, bool)> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let before = size.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(before))?;
    let mut bytes = Vec::with_capacity((size - before) as usize);
    file.take(max_bytes).read_to_end(&mut bytes)?;
    Ok((bytes, before > 0))
}
