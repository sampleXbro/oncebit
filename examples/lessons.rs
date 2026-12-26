//! Capture a lesson and get it back before the next edit, in a project of its own.
use oncebit::lessons::{
    AddInput, AddOptions, AddTriggers, Query, RecallOptions, capture_lesson, recall_lessons,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::temp_dir().join(format!("oncebit-lessons-{}", std::process::id()));
    std::fs::create_dir(&folder)?;
    let shown = capture_and_recall(&folder.to_string_lossy());
    std::fs::remove_dir_all(&folder)?;
    println!("{}", shown?);
    Ok(())
}

fn capture_and_recall(root: &str) -> Result<String, Box<dyn Error>> {
    let lesson = AddInput {
        rule: "Keep quoted paths when a link is rewritten.".into(),
        topic: "links".into(),
        triggers: AddTriggers { files: vec!["src/links/*.ts".into()], ..Default::default() },
        evidence: vec!["test:quoted-paths".into()],
        ..Default::default()
    };
    let options = AddOptions { allow_new_topic: true, topic_summary: Some("Rewriting links".into()), ..Default::default() };
    capture_lesson(root, &lesson, &options)?;

    let query = Query { file: Some("src/links/rewrite.ts".into()), ..Default::default() };
    let recalled = recall_lessons(root, &query, &RecallOptions::default());
    let found = recalled.lessons.first().ok_or("nothing recalled")?;
    Ok(format!("{}: {}", found.id, found.lesson.rule))
}
