//! Tells Git to merge the graph with our program. `.gitattributes` names the driver for the whole
//! team, but Git never takes a command from a clone, so each clone needs its own setting.
use crate::host::{ME, command};
use crate::js::Json;
use crate::js::text::trim;
use crate::lessons::graph::place;
use crate::sys::git::{self, GitResult};
use crate::sys::launcher::shell_finds;

/// The line that names the driver for the whole team.
pub const ATTRIBUTE: &str = "lessons.json merge=oncebit";

/// The settings of Git for the driver.
const DRIVER_KEY: &str = "merge.oncebit.driver";
const NAME_KEY: &str = "merge.oncebit.name";
const DRIVER_NAME: &str = "oncebit union of both branches";
/// Git gives this to `sh`, on Windows too. A program that is gone would leave our side without any mark of a conflict, and
/// the next `git add` would drop the other branch. So Git merges the lines itself then. All values are names that Git makes.
fn wanted() -> String {
    format!(
        "if command -v {} >/dev/null 2>&1; then {ME} merge-driver %O %A %B %P; \
         else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi",
        program()
    )
}
/// Ours from before, the older one without the second half.
const OLD_COMMANDS: [&str; 2] = [
    "if command -v oncebit >/dev/null 2>&1; then oncebit lessons merge-driver %O %A %B; \
        else git merge-file -L ours -L base -L theirs --marker-size=%L %A %O %B; fi",
    "oncebit lessons merge-driver %O %A %B",
];

/// The first word of the command that starts Oncebit.
pub fn program() -> &'static str {
    command().split(' ').next().unwrap_or_default()
}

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
        Self { status, command: wanted() }
    }

    /// One line for people; `None` when there is nothing to tell.
    pub fn line(&self) -> Option<String> {
        let set = format!("git config {DRIVER_KEY} \"{}\"", self.command);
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
    let attribute = run(root, &["check-attr", "merge", "--", place::graph()]);
    if !attribute.ok() || !trim(&attribute.stdout).ends_with(": merge: oncebit") {
        return DriverSetup::new(DriverStatus::Skipped);
    }
    let (existing, wanted) = (config_value(root, DRIVER_KEY), wanted());
    let is_old = existing.as_deref().is_some_and(|command| OLD_COMMANDS.contains(&command));
    let status = match existing.as_deref() {
        None => DriverStatus::Configured,
        Some(command) if command == wanted => DriverStatus::Unchanged,
        Some(_) if is_old => DriverStatus::Updated,
        Some(command) => return DriverSetup::new(DriverStatus::Custom { existing: command.into(), reason: launch_problem() }),
    };
    let is_missing = status != DriverStatus::Unchanged;
    // Ours merges the lines when the program is gone, so it is always better than an old one.
    if let Some(reason) = launch_problem().filter(|_| is_missing && !is_old) {
        return DriverSetup::new(DriverStatus::Failed { reason });
    }
    let settings = [(DRIVER_KEY, wanted.as_str(), is_missing), (NAME_KEY, DRIVER_NAME, config_value(root, NAME_KEY).is_none())];
    for (key, value, _) in settings.into_iter().filter(|(_, _, missing)| *missing) {
        let set = run(root, &["config", "--local", key, value]);
        if !set.ok() {
            let detail = match trim(&set.stderr) {
                "" => format!("exit {}", set.status),
                detail => detail.to_string(),
            };
            let reason = format!("git config failed ({detail}); run: git config {DRIVER_KEY} \"{wanted}\"");
            return DriverSetup::new(DriverStatus::Failed { reason });
        }
    }
    DriverSetup::new(status)
}

/// Why Git could not start our driver; `None` when it can.
fn launch_problem() -> Option<String> {
    let program = program();
    (!shell_finds(program)).then(|| {
        format!(
            "`{program}` is not installed on PATH (npx and package-script bin folders do not count), so git could not \
             start the driver; install {program} on PATH"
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
