//! A second setup, and files that are in its way.
mod common;

use common::TempDir;
use oncebit::lessons::init::agents::agent;
use oncebit::lessons::init::{FileChange, init_lessons};

/// Git for Windows writes files like this with `core.autocrlf`.
#[test]
fn a_checkout_with_the_line_ends_of_windows_stays_as_it_is() {
    let dir = TempDir::new();
    let claude = [agent("claude").unwrap()];
    let files: Vec<String> = init_lessons(&dir.path(), Some(&claude)).unwrap().files.into_iter().map(|(path, _)| path).collect();
    let read = || files.iter().map(|path| std::fs::read_to_string(path).unwrap()).collect::<Vec<_>>();
    let checked_out: Vec<String> = read().iter().map(|text| text.replace('\n', "\r\n")).collect();
    files.iter().zip(&checked_out).for_each(|(path, text)| std::fs::write(path, text).unwrap());
    let again = init_lessons(&dir.path(), Some(&claude)).unwrap();
    assert_eq!(read(), checked_out);
    assert_eq!((again.files(FileChange::Kept).count(), again.files.len()), (7, 7));
    assert!(!again.gitignore_updated && !again.gitattributes_updated);
}

/// The message must not blame a link.
#[test]
fn a_file_where_a_folder_belongs_is_named_as_such() {
    let dir = TempDir::new();
    dir.write(".claude/skills", "a file");
    let said = init_lessons(&dir.path(), None).unwrap().warnings.concat();
    assert!(said.contains(".claude/skills") && !said.contains("through a link"), "{said}");
}
