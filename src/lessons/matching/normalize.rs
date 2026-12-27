//! The path of a touched file in the form that file globs are written for: relative to the
//! project, with forward slashes.
use crate::sys::fs;
pub use crate::sys::links::{real_path, real_prefix};
use crate::sys::path::{dirname, is_absolute, relative, resolve, to_slash};

/// Reads `file` in any form a caller has: absolute, with `./` or with backslashes. A path outside
/// the project keeps its `../`. Pass `cwd` for a path that was typed in a shell.
pub fn normalize_recall_file(file: &str, root: &str, cwd: Option<&str>) -> String {
    let typed = to_slash(file);
    let path = match cwd {
        Some(cwd) => anchor_relative(typed, root, cwd),
        None => typed,
    };
    let direct = relativize(root, &path);
    if !direct.starts_with("../") {
        return direct;
    }
    // Outside, or one of the two paths goes through a link: macOS has `/tmp` for `/private/tmp`.
    let real = relativize(&real_prefix(root), &real_prefix(&resolve(root, &path)));
    if real.starts_with("../") { direct } else { real }
}

/// A relative path typed in `cwd`, a folder below the project. It is read from the project when it
/// names a file there, or when only the project has its folder. Else it is read as a shell does.
fn anchor_relative(typed: String, root: &str, cwd: &str) -> String {
    if is_absolute(&typed) || !is_below(root, cwd) {
        return typed;
    }
    let (from_root, from_cwd) = (resolve(root, &typed), resolve(cwd, &typed));
    let has_folder = |path: &str| fs::exists(&dirname(path));
    let keep = fs::exists(&from_root) || (has_folder(&from_root) && !has_folder(&from_cwd));
    if keep { typed } else { from_cwd }
}

/// Whether `dir` lies strictly inside `root`, also through a link.
fn is_below(root: &str, dir: &str) -> bool {
    let inside = |root: &str, dir: &str| {
        let path = relative(root, dir);
        !path.is_empty() && !path.starts_with("..") && !is_absolute(&path)
    };
    inside(root, dir) || inside(&real_prefix(root), &real_prefix(dir))
}

/// The root itself has no relative path, so it stays as given.
fn relativize(root: &str, path: &str) -> String {
    let relative = relative(root, &resolve(root, path));
    to_slash(if relative.is_empty() { path } else { &relative })
}
