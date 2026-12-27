//! Checks that a path stays inside a folder once links are followed.
use super::env::{self, absolute};
use super::fs::{self, IoFail, IoResult};
use super::path::{basename, dirname, is_inside, join, to_slash};
use super::retry::retry_transient;

/// Whether `target` ends up inside `root`. A link to nowhere does not, so nothing gets created
/// at its far end.
pub fn resolves_inside_root(root: &str, target: &str) -> bool {
    real_inside(&absolute(root), &absolute(target), false)
}

/// Whether `target` is below `root` as written and also once links are followed. A link to
/// nowhere counts as a missing file, which the caller finds out when it opens the path.
pub fn path_inside_root(root: &str, target: &str) -> bool {
    let (root, target) = (absolute(root), absolute(target));
    is_inside(&target, &root) && real_inside(&root, &target, true)
}

/// Writes a file of the project `root`, and the folders above it. A full disk leaves the old text, and a link and the
/// access rights stay.
pub fn write_inside(root: &str, path: &str, text: &str) -> IoResult<()> {
    assert_inside(root, path)?;
    fs::make_parent(path)?;
    if !fs::exists(path) {
        return fs::replace_text(path, text);
    }
    let path = &fs::real_path(path)?;
    // The rename would replace a read-only file, although the user locked it.
    fs::append_text(path, "")?;
    let mode = fs::mode(path);
    let written = fs::write_beside(path, text).and_then(|temp| {
        mode.map_or(Ok(()), |mode| fs::set_mode(&temp, mode))?;
        retry_transient(|| fs::rename(&temp, path))
    });
    written.inspect_err(|_| drop(fs::remove_all(&fs::temp_name(path))))
}

/// Fails when a link would lead a write to `path` out of the checkout of the project `root`.
pub fn assert_inside(root: &str, path: &str) -> IoResult<()> {
    if !leads_outside(root, path) {
        return Ok(());
    }
    let message = format!(
        "A link leads {} out of the checkout of {}, or into a Git folder, where oncebit does not write. Replace the link \
         with a real file or folder.",
        to_slash(path), to_slash(root)
    );
    Err(IoFail { code: "PATH_OUTSIDE_PROJECT", message })
}

/// Whether a link leads out of the checkout, into a folder of Git or to nowhere. A path that cannot be used at all,
/// such as one through a file, does not count: the write itself will say why.
fn leads_outside(root: &str, path: &str) -> bool {
    let of_git = |rest: &str| rest.split('/').any(|name| name.eq_ignore_ascii_case(".git"));
    match (canonical(&absolute(path), false), canonical(&absolute(root), false).map(|root| checkout_top(&root))) {
        (Ok(path), Ok(top)) => !is_inside(&path, &top) || of_git(&path[top.len()..]),
        (Err(fail), _) | (_, Err(fail)) => fail.code == "ENOENT",
    }
}

/// The top folder of the Git checkout with the project `root`, a real path, else `root`. Projects of one repository may share files.
/// A home folder under Git is no such repository.
fn checkout_top(root: &str) -> String {
    let homes = env::home_dirs();
    let mut dir = root.to_string();
    while !env::is_home(&homes, &dir) {
        if fs::exists(&join(&dir, ".git")) {
            return dir;
        }
        let parent = dirname(&dir);
        if parent == dir {
            break;
        }
        dir = parent;
    }
    root.to_string()
}

fn real_inside(root: &str, target: &str, allow_dangling: bool) -> bool {
    let (root, target) = (canonical(root, allow_dangling), canonical(target, allow_dangling));
    root.is_ok_and(|root| target.is_ok_and(|target| is_inside(&target, &root)))
}

/// The real path of what exists, followed by the missing part as written. `ENOENT` means a link to nowhere.
fn canonical(path: &str, allow_dangling: bool) -> IoResult<String> {
    match fs::real_path(path) {
        Err(fail) if fail.code == "ENOENT" && (allow_dangling || !fs::is_link(path)) => {
            let parent = dirname(path);
            if parent == path { Ok(parent) } else { Ok(join(&canonical(&parent, allow_dangling)?, basename(path))) }
        }
        real => real,
    }
}
