//! The one form in which a file trigger is stored: relative to the project, with forward slashes.
//! Recall compares such paths, so a glob that could never match one is refused.
use super::parse::parse_glob;
use crate::js::{quote, text};
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::matching::normalize::{normalize_recall_file, real_path};
use crate::sys::fs::fail;
use crate::sys::path::{join, normalize, to_slash};

/// Why a trigger could never fire.
enum Problem {
    Outside,
    Root,
    Folder(String),
    Unsafe(String),
}

/// `pattern` in the stored form. An absolute glob inside the project becomes relative.
pub fn project_relative_glob(pattern: &str, root: &str) -> Result<String> {
    let refuse = |problem| Err(refusal(pattern, problem));
    let given = to_slash(text::trim(pattern));
    let relative = if is_rooted(&given) { below_root(&given, root) } else { given.clone() };
    if is_rooted(&relative) {
        return refuse(if same_folder(&given, root) { Problem::Root } else { Problem::Outside });
    }
    let path = normalize(&relative);
    if path == ".." || path.starts_with("../") {
        return refuse(Problem::Outside);
    }
    let bare = path.trim_end_matches('/');
    if bare == "." {
        return refuse(Problem::Root);
    }
    if bare != path || is_folder(root, bare)? {
        return refuse(Problem::Folder(bare.to_string()));
    }
    match parse_glob(&path) {
        Ok(_) => Ok(path),
        Err(reason) => refuse(Problem::Unsafe(reason)),
    }
}

/// `/x` or `C:/x`, on every system.
pub fn is_rooted(path: &str) -> bool {
    let after_drive = path.strip_prefix(|c: char| c.is_ascii_alphabetic()).and_then(|rest| rest.strip_prefix(':'));
    after_drive.unwrap_or(path).starts_with('/')
}

pub fn has_wildcard(path: &str) -> bool {
    path.contains(['*', '?', '[', '{'])
}

fn below_root(path: &str, root: &str) -> String {
    let base = to_slash(root);
    match path.strip_prefix(base.trim_end_matches('/')) {
        Some("") => String::new(),
        Some(rest) if rest.starts_with('/') => rest[1..].to_string(),
        _ => normalize_recall_file(path, root, None),
    }
}

/// Whether both paths lead to one folder, also through a link: macOS has `/tmp` for `/private/tmp`.
fn same_folder(a: &str, b: &str) -> bool {
    matches!((real_path(a), real_path(b)), (Some(a), Some(b)) if a == b)
}

/// A path that does not exist may be created later. Any other failure is reported.
fn is_folder(root: &str, path: &str) -> Result<bool> {
    // No file has a zero byte in its name, and the parser refuses it.
    if has_wildcard(path) || path.contains('\0') {
        return Ok(false);
    }
    let full = join(root, path);
    match std::fs::metadata(&full).map_err(|e| fail(&e, "stat", &full, None)) {
        Ok(meta) => Ok(meta.is_dir()),
        Err(e) if matches!(e.code, "ENOENT" | "ENOTDIR") => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn refusal(pattern: &str, problem: Problem) -> LessonsError {
    let given = quote(pattern);
    match problem {
        Problem::Outside => LessonsError::capture("TRIGGER_FILE_OUTSIDE_PROJECT", format!(
            "--trigger-file {given} points outside the project root. File triggers match \
             project-relative paths, so it would never fire — pass a glob relative to the project \
             root (e.g. \"src/cli/*.ts\")."
        )),
        Problem::Root => LessonsError::capture("TRIGGER_FILE_IS_PROJECT_ROOT", format!(
            "--trigger-file {given} is the project root itself, and file triggers match files. \
             Pass a glob such as \"src/cli/*.ts\"."
        )),
        Problem::Folder(path) => LessonsError::capture("TRIGGER_FILE_IS_DIRECTORY", format!(
            "--trigger-file {given} is a folder, and file triggers match files. \
             Use {} to match every file in it.",
            quote(&format!("{path}/**"))
        )),
        Problem::Unsafe(reason) => LessonsError::capture("UNSAFE_GLOB_PATTERN", format!(
            "--trigger-file {given} is outside the safe glob subset: {reason}. \
             Use only *, **, ?, [...] and {{a,b}}."
        )),
    }
}
