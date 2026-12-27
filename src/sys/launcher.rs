//! Whether Git can start a program later, when this process and its environment are gone.
use super::env::var;
use super::path::join;

/// A folder that is on PATH only while npx (its `_npx` cache) or a package script runs.
fn is_transient_bin_dir(dir: &str) -> bool {
    let parts: Vec<&str> = dir.split(['/', '\\']).filter(|part| !part.is_empty()).collect();
    parts.contains(&"_npx") || parts.ends_with(&["node_modules", ".bin"])
}

/// Whether `sh` finds a program, as Git starts a merge driver. On Windows it adds `.exe` to a name, but no other ending.
/// Transient folders do not count.
pub fn shell_finds(program: &str) -> bool {
    let endings: &[&str] = if cfg!(windows) { &["", ".exe"] } else { &[""] };
    is_on_path(program, &search_path(), endings)
}

/// Whether a program can only be started through a shell on Windows, because npm made a script for it.
pub fn needs_a_shell(program: &str) -> bool {
    cfg!(windows) && is_only_a_script(program, &search_path())
}

pub fn is_only_a_script(program: &str, folders: &[String]) -> bool {
    is_on_path(program, folders, &[".cmd"]) && !is_on_path(program, folders, &[".exe"])
}

fn search_path() -> Vec<String> {
    let path = var("PATH").unwrap_or_default();
    let folders = path.split(if cfg!(windows) { ';' } else { ':' });
    folders.filter(|dir| !dir.is_empty() && !is_transient_bin_dir(dir)).map(str::to_string).collect()
}

/// Whether one of the folders has a file with this name and one of the endings.
pub fn is_on_path(program: &str, folders: &[String], endings: &[&str]) -> bool {
    !program.is_empty() && folders.iter().any(|dir| endings.iter().any(|ending| is_file(&join(dir, &format!("{program}{ending}")))))
}

/// A folder can have the name of a program: a zip file is often unpacked like that.
fn is_file(path: &str) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file())
}
