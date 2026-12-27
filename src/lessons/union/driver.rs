//! Tells Git to merge the graph with our program. `.gitattributes` names the driver for the whole
//! team, but Git never takes a command from a clone, so each clone needs its own setting.
use crate::js::Json;
use crate::js::text::trim;
use crate::lessons::graph::place::Place;
use crate::sys::git::{self, GitResult};
use crate::sys::launcher::{command_launcher_exists, command_program, local_bin_exists, shell_finds};

/// The file that names the driver for the whole team, relative to the project, and its line.
pub const fn attributes(place: Place) -> (&'static str, &'static str) {
    match place {
        Place::Own => (".oncebit/.gitattributes", "lessons.json merge=oncebit"),
        Place::AgentsMesh => (".gitattributes", ".agentsmesh/lessons/lessons.json merge=agentsmesh-lessons"),
    }
}

/// What the attribute calls the driver.
const fn driver(place: Place) -> &'static str {
    match place {
        Place::Own => "oncebit",
        Place::AgentsMesh => "agentsmesh-lessons",
    }
}

const DRIVER_NAME: &str = "oncebit union of both branches";
/// Git gives this to `sh`, on Windows too. A program that is gone would leave our side without any mark of a conflict, and
/// the next `git add` would drop the other branch. So Git merges the lines itself then. All values are names that Git makes.
const COMMAND: &str = "if command -v oncebit >/dev/null 2>&1; then oncebit merge-driver %O %A %B %P; \
    else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi";
/// Ours from before, the older one without the second half.
const OLD_COMMANDS: [&str; 2] = [
    "if command -v oncebit >/dev/null 2>&1; then oncebit lessons merge-driver %O %A %B; \
        else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi",
    "oncebit lessons merge-driver %O %A %B",
];
const PROGRAM: &str = "oncebit";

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
    pub place: Place,
    pub status: DriverStatus,
    /// What Git runs from now on, or would run.
    pub command: String,
}

impl DriverSetup {
    fn new(place: Place, status: DriverStatus) -> Self {
        Self { place, status, command: COMMAND.into() }
    }

    /// One line for people; `None` when there is nothing to tell.
    pub fn line(&self) -> Option<String> {
        let key = key(self.place, "driver");
        let set = format!("git config {key} \"{}\"", self.command);
        match &self.status {
            DriverStatus::Configured => Some(format!("Enabled the lessons.json merge driver for this clone ({set}).")),
            DriverStatus::Updated => Some(format!("Updated the lessons.json merge driver for this clone ({set}).")),
            DriverStatus::Custom { existing, reason } => {
                let next = match reason {
                    None => format!("To use the oncebit one, run: {set}"),
                    Some(reason) => format!("The oncebit one cannot replace it yet: {reason}."),
                };
                Some(format!("Kept your own lessons.json merge driver ({key} = \"{existing}\"). {next}"))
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

/// The setting of Git for a driver.
fn key(place: Place, field: &str) -> String {
    format!("merge.{}.{field}", driver(place))
}

/// Sets the driver of this clone where the attributes ask for one. It never fails, and a driver
/// that somebody else chose stays.
pub fn ensure_merge_driver(root: &str) -> DriverSetup {
    let place = Place::of(root);
    let setup = |status| DriverSetup::new(place, status);
    // Git refuses this outside a work tree.
    let attribute = run(root, &["check-attr", "merge", "--", place.graph()]);
    if !attribute.ok() || !trim(&attribute.stdout).ends_with(&format!(": merge: {}", driver(place))) {
        return setup(DriverStatus::Skipped);
    }
    let [driver_key, name_key] = ["driver", "name"].map(|field| key(place, field));
    let existing = config_value(root, &driver_key);
    let is_old = existing.as_deref().is_some_and(|command| OLD_COMMANDS.contains(&command));
    let status = match existing.as_deref() {
        None => DriverStatus::Configured,
        Some(COMMAND) => DriverStatus::Unchanged,
        Some(_) if is_old => DriverStatus::Updated,
        Some(command) if !AGENTSMESH_COMMANDS.contains(&command) => {
            return setup(DriverStatus::Custom { existing: command.into(), reason: launch_problem() });
        }
        Some(command) if agentsmesh_starts(root, command) => DriverStatus::Unchanged,
        Some(_) => DriverStatus::Updated,
    };
    let kept = existing.filter(|_| status == DriverStatus::Unchanged);
    // Ours merges the lines when the program is gone, so it is always better than an old one.
    if let Some(reason) = launch_problem().filter(|_| kept.is_none() && !is_old) {
        return setup(DriverStatus::Failed { reason });
    }
    let settings = [(&driver_key, COMMAND, kept.is_none()), (&name_key, DRIVER_NAME, config_value(root, &name_key).is_none())];
    for (key, value, _) in settings.into_iter().filter(|(_, _, missing)| *missing) {
        let set = run(root, &["config", "--local", key, value]);
        if !set.ok() {
            let detail = match trim(&set.stderr) {
                "" => format!("exit {}", set.status),
                detail => detail.to_string(),
            };
            let reason = format!("git config failed ({detail}); run: git config {driver_key} \"{COMMAND}\"");
            return setup(DriverStatus::Failed { reason });
        }
    }
    DriverSetup { place, status, command: kept.unwrap_or_else(|| COMMAND.into()) }
}

/// Why Git could not start our driver; `None` when it can.
fn launch_problem() -> Option<String> {
    (!shell_finds(PROGRAM)).then(|| {
        format!(
            "`{PROGRAM}` is not installed on PATH (npx and package-script bin folders do not count), so git could not \
             start the driver; install oncebit on PATH"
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
