//! Follows links name by name, where the system does it in one call.
use super::path::{dirname, from_system, join, resolve, split_root};
use super::{env, fs};

/// More links than a real path has: `a -> b/../a` can lead back to itself for ever.
const MAX_LINKS: usize = 256;

/// `path` without links, or `None` when it cannot be read. As in AgentsMesh the letters stay as
/// given, where the system answers with the case on disk, and a `..` in a link is taken from its
/// text. So this proves nothing about where a file really is.
pub fn real_path(path: &str) -> Option<String> {
    follow_links(&env::absolute(path), &mut 0).ok()
}

/// The real path of the longest part that exists, and the rest as given: a file that is about to
/// be created has no real path yet.
pub fn real_prefix(path: &str) -> String {
    follow_links(&env::absolute(path), &mut 0).unwrap_or_else(|partly| partly)
}

/// Walks down `path` and replaces each link. The error holds the real part so far and the rest.
fn follow_links(path: &str, links: &mut usize) -> Result<String, String> {
    let (root, mut rest) = split_root(path);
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
