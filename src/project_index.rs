//! Exact targets of the rules of a project: from the snapshot that `sync` of the Node.js library makes while it is
//! current, else from its two sources. Keep the header in line with `adapters/node/cache.mjs`.
use super::Result;
use super::projection::{parse_graph, project};
use super::storage::read;
use oncebit::Index;
use oncebit::links::{LINKS_PATH, parse_links};
use oncebit::lessons::graph::{paths::{find_lessons_root, graph_file_path}, place};
use oncebit::sys::fs;
use oncebit::sys::console::notice;
use std::path::PathBuf;

const SNAPSHOT: &str = ".oncebit/cache/project.idx";
const DAMAGED: &str = "damaged snapshot of the project, run `sync` again";

struct Sources {
    root: PathBuf,
    /// The path of the graph for messages.
    name: &'static str,
    graph: String,
    links: Option<String>,
}

impl Sources {
    fn read() -> Result<Self> {
        let root = find_lessons_root(".").filter(|root| fs::exists(&graph_file_path(root)));
        let root = root.ok_or("there are no rules here: no lessons.json in this folder or above it")?;
        let name = place::graph();
        let root = PathBuf::from(root);
        let links = root.join(LINKS_PATH);
        Ok(Self {
            graph: read(&root.join(name))?,
            name,
            links: if links.try_exists()? { Some(read(&links)?) } else { None },
            root,
        })
    }
}

// Change detector for an expendable cache only. It does not authenticate data.
fn stamp(raw: &str) -> String {
    let n = raw.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("{n:016x}")
}

pub(super) fn load() -> Result<Index> {
    let sources = Sources::read()?;
    snapshot(&sources).or_else(|error| {
        // An old or missing snapshot is normal. A damaged one tells of a broken disk or tool.
        if error.to_string().starts_with(DAMAGED) {
            notice(&format!("{DAMAGED}. The graph and the links are read instead."));
        }
        let graph = parse_graph(&sources.graph).map_err(|e| format!("{}: {e}", sources.name))?;
        let links = parse_links(sources.links.as_deref().unwrap_or("[]")).map_err(|e| format!("{LINKS_PATH}: {e}"))?;
        for problem in &links.broken {
            notice(problem);
        }
        project(&graph, &links.good)
    })
}

/// Reports a snapshot that `load` would pass over.
pub(super) fn validate() -> Result<Index> {
    let sources = Sources::read()?;
    if sources.root.join(SNAPSHOT).symlink_metadata().is_err() {
        return Err(format!("no snapshot in {SNAPSHOT} yet, run `sync` of the Node.js library").into());
    }
    snapshot(&sources)
}

fn snapshot(sources: &Sources) -> Result<Index> {
    let cached = read(&sources.root.join(SNAPSHOT))?;
    let (header, records) = cached.split_once('\n').ok_or(DAMAGED)?;
    let mut fields = header.split(' ');
    if fields.next() != Some("oncebit-project-v1") {
        return Err("unsupported snapshot of the project, run `sync` again".into());
    }
    let links = sources.links.as_deref().map_or_else(|| "-".to_string(), stamp);
    if fields.next() != Some(stamp(&sources.graph).as_str()) || fields.next() != Some(links.as_str()) {
        return Err("stale snapshot of the project, run `sync` again".into());
    }
    // Verify the exact UTF-8 bytes before parsing, including complete-record loss.
    let size = fields.next().and_then(|s| s.parse::<usize>().ok());
    let checksum = fields.next();
    let count = fields.next().and_then(|s| s.parse::<usize>().ok());
    if fields.next().is_some()
        || size != Some(records.len())
        || checksum != Some(stamp(records).as_str())
    {
        return Err(DAMAGED.into());
    }
    let index = Index::parse(records).map_err(|e| format!("{DAMAGED}: {e}"))?;
    if count != Some(index.len()) {
        return Err(DAMAGED.into());
    }
    Ok(index)
}
