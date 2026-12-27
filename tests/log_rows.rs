//! Rows that are added to a log together, against the way they were added before: each one on its own.
mod common;

use common::{TempDir, random::Random};
use oncebit::js::{Json, to_json};
use oncebit::lessons::logs::jsonl::{self, Limits, cap};
use oncebit::sys::fs;

/// The old way, with a look at the last character and at the size for each row.
fn add_one(path: &str, record: &Json, limits: Limits) {
    let old = fs::read_text(path).unwrap_or_default();
    let line = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
    fs::make_parent(path).unwrap();
    fs::append_text(path, &format!("{line}{}\n", to_json(record))).unwrap();
    if fs::read_text(path).unwrap().len() as u64 > limits.trim_trigger_bytes {
        cap(path, limits.max_records, limits.trim_trigger_bytes / 2).unwrap();
    }
}

#[test]
fn rows_added_together_leave_the_file_that_single_rows_leave() {
    let (dir, mut random) = (TempDir::new(), Random::new(3));
    let (mut cuts, mut cuts_on_the_way) = (0, 0);
    for case in 0..1500 {
        let (together, single) = (dir.join(&format!("{case}/a/log.jsonl")), dir.join(&format!("{case}/b/log.jsonl")));
        let limits = Limits { max_records: 1 + random.below(12), trim_trigger_bytes: 60 + random.below(400) as u64 };
        if random.chance(70) {
            let start = random.text(&["{\"id\":1}\n", "{\"id\":22}\n", "\n", "{\"ts", "é\n", "no row"], 12);
            for path in [&together, &single] {
                fs::make_parent(path).unwrap();
                fs::write_text(path, &start).unwrap();
            }
        }
        for _ in 0..1 + random.below(3) {
            let row = |random: &mut Random| Json::strings([random.text(&["a", "long word ", "é"], 9)]);
            let rows: Vec<Json> = (0..random.below(7)).map(|_| row(&mut random)).collect();
            let size = |path: &str| fs::read_text(path).map_or(0, |text| text.len());
            jsonl::append(&together, &rows, limits);
            for (i, row) in rows.iter().enumerate() {
                let before = size(&single);
                add_one(&single, row, limits);
                let cut = size(&single) < before;
                cuts += usize::from(cut);
                cuts_on_the_way += usize::from(cut && i + 1 < rows.len());
            }
            assert_eq!(fs::read_text(&together).ok(), fs::read_text(&single).ok(), "{limits:?} {rows:?}");
        }
    }
    assert!(cuts > 200 && cuts_on_the_way > 100, "{cuts} cuts, {cuts_on_the_way} before the last row");
}

#[test]
fn no_rows_make_no_file_and_no_failure_reaches_the_caller() {
    let dir = TempDir::new();
    let limits = Limits { max_records: 5, trim_trigger_bytes: 1000 };
    jsonl::append(&dir.join("new/log.jsonl"), &[], limits);
    assert!(!fs::exists(&dir.join("new")));
    dir.write("file", "text");
    jsonl::append(&dir.join("file/log.jsonl"), &[Json::Null, Json::Null], limits);
    assert_eq!(dir.read("file"), "text");
}
