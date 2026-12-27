//! `docs/commands.md` lists every command with every option, in the words of the help.
use oncebit::cli::commands::{COMMANDS, INDEX};
use oncebit::cli::spec::{Command, GLOBAL, Opt};

/// A bar would end the cell of the table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

fn row(option: &Opt) -> String {
    let short = option.short.map_or(String::new(), |letter| format!("-{letter}, "));
    let value = if option.takes_value() { format!(" {}", option.value) } else { String::new() };
    format!("| `{short}--{}{}` | {}. |\n", option.long, cell(&value), cell(option.about))
}

fn table(options: &[Opt]) -> String {
    let rows: String = options.iter().filter(|option| option.is_shown()).map(row).collect();
    if rows.is_empty() { rows } else { format!("\n| Option | Meaning |\n| --- | --- |\n{rows}") }
}

fn section(command: &Command) -> String {
    let example = if command.example.is_empty() { String::new() } else { format!("{}\n", command.example) };
    let call = command.usage().replace("Usage: ", "").replace(" [options]", if command.options.is_empty() { "" } else { " [options]" });
    format!("### {}\n\n{}.\n\n```text\n{call}\n```\n{}{}", command.name, command.about, if example.is_empty() { example } else { format!("\n```sh\n{example}```\n") }, table(command.options))
}

#[test]
fn every_command_and_option_is_in_the_reference() {
    let page = std::fs::read_to_string("docs/commands.md").unwrap();
    let sections = COMMANDS.iter().chain(INDEX).map(section);
    let missing: Vec<String> = sections.chain([table(GLOBAL)]).filter(|part| !page.contains(part.as_str())).collect();
    assert!(missing.is_empty(), "docs/commands.md needs:\n\n{}", missing.join("\n"));
    let headings = page.lines().filter(|line| line.starts_with("### ")).count();
    assert_eq!(headings, COMMANDS.len() + INDEX.len(), "a heading of a command that is gone");
}
