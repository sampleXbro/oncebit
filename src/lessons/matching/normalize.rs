//! The path of a touched file in the form that file globs are written for: relative to the
//! project, with forward slashes.
use crate::sys::path::{dirname, from_system, is_absolute, join, relative, resolve, to_slash};
use crate::sys::{env, fs};

/// More links than a real path has: `a -> b/../a` can lead back to itself for ever.
const MAX_LINKS: usize = 256;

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

/// `path` without links, or `None` when it cannot be read. As in AgentsMesh the letters stay as
/// given, where the system answers with the case on disk, and a `..` in a link is taken from its
/// text. So this proves nothing about where a file really is.
pub fn real_path(path: &str) -> Option<String> {
    follow_links(&resolve(&env::cwd(), path), &mut 0).ok()
}

/// The real path of the longest part that exists, and the rest as given: a file that is about to
/// be created has no real path yet.
pub fn real_prefix(path: &str) -> String {
    follow_links(&resolve(&env::cwd(), path), &mut 0).unwrap_or_else(|partly| partly)
}

/// Walks down `path` and replaces each link. The error holds the real part so far and the rest.
fn follow_links(path: &str, links: &mut usize) -> Result<String, String> {
    let (root, mut rest) = path.split_at(path.find('/').map_or(0, |at| at + 1));
    let mut real = root.to_string();
    while !rest.is_empty() {
        let (name, after) = rest.split_once('/').unwrap_or((rest, ""));
        real = enter(join(&real, name), links).ok_or_else(|| join(&real, rest))?;
        rest = after;
    }
    Ok(real)
}

/// The real path of `path`, where only the last part can be a link.
fn enter(path: String, links: &mut usize) -> Option<String> {
    if !std::fs::symlink_metadata(&path).ok()?.is_symlink() {
        return Some(path);
    }
    *links += 1;
    // The second check fails for a broken link and for a loop.
    if *links > MAX_LINKS || !fs::exists(&path) {
        return None;
    }
    let target = from_system(std::fs::read_link(&path).ok()?);
    follow_links(&resolve(&dirname(&path), &target), links).ok()
}
