//! The coding agents that a setup connects: where each one looks, and when its hooks can show a rule.
use crate::js::Json;
use crate::sys::{fs, path::join};

#[derive(Debug, PartialEq)]
pub struct Agent {
    /// For `--agent`.
    pub name: &'static str,
    pub title: &'static str,
    /// The name in AgentsMesh, when that is another one.
    alias: &'static str,
    /// A project with one of these uses the agent.
    signs: &'static [&'static str],
    pub skills: &'static str,
    pub hooks_file: &'static str,
    pub(super) form: Form,
    pub(super) events: &'static [Event],
    /// What only the user can do.
    pub next: Option<&'static str>,
}

/// How an agent writes the entry of a hook.
#[derive(Debug, PartialEq)]
pub(super) enum Form {
    /// Below a group, which may have a matcher.
    Grouped,
    Bare,
    /// One command for each kind of shell.
    TwoShells,
}

#[derive(Debug, PartialEq)]
pub(super) struct Event {
    pub name: &'static str,
    matcher: Option<&'static str>,
    /// Gemini CLI shows it in its list of hooks.
    title: Option<&'static str>,
}

const fn event(name: &'static str) -> Event {
    Event { name, matcher: None, title: None }
}

const fn tools(matcher: &'static str) -> Event {
    Event { name: "PreToolUse", matcher: Some(matcher), title: None }
}

const fn titled(name: &'static str, title: &'static str) -> Event {
    Event { name, matcher: None, title: Some(title) }
}

const START_AND_FAILURE: &[Event] = &[event("sessionStart"), event("postToolUseFailure")];

pub static AGENTS: [&Agent; 5] = [
    &Agent {
        name: "claude",
        title: "Claude Code",
        alias: "claude-code",
        signs: &["CLAUDE.md", ".claude"],
        skills: ".claude/skills",
        hooks_file: ".claude/settings.json",
        form: Form::Grouped,
        events: &[tools("Edit|Write|NotebookEdit|Bash|PowerShell"), event("UserPromptSubmit"), event("PostToolUseFailure"), event("SessionStart")],
        next: None,
    },
    &Agent {
        name: "codex",
        title: "Codex",
        alias: "codex-cli",
        signs: &[".codex"],
        skills: ".agents/skills",
        hooks_file: ".codex/hooks.json",
        form: Form::Grouped,
        events: &[tools("Bash|apply_patch"), event("UserPromptSubmit"), event("SessionStart")],
        next: Some("Codex runs a new hook only after you accept it: open /hooks there."),
    },
    &Agent {
        name: "cursor",
        title: "Cursor",
        alias: "cursor",
        signs: &[".cursor", ".cursorrules"],
        skills: ".cursor/skills",
        hooks_file: ".cursor/hooks.json",
        form: Form::Bare,
        events: START_AND_FAILURE,
        next: None,
    },
    &Agent {
        name: "gemini",
        title: "Gemini CLI",
        alias: "gemini-cli",
        signs: &["GEMINI.md", ".gemini"],
        skills: ".gemini/skills",
        hooks_file: ".gemini/settings.json",
        form: Form::Grouped,
        events: &[titled("BeforeAgent", "oncebit"), titled("SessionStart", "oncebit-start")],
        next: None,
    },
    &Agent {
        name: "copilot",
        title: "GitHub Copilot",
        alias: "github-copilot",
        signs: &[".github/copilot-instructions.md", ".github/instructions", ".github/prompts", ".github/hooks", ".github/skills"],
        skills: ".github/skills",
        hooks_file: ".github/hooks/oncebit.json",
        form: Form::TwoShells,
        events: START_AND_FAILURE,
        next: None,
    },
];

pub fn agent(name: &str) -> Option<&'static Agent> {
    AGENTS.into_iter().find(|agent| agent.name == name || agent.alias == name)
}

/// The agents that left files in a project.
pub fn agents_of(root: &str) -> Vec<&'static Agent> {
    AGENTS.into_iter().filter(|agent| agent.signs.iter().any(|sign| fs::exists(&join(root, sign)))).collect()
}

impl Agent {
    /// Cursor and Copilot read no file without a version.
    pub(super) fn wants_version(&self) -> bool {
        self.form != Form::Grouped
    }

    /// The fields that start the program. `apart` is for Windows: with `args` Claude Code needs no shell. That shell may be
    /// PowerShell, where a hook that fails can block an edit.
    pub(super) fn command(&self, apart: bool) -> Vec<(&'static str, Json)> {
        let text = |field, text: &str| (field, Json::from(text));
        match self.form {
            // Copilot reads the answer to a failure only with exit code 2, and PowerShell passes it on only with `exit`.
            Form::TwoShells => vec![text("bash", "oncebit hook"), text("powershell", "oncebit hook; exit $LASTEXITCODE")],
            _ if apart && self.name == "claude" => vec![text("command", "oncebit"), ("args", Json::strings(["hook"]))],
            _ => vec![text("command", "oncebit hook")],
        }
    }

    /// A new item for the list of an event.
    pub(super) fn item(&self, event: &Event, apart: bool) -> Json {
        let field = |name: &'static str, value: Option<&str>| (name, value.map(Json::from));
        let of_type = field("type", (self.form != Form::Bare).then_some("command"));
        let command = self.command(apart).into_iter().map(|(name, value)| (name, Some(value)));
        let entry = Json::object([field("name", event.title), of_type].into_iter().chain(command));
        match self.form {
            Form::Grouped => Json::object([field("matcher", event.matcher), ("hooks", Some(Json::Arr(vec![entry])))]),
            _ => entry,
        }
    }
}
