//! Exact targets of an AgentsMesh project: from the snapshot of the sync adapter while it is
//! current, else from its two sources. Keep the snapshot header in sync with cache.mjs.
use super::Result;
use super::projection::{parse_graph, parse_links, project};
use super::storage::read;
use oncebit::Index;
use oncebit::lessons::graph::paths::{LESSONS_GRAPH_PATH, find_lessons_root};
use std::path::PathBuf;

const LINKS_PATH: &str = ".oncebit/links.json";

struct Sources {
    root: PathBuf,
    graph: String,
    links: Option<String>,
}

impl Sources {
    fn read() -> Result<Self> {
        let root = find_lessons_root(".").map(PathBuf::from).filter(|root| root.join(LESSONS_GRAPH_PATH).exists());
        let root = root.ok_or_else(|| format!("no AgentsMesh lessons here: {LESSONS_GRAPH_PATH} is not in this folder or above it"))?;
        let links = root.join(LINKS_PATH);
        Ok(Self {
            graph: read(&root.join(LESSONS_GRAPH_PATH))?,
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
    snapshot(&sources).or_else(|_| {
        let graph = parse_graph(&sources.graph).map_err(|e| format!("{LESSONS_GRAPH_PATH}: {e}"))?;
        let links = parse_links(sources.links.as_deref().unwrap_or("[]")).map_err(|e| format!("{LINKS_PATH}: {e}"))?;
        project(&graph, &links)
    })
}

/// Reports a snapshot that `load` would pass over.
pub(super) fn validate() -> Result<Index> {
    snapshot(&Sources::read()?)
}

fn snapshot(sources: &Sources) -> Result<Index> {
    const INVALID: &str = "damaged AgentsMesh index, rerun the sync adapter";
    let cached = read(&sources.root.join(".oncebit/cache/agentsmesh.idx"))?;
    let (header, records) = cached.split_once('\n').ok_or(INVALID)?;
    let mut fields = header.split(' ');
    if fields.next() != Some("agentsmesh-v2") {
        return Err("unsupported AgentsMesh index, rerun the sync adapter".into());
    }
    let links = sources.links.as_deref().map_or_else(|| "-".to_string(), stamp);
    if fields.next() != Some(stamp(&sources.graph).as_str()) || fields.next() != Some(links.as_str()) {
        return Err("stale AgentsMesh index, rerun the sync adapter".into());
    }
    // Verify the exact UTF-8 bytes before parsing, including complete-record loss.
    let size = fields.next().and_then(|s| s.parse::<usize>().ok());
    let checksum = fields.next();
    let count = fields.next().and_then(|s| s.parse::<usize>().ok());
    if fields.next().is_some()
        || size != Some(records.len())
        || checksum != Some(stamp(records).as_str())
    {
        return Err(INVALID.into());
    }
    let index = Index::parse(records).map_err(|e| format!("{INVALID}: {e}"))?;
    if count != Some(index.len()) {
        return Err(INVALID.into());
    }
    Ok(index)
}
