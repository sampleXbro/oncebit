//! What describes a command: the parser, the checks and the help all read it.
use crate::host::{ME, command};

/// An option of a command.
pub struct Opt {
    pub long: &'static str,
    pub short: Option<char>,
    /// The name of the value in the help; empty for a switch.
    pub value: &'static str,
    pub many: bool,
    /// Empty for an option that only older command lines use. The help leaves it out.
    pub about: &'static str,
    /// Older names of the same option.
    pub old: &'static [&'static str],
}

pub const fn switch(short: char, long: &'static str, about: &'static str) -> Opt {
    Opt { long, short: Some(short), value: "", many: false, about, old: &[] }
}

pub const fn value(short: char, long: &'static str, value: &'static str, about: &'static str) -> Opt {
    Opt { long, short: Some(short), value, many: false, about, old: &[] }
}

/// An option without a short form.
pub const fn long(long: &'static str, value: &'static str, about: &'static str) -> Opt {
    Opt { long, short: None, value, many: false, about, old: &[] }
}

/// An option without a place in the help.
pub const fn hidden(long: &'static str, value: &'static str) -> Opt {
    self::long(long, value, "")
}

impl Opt {
    pub const fn many(self) -> Self {
        Self { many: true, ..self }
    }

    pub const fn old(self, old: &'static [&'static str]) -> Self {
        Self { old, ..self }
    }

    pub fn takes_value(&self) -> bool {
        !self.value.is_empty()
    }

    pub fn is_shown(&self) -> bool {
        !self.about.is_empty()
    }
}

/// The parts of the overview, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    SetUp,
    Daily,
    Look,
    TidyUp,
    Advanced,
}

impl Group {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::SetUp, "Set up"),
        (Self::Daily, "Every day"),
        (Self::Look, "Look"),
        (Self::TidyUp, "Tidy up"),
        (Self::Advanced, "Advanced"),
    ];
}

pub struct Command {
    /// `index add` for a command of the exact index.
    pub name: &'static str,
    /// Its name behind `oncebit lessons`, when that was another word.
    pub old: &'static str,
    pub group: Group,
    /// The arguments without a flag.
    pub args: &'static [&'static str],
    pub about: &'static str,
    pub options: &'static [Opt],
    pub example: &'static str,
}

/// For every command. Older rules for agents write `--session auto` behind each of them, and only `query` has a use for it.
/// Some write `--verbose` too.
pub const GLOBAL: &[Opt] = &[
    switch('j', "json", "Print the answer as JSON"),
    switch('h', "help", "Print this help"),
    switch('V', "version", "Print the version"),
    long("root", "<path>", "Work in this folder and not in the current one"),
    long("folder", "<path>", "The folder of the rules in the project (default .oncebit), for a host program"),
    long("as", "<command>", "The command that texts show in place of oncebit, for a host program"),
    long("marker", "<file>", "The file that marks a project which has no rules yet, for a host program"),
    hidden("session", "<id>"),
    hidden("verbose", ""),
];

impl Command {
    /// The options of this command and those of every command.
    pub fn all_options(&self) -> impl Iterator<Item = &'static Opt> + use<> {
        let own = self.options;
        own.iter().chain(GLOBAL.iter().filter(move |opt| own.iter().all(|other| other.long != opt.long)))
    }

    /// An option by its name or an older one, without the dashes.
    pub fn option(&self, name: &str) -> Option<&'static Opt> {
        self.all_options().find(|opt| opt.long == name || opt.old.contains(&name))
    }

    pub fn short(&self, letter: char) -> Option<&'static Opt> {
        self.all_options().find(|opt| opt.short == Some(letter))
    }

    fn call(&self) -> String {
        let args: String = self.args.iter().map(|arg| format!(" {arg}")).collect();
        format!("Usage: {ME} {}{args}", self.name)
    }

    /// The example with the command that works here.
    pub fn shown_example(&self) -> String {
        self.example.replacen("oncebit", command(), 1)
    }

    pub fn usage(&self) -> String {
        format!("{} [options]", self.call())
    }

    /// The usage with every option of its own, for errors: an agent can correct its call without another question.
    pub fn signature(&self) -> String {
        let own = self.options.iter().filter(|opt| opt.is_shown()).map(|opt| {
            let value = if opt.takes_value() { format!(" {}", opt.value) } else { String::new() };
            let dots = if opt.many { "..." } else { "" };
            if opt.about.ends_with("(required)") { format!(" --{}{value}", opt.long) } else { format!(" [--{}{value}]{dots}", opt.long) }
        });
        format!("{}{}", self.call(), own.collect::<String>())
    }
}
