//! Text paths with the rules of `node:path` (POSIX form). On Windows a drive such as `C:/` is a root too. `join`, `resolve`
//! and `relative` also take the paths of the system there, and answer with forward slashes.
use crate::js::text::lower;
use std::borrow::Cow;
use std::path::Path;

/// The root (`/`, `C:/` or `//server/share/`) and the rest.
pub(super) fn split_root(path: &str) -> (&str, &str) {
    let windows = if cfg!(windows) { windows_root(path) } else { None };
    path.split_at(windows.unwrap_or(usize::from(path.starts_with('/'))))
}

/// How long the root is when it is a drive or a shared folder of the network.
fn windows_root(path: &str) -> Option<usize> {
    if path.as_bytes().get(1..3) == Some(b":/") {
        return Some(3);
    }
    let (server, rest) = path.strip_prefix("//")?.split_once('/')?;
    let share = rest.find('/').map_or(rest.len(), |at| at + 1);
    let named = !server.is_empty() && !rest.is_empty() && !rest.starts_with('/');
    named.then_some(2 + server.len() + 1 + share)
}

pub fn is_absolute(path: &str) -> bool {
    !split_root(path).0.is_empty()
}

/// Resolve `.` and `..` in slash-separated text.
fn squash(rest: &str, rooted: bool) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('/').filter(|part| !part.is_empty() && *part != ".") {
        if part != ".." {
            parts.push(part);
        } else if parts.last().is_some_and(|last| *last != "..") {
            parts.pop();
        } else if !rooted {
            parts.push("..");
        }
    }
    parts.join("/")
}

/// `path.normalize`: keeps a trailing slash.
pub fn normalize(path: &str) -> String {
    let (root, rest) = split_root(path);
    let body = squash(rest, !root.is_empty());
    let tail = if path.ends_with('/') && !body.is_empty() { "/" } else { "" };
    match (root, body.as_str()) {
        ("", "") if path.ends_with('/') && !path.is_empty() => "./".into(),
        ("", "") => ".".into(),
        _ => format!("{root}{body}{tail}"),
    }
}

/// `C:\a` and `\\?\C:\a` as `C:/a`, where a program can hand them over.
fn plain(path: &str) -> Cow<'_, str> {
    if cfg!(windows) { from_windows(path).into() } else { path.into() }
}

/// One slash between the two: Windows reads two at the start as the name of a server.
fn below(base: &str, more: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), more.trim_start_matches('/'))
}

/// `path.join`
pub fn join(base: &str, more: &str) -> String {
    let (base, more) = (plain(base), plain(more));
    match (base.is_empty(), more.is_empty()) {
        (_, true) => normalize(&base),
        (true, _) => normalize(&more),
        _ => normalize(&below(&base, &more)),
    }
}

/// `path.resolve(base, path)` where `base` is absolute.
pub fn resolve(base: &str, path: &str) -> String {
    let (base, path) = (plain(base), plain(path));
    let full = match split_root(&path).0 {
        "" => below(&base, &path),
        // `/x` lies on the drive of `base`.
        "/" => below(split_root(&base).0, &path),
        _ => path.into_owned(),
    };
    let (root, rest) = split_root(&full);
    format!("{root}{}", squash(rest, true))
}

/// `path.dirname`
pub fn dirname(path: &str) -> String {
    let (root, rest) = split_root(path);
    let rest = rest.trim_end_matches('/');
    match rest.rfind('/') {
        Some(at) => format!("{root}{}", &rest[..at]),
        None if root.is_empty() => ".".into(),
        None => root.into(),
    }
}

/// `path.basename`
pub fn basename(path: &str) -> &str {
    let path = split_root(path).1.trim_end_matches('/');
    path.rsplit('/').next().unwrap_or(path)
}

/// `path.relative(from, to)` for absolute paths. On another drive it is `to` itself.
pub fn relative(from: &str, to: &str) -> String {
    let (from, to) = (resolve("/", from), resolve("/", to));
    let same = |a: &str, b: &str| same_path(a, b, cfg!(windows));
    let root = |path| split_root(path).0.trim_end_matches('/');
    if !same(root(&from), root(&to)) {
        return to;
    }
    let a: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    let b: Vec<&str> = to.split('/').filter(|part| !part.is_empty()).collect();
    let common = a.iter().zip(&b).take_while(|(x, y)| same(x, y)).count();
    let up = std::iter::repeat_n("..", a.len() - common);
    up.chain(b[common..].iter().copied()).collect::<Vec<_>>().join("/")
}

/// Whether two paths, or parts of them, are one name. Windows does not look at capital letters.
pub fn same_path(a: &str, b: &str, windows: bool) -> bool {
    a == b || windows && lower(a) == lower(b)
}

/// Whether `target` is `root` or lies below it. Both are absolute and resolved.
pub fn is_inside(target: &str, root: &str) -> bool {
    target == root || target.strip_prefix(root).is_some_and(|rest| root.ends_with('/') || rest.starts_with('/'))
}

/// Backslashes shown and stored as forward slashes.
pub fn to_slash(path: &str) -> String {
    path.replace('\\', "/")
}

/// A path as the system names it, with forward slashes. Only Windows separates folders with a
/// backslash; elsewhere it is part of a name.
pub fn from_system(path: impl AsRef<Path>) -> String {
    let path = path.as_ref().to_string_lossy();
    if cfg!(windows) { from_windows(&path) } else { path.into_owned() }
}

/// `C:\a`, `\\?\C:\a` (a real path) and `/C:/a` (from the address of a file) as `C:/a`.
pub fn from_windows(path: &str) -> String {
    let path = to_slash(path);
    if let Some(share) = path.strip_prefix("//?/UNC/") {
        return format!("//{share}");
    }
    let plain = path.strip_prefix("//?/").or_else(|| path.strip_prefix('/'));
    plain.filter(|plain| plain.get(1..3) == Some(":/")).map_or_else(|| path.clone(), str::to_string)
}
