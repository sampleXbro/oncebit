//! Tells Git to merge the graph with our program. `.gitattributes` names the driver for the whole
//! team, but Git never takes a command from a clone, so each clone needs its own setting.
use crate::js::Json;
use crate::js::text::trim;
use crate::lessons::graph::paths::LESSONS_GRAPH_PATH;
use crate::sys::git::{self, GitResult};
use crate::sys::launcher::{command_launcher_exists, command_program, local_bin_exists};

/// The line for `.gitattributes`.
pub const GITATTRIBUTES_ENTRY: &str = ".agentsmesh/lessons/lessons.json merge=agentsmesh-lessons";

const DRIVER_KEY: &str = "merge.agentsmesh-lessons.driver";
const NAME_KEY: &str = "merge.agentsmesh-lessons.name";
const DRIVER_NAME: &str = "oncebit lessons union";
const COMMAND: &str = "oncebit lessons merge-driver %O %A %B";

/// AgentsMesh sets one of these. It merges in the same way, so its driver may stay.
const AGENTSMESH_COMMANDS: [&str; 2] = [
    "agentsmesh lessons merge-driver %O %A %B",
    "npx --no --offline agentsmesh lessons merge-driver %O %A %B",
];

#[derive(Clone, Debug, PartialEq)]
pub enum DriverStatus {
    Configured,
    Updated,
    Unchanged,
    /// Not a Git work tree, or the attributes do not name the driver.
    Skipped,
    /// The user has another command, which stays. The reason says why ours could not start.
    Custom { existing: String, reason: Option<String> },
    Failed { reason: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct DriverSetup {
    pub status: DriverStatus,
    /// What Git runs from now on, or would run.
    pub command: String,
}

impl DriverSetup {
    fn new(status: DriverStatus) -> Self {
        Self { status, command: COMMAND.into() }
    }

    fn failed(reason: String) -> Self {
        Self::new(DriverStatus::Failed { reason })
    }

    /// One line for people; `None` when there is nothing to tell.
    pub fn line(&self) -> Option<String> {
        let command = &self.command;
        let set = format!("git config {DRIVER_KEY} \"{command}\"");
        match &self.status {
            DriverStatus::Configured => Some(format!("Enabled the lessons.json merge driver for this clone ({set}).")),
            DriverStatus::Updated => Some(format!("Updated the lessons.json merge driver for this clone ({set}).")),
            DriverStatus::Custom { existing, reason } => {
                let next = match reason {
                    None => format!("To use the oncebit one, run: {set}"),
                    Some(reason) => format!("The oncebit one cannot replace it yet: {reason}."),
                };
                Some(format!("Kept your own lessons.json merge driver ({DRIVER_KEY} = \"{existing}\"). {next}"))
            }
            DriverStatus::Failed { reason } => Some(format!("Could not enable the lessons.json merge driver: {reason}.")),
            DriverStatus::Unchanged | DriverStatus::Skipped => None,
        }
    }

    pub fn to_json(&self) -> Json {
        let (status, existing, reason) = match &self.status {
            DriverStatus::Configured => ("configured", None, None),
            DriverStatus::Updated => ("updated", None, None),
            DriverStatus::Unchanged => ("unchanged", None, None),
            DriverStatus::Skipped => ("skipped", None, None),
            DriverStatus::Custom { existing, reason } => ("custom", Some(existing), reason.as_ref()),
            DriverStatus::Failed { reason } => ("failed", None, Some(reason)),
        };
        let text = |value: &String| Json::from(value.as_str());
        Json::object([
            ("status", Some(Json::from(status))),
            ("command", Some(text(&self.command))),
            ("existing", existing.map(text)),
            ("reason", reason.map(text)),
        ])
    }
}

/// Sets the driver of this clone where the attributes ask for one. It never fails, and a driver
/// that somebody else chose stays.
pub fn ensure_merge_driver(root: &str) -> DriverSetup {
    // Git refuses this outside a work tree.
    let attribute = run(root, &["check-attr", "merge", "--", LESSONS_GRAPH_PATH]);
    if !attribute.ok() || !trim(&attribute.stdout).ends_with(": merge: agentsmesh-lessons") {
        return DriverSetup::new(DriverStatus::Skipped);
    }
    let existing = config_value(root, DRIVER_KEY);
    let status = match existing.as_deref() {
        None => DriverStatus::Configured,
        Some(COMMAND) => DriverStatus::Unchanged,
        Some(command) if !AGENTSMESH_COMMANDS.contains(&command) => {
            return DriverSetup::new(DriverStatus::Custom { existing: command.into(), reason: launch_problem() });
        }
        Some(command) if agentsmesh_starts(root, command) => DriverStatus::Unchanged,
        Some(_) => DriverStatus::Updated,
    };
    let kept = existing.filter(|_| status == DriverStatus::Unchanged);
    // A driver that does not start leaves our side without markers: worse than no driver.
    if let Some(reason) = launch_problem().filter(|_| kept.is_none()) {
        return DriverSetup::failed(reason);
    }
    let settings = [(DRIVER_KEY, COMMAND, kept.is_none()), (NAME_KEY, DRIVER_NAME, config_value(root, NAME_KEY).is_none())];
    for (key, value, _) in settings.into_iter().filter(|(_, _, missing)| *missing) {
        let set = run(root, &["config", "--local", key, value]);
        if !set.ok() {
            let detail = match trim(&set.stderr) {
                "" => format!("exit {}", set.status),
                detail => detail.to_string(),
            };
            return DriverSetup::failed(format!("git config failed ({detail}); run: git config {DRIVER_KEY} \"{COMMAND}\""));
        }
    }
    DriverSetup { status, command: kept.unwrap_or_else(|| COMMAND.into()) }
}

/// Why Git could not start our driver; `None` when it can.
fn launch_problem() -> Option<String> {
    (!command_launcher_exists(COMMAND)).then(|| {
        format!(
            "`{}` is not installed on PATH (npx and package-script bin folders do not count), so git could not \
             start the driver; install oncebit on PATH",
            command_program(COMMAND)
        )
    })
}

fn run(root: &str, args: &[&str]) -> GitResult {
    git::run(root, args, None)
}

fn config_value(root: &str, key: &str) -> Option<String> {
    let found = run(root, &["config", "--get", key]);
    found.ok().then(|| trim(&found.stdout).to_string())
}

/// Git starts the driver in the top folder of the repository, so npx has to find AgentsMesh there.
fn agentsmesh_starts(root: &str, command: &str) -> bool {
    let program = command_program(command);
    command_launcher_exists(program)
        && (program == "agentsmesh" || command_launcher_exists("agentsmesh") || local_bin_exists(&top_folder(root), "agentsmesh"))
}

fn top_folder(root: &str) -> String {
    let top = run(root, &["rev-parse", "--show-toplevel"]);
    if top.ok() { trim(&top.stdout).to_string() } else { root.to_string() }
}
