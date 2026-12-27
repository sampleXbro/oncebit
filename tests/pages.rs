//! Each command in the documents and on the website works, and is written in the form of today.
use oncebit::cli::check::problem;
use oncebit::cli::parse::{Target, parse};
use std::path::{Path, PathBuf};

const DOCUMENTS: &[&str] = &["README.md", "docs/lessons.md", "docs/commands.md", "docs/exact-index.md", "packaging/npm/README.md", "src/lessons/init/SKILL.md"];

fn below(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { below(&path, found) } else { found.push(path) }
    }
}

/// The words of a command line in a Unix shell, up to a comment or the next command.
fn words(line: &str) -> Vec<String> {
    let (mut words, mut word, mut quote) = (Vec::new(), None::<String>, None);
    let mut letters = line.chars().peekable();
    while let Some(letter) = letters.next() {
        match (quote, letter) {
            (Some(open), _) if open == letter => quote = None,
            (None, '"' | '\'') => (quote, word) = (Some(letter), Some(word.unwrap_or_default())),
            (None, '#') if word.is_none() => break,
            (None, '&' | '|' | ';' | ')') => break,
            (None, _) if letter.is_whitespace() => words.extend(word.take()),
            (Some('"') | None, '\\') if letters.peek().is_some_and(|next| "\"\\$`".contains(*next)) => word.get_or_insert_default().extend(letters.next()),
            _ => word.get_or_insert_default().push(letter),
        }
    }
    words.extend(word);
    words
}

/// The command lines of a page: in blocks of code, and between the signs for code in a text.
fn commands(page: &str) -> Vec<String> {
    let page = page.split("\n## Older forms\n").next().unwrap().replace("\\\n", " ");
    let mut found = Vec::new();
    let mut in_code = false;
    for line in page.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        } else if in_code {
            let line = line.trim().trim_start_matches("$ ");
            found.extend(line.rsplit("| ").next().unwrap_or(line).strip_prefix("oncebit ").map(str::to_string));
        } else {
            found.extend(line.split('`').skip(1).step_by(2).filter_map(|code| code.strip_prefix("oncebit ")).map(str::to_string));
        }
    }
    found
}

/// The pages in JavaScript hold them in strings and in `<code>`.
fn scripted(page: &str) -> Vec<String> {
    let page = page.replace("\\\\", "\\").replace("\\\n", " ");
    let after = |mark: &'static str, end: char| page.split(mark).skip(1).map(move |rest| rest.split(['\n', end]).next().unwrap().to_string()).collect::<Vec<_>>();
    [after("$ oncebit ", '`'), after("'oncebit ", '\''), after("<code>oncebit ", '<')].concat()
}

/// Why this line should not stand on a page.
fn fault(line: &str) -> Option<String> {
    let mut words = words(line);
    // These stand for other words.
    words.retain(|word| word != "[options]" && word != "${flag}");
    // A dependency of Cargo, or the usage of `index`.
    if words.first().is_some_and(|word| word == "=") || words == ["index", "<command>"] {
        return None;
    }
    let Target::Command(command) = parse(&words).target else {
        return (!words.iter().all(|word| word.starts_with('-'))).then(|| "no such command".to_string());
    };
    let parsed = parse(&words);
    // AgentsMesh finds its hook by these words.
    if parsed.is_old && words != ["agentsmesh", "lessons", "hook"] {
        return Some("the word `lessons` is not needed".to_string());
    }
    let is_shown = |name: &str| command.option(name).is_some_and(|opt| opt.is_shown() && opt.long == name);
    let old = words.iter().filter_map(|word| word.strip_prefix("--")).map(|name| name.split('=').next().unwrap());
    let old = old.filter(|name| !name.is_empty() && !name.contains(' ') && !is_shown(name)).map(|name| format!("--{name} is an older form or unknown")).next();
    old.or_else(|| problem(&parsed, command, false))
}

#[test]
fn every_command_on_a_page_works_in_the_form_of_today() {
    let mut pages: Vec<PathBuf> = DOCUMENTS.iter().map(PathBuf::from).collect();
    below(Path::new("website/content"), &mut pages);
    below(Path::new("website/pages"), &mut pages);
    let mut faults = Vec::new();
    let mut count = 0;
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let lines = if path.extension().is_some_and(|end| end == "mjs") { scripted(&page) } else { commands(&page) };
        count += lines.len();
        faults.extend(lines.iter().filter_map(|line| fault(line).map(|why| format!("{}: oncebit {line}\n    {}", path.display(), why.lines().next().unwrap()))));
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert!(count > 150, "only {count} commands were found, so the search is broken");
}

#[test]
fn the_check_finds_what_it_should() {
    for wrong in ["lessons query --file a", "add \"x\" --topic t --trigger-file a", "init --lessons", "query --top 5", "quer", "list everything", "query --file"] {
        assert!(fault(wrong).is_some(), "{wrong}");
    }
    for right in ["query --cmd \"git commit -m wip\" # a note", "add \"--force is wrong\" -t cli -f src/a.ts", "--help", "mcp && echo", "agentsmesh lessons hook"] {
        assert_eq!(fault(right), None, "{right}");
    }
}
