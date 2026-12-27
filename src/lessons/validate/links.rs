//! Links to lessons, files and names that are gone. They are advice, so nothing here is an error.
use super::liveness::new_name;
use crate::lessons::finding::Finding;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::graph::{Graph, place};
use crate::links::{Link, parse_links};
use crate::sys::{fs, regular::{MAX_BYTES, read_regular}};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// Nothing without a links file.
pub fn link_findings(root: &str, graph: &Graph, files: Option<&ProjectFiles>) -> Vec<Finding> {
    let path = format!("{root}/{}", place::links());
    if Path::new(&path).symlink_metadata().is_err() {
        return Vec::new();
    }
    let links = match read_regular(Path::new(&path)).map_err(|error| error.to_string()).and_then(|text| parse_links(&text)) {
        Ok(links) => links,
        Err(error) => return vec![Finding::warning("LINKS_UNREADABLE", format!("{}: {error}", place::links()))],
    };
    let broken = links.broken.into_iter().map(|problem| Finding::warning("LINK_INVALID", problem));
    let gone = missing_names(root, graph, &links.good);
    broken.chain(links.good.iter().filter_map(|link| check(root, graph, files, &gone, link))).collect()
}

/// Why a link has no effect on its lesson.
fn unavailable(graph: &Graph, id: &str) -> Option<String> {
    match graph.lessons.get(id) {
        None => Some(format!("there is no lesson \"{id}\"")),
        Some(lesson) if !lesson.is_active() => Some(format!("lesson \"{id}\" is {}", lesson.status.name())),
        Some(lesson) if lesson.always => Some(format!("lesson \"{id}\" is shown with every task")),
        Some(_) => None,
    }
}

/// A file, and the last word of a symbol.
type Name<'l> = (&'l str, &'l str);

/// The names that are not in their file any more. Each file is read once, however many links name it.
fn missing_names<'l>(root: &str, graph: &Graph, links: &'l [Link]) -> HashSet<Name<'l>> {
    let mut wanted: BTreeMap<&str, HashSet<&str>> = BTreeMap::new();
    for link in links.iter().filter(|link| unavailable(graph, &link.id).is_none()) {
        if let (Some(file), Some(word)) = (link.file.as_deref(), link.symbol.as_deref().and_then(last_word)) {
            wanted.entry(file).or_default().insert(word);
        }
    }
    let mut gone = HashSet::new();
    for (file, mut words) in wanted {
        // A file that cannot be read, or is very large, proves nothing.
        let path = format!("{root}/{file}");
        let is_small = Path::new(&path).metadata().is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_BYTES as u64);
        let Some(Ok(text)) = is_small.then(|| fs::read_any(&path)) else { continue };
        for word in text.split(|c| !is_name(c)) {
            words.remove(word);
        }
        gone.extend(words.into_iter().map(|word| (file, word)));
    }
    gone
}

fn check(root: &str, graph: &Graph, files: Option<&ProjectFiles>, gone: &HashSet<Name>, link: &Link) -> Option<Finding> {
    let id = &link.id;
    if let Some(reason) = unavailable(graph, id) {
        return Some(Finding::warning("LINK_UNAVAILABLE", format!("A link has no effect: {reason}. Remove it from {}.", place::links())));
    }
    let file = link.file.as_deref()?;
    let path = format!("{root}/{file}");
    if !fs::exists(&path) {
        let now = files.map_or_else(String::new, |files| new_name(file, files));
        let message = format!("A link of lesson \"{id}\" names {file}, which does not exist.{now}");
        return Some(Finding::warning("LINK_FILE_MISSING", message).lesson(id));
    }
    let name = link.symbol.as_deref()?;
    gone.contains(&(file, last_word(name)?)).then(|| {
        let message = format!("A link of lesson \"{id}\" names \"{name}\", which is no longer in {file}.");
        Finding::warning("LINK_SYMBOL_MISSING", message).lesson(id)
    })
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// `render` of `Page::render()`.
fn last_word(symbol: &str) -> Option<&str> {
    symbol.split(|c| !is_name(c)).rfind(|word| !word.is_empty())
}
