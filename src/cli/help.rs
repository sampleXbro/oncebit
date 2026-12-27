//! Help texts, made from the table of commands.
use crate::host::{ME, program, title_or};
use super::commands::{COMMANDS, INDEX};
use super::spec::{Command, GLOBAL, Group, Opt};

fn rows<A: std::fmt::Display>(rows: &[(String, A)]) -> String {
    let width = rows.iter().map(|(name, _)| name.chars().count()).max().unwrap_or(0) + 3;
    rows.iter().map(|(name, about)| format!("  {name:width$}{about}\n")).collect()
}

fn about(command: &Command) -> String {
    command.about.replace("Oncebit", title_or(program()))
}

fn command_row(command: &Command) -> (String, String) {
    let args = if command.name.starts_with("merge") || command.name == "untrigger" { &[] } else { command.args };
    (args.iter().fold(command.name.to_string(), |line, arg| format!("{line} {arg}")), about(command))
}

fn options<'o>(options: impl Iterator<Item = &'o Opt>) -> String {
    let row = |opt: &'o Opt| {
        let short = opt.short.map_or_else(|| "    ".into(), |letter| format!("-{letter}, "));
        let value = if opt.takes_value() { format!(" {}", opt.value) } else { String::new() };
        (format!("{short}--{}{value}", opt.long), opt.about)
    };
    rows(&options.filter(|opt| opt.is_shown()).map(row).collect::<Vec<_>>())
}

/// All commands in groups.
pub fn overview() -> String {
    let all: Vec<_> = COMMANDS.iter().map(command_row).collect();
    let table = rows(&all);
    let lines: Vec<&str> = table.lines().collect();
    let group = |(group, title): (Group, &str)| {
        let own = COMMANDS.iter().zip(&lines).filter(|(command, _)| command.group == group).map(|(_, line)| format!("{line}\n"));
        format!("{title}\n{}\n", own.collect::<String>())
    };
    format!(
        "oncebit {} — rules for coding agents, saved once and shown when they fit\n\nUsage: {ME} <command> [options]\n\n{}\
         Options for every command\n{}\nRun `{ME} <command> --help` for the options and an example.",
        env!("CARGO_PKG_VERSION"),
        Group::ALL.map(group).concat(),
        options(GLOBAL.iter())
    )
}

/// The commands of the exact index.
pub fn index_overview() -> String {
    format!(
        "Exact links from files, functions and failed checks to rules, for programs that know these names\n\n\
         Usage: {ME} index <command> [options]\n\nCommands\n{}\n\
         A --symbol belongs to the --file before it. A check is an id and never a command that runs.\n\
         Run `{ME} index <command> --help` for the options and an example.",
        rows(&INDEX.iter().map(|command| (command.name.replacen("index ", "", 1), command.about)).collect::<Vec<_>>())
    )
}

pub fn command_help(command: &Command) -> String {
    let own = if command.options.is_empty() { String::new() } else { format!("Options\n{}\n", options(command.options.iter())) };
    let example = if command.example.is_empty() { String::new() } else { format!("\nExample\n  {}\n", command.shown_example()) };
    format!("{}\n\n{}\n\n{own}Options for every command\n{}{example}", about(command), command.usage(), options(GLOBAL.iter())).trim_end().to_string()
}
