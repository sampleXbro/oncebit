//! Whether a shell command may stage or commit the graph file. The recall hook asks this first,
//! so only such commands ever pay for a call of git.
use super::pathspec::may_reach_graph;
use super::shell_words::simple_commands;
use super::wrappers::is_assignment;
use super::{GIT_VALUE_FLAGS, SHELL_PREFIX, program_name};

const SHELLS: [&str; 5] = ["sh", "bash", "zsh", "dash", "ksh"];
/// Words in front of a command, besides `SHELL_PREFIX`. `sudo` and `env` are not followed.
const WRAPPERS: [&str; 7] = ["{", "}", "time", "exec", "command", "builtin", "nohup"];
const CONTINUABLE: [&str; 4] = ["merge", "rebase", "cherry-pick", "revert"];
/// Flags of `git add` that stage more than the named paths.
const STAGE_ALL_FLAGS: [&str; 5] = ["--all", "--update", "--patch", "--interactive", "--pathspec-from-file"];
const MAX_SHELL_DEPTH: usize = 2;

/// Whether a path argument reaches the graph.
type Reaches<'a> = &'a dyn Fn(&str) -> bool;

/// True for a `git add` that can reach the graph file, any `git commit`, and
/// `git merge|rebase|cherry-pick|revert --continue`. `start` is the folder the command runs from.
pub fn may_stage_graph(command: &str, start: &str, graph_file: &str) -> bool {
    script_may_stage(command, 0, &|pathspec| may_reach_graph(pathspec, start, graph_file))
}

fn script_may_stage(script: &str, depth: usize, reaches: Reaches) -> bool {
    simple_commands(script).iter().any(|words| command_may_stage(words, depth, reaches))
}

fn command_may_stage(words: &[String], depth: usize, reaches: Reaches) -> bool {
    let mut words = words.iter().map(String::as_str).skip_while(|word| is_prefix(word));
    let Some(program) = words.next() else { return false };
    match without_exe(program_name(program)) {
        "git" => git_may_stage(words, reaches),
        shell if SHELLS.contains(&shell) && depth < MAX_SHELL_DEPTH => {
            let script = words.skip_while(|word| !takes_script(word)).nth(1);
            script.is_some_and(|script| script_may_stage(script, depth + 1, reaches))
        }
        _ => false,
    }
}

fn is_prefix(word: &str) -> bool {
    is_assignment(word) || SHELL_PREFIX.contains(&word) || WRAPPERS.contains(&word)
}

fn without_exe(name: &str) -> &str {
    let split = name.len().checked_sub(4).and_then(|at| name.split_at_checked(at));
    split.filter(|(_, end)| end.eq_ignore_ascii_case(".exe")).map_or(name, |(stem, _)| stem)
}

/// `-c`, also inside a bundle such as `-lc`.
fn takes_script(flag: &str) -> bool {
    let is_bundle = |letters: &str| letters.bytes().all(|letter| letter.is_ascii_lowercase());
    flag.strip_prefix('-').is_some_and(|letters| letters.contains('c') && is_bundle(letters))
}

fn git_may_stage<'w>(mut words: impl Iterator<Item = &'w str>, reaches: Reaches) -> bool {
    match git_subcommand(&mut words) {
        Some("commit") => true,
        Some("add" | "stage") => add_may_stage(words, reaches),
        Some(name) => CONTINUABLE.contains(&name) && words.any(|word| word == "--continue"),
        None => false,
    }
}

/// The first word behind the global options.
fn git_subcommand<'w>(words: &mut impl Iterator<Item = &'w str>) -> Option<&'w str> {
    loop {
        let word = words.next()?;
        if !word.starts_with('-') {
            return Some(word);
        }
        if GIT_VALUE_FLAGS.contains(&word) {
            words.next();
        }
    }
}

fn add_may_stage<'w>(mut args: impl Iterator<Item = &'w str>, reaches: Reaches) -> bool {
    let mut only_paths = false;
    args.any(|arg| {
        if only_paths || arg == "-" || !arg.starts_with('-') {
            return reaches(arg);
        }
        only_paths = arg == "--";
        if arg.starts_with("--") {
            return STAGE_ALL_FLAGS.contains(&arg.split_once('=').map_or(arg, |(name, _)| name));
        }
        // The short forms of these flags, also in a bundle such as `-nA`.
        arg.contains(['A', 'u', 'p', 'i'])
    })
}
