//! `agentsmesh generate` writes hooks only when `hooks` is one of the features in the settings.
use crate::js::{Json, Map};
use crate::sys::fs::read_text;
use crate::sys::path::join;
use crate::yaml::parse;

const CONFIG_FILE: &str = "agentsmesh.yaml";
const LOCAL_CONFIG_FILE: &str = "agentsmesh.local.yaml";

/// Why the recall hook cannot reach any tool, if the list of features leaves the hooks out.
pub fn hooks_feature_off_warning(config_dir: &str) -> Option<String> {
    let project = read_map(config_dir, CONFIG_FILE)?;
    let local = read_map(config_dir, LOCAL_CONFIG_FILE);
    let of_local = local.as_ref().and_then(features).filter(|features| !features.is_empty());
    let (file, features) = match of_local {
        Some(features) => (LOCAL_CONFIG_FILE, features),
        // Without a list every feature is on.
        None => (CONFIG_FILE, features(&project)?),
    };
    let is_off = !features.iter().any(|feature| feature.as_str() == Some("hooks"));
    is_off.then(|| format!(
        "The lessons recall hook will not reach any tool: `hooks` is not in `features` in {file}. \
         Add `hooks` to `features` in {file}, then run 'agentsmesh generate'."
    ))
}

fn features(config: &Map<Json>) -> Option<&[Json]> {
    config.get("features")?.as_arr()
}

/// The settings in a file, or `None` when there are none or they cannot be read.
fn read_map(dir: &str, file: &str) -> Option<Map<Json>> {
    match parse(&read_text(&join(dir, file)).ok()?) {
        Ok(Json::Obj(map)) => Some(map),
        _ => None,
    }
}
