//! Whether Git can start a program later, when this process and its environment are gone.
use super::env::var;
use super::fs::exists;
use super::path::{dirname, join};
use crate::js::text::{is_space, trim_start};

/// The first word of a shell command, without the quotes around it.
pub fn command_program(command: &str) -> &str {
    let command = trim_start(command);
    let quoted = |quote: char| command.strip_prefix(quote)?.split_once(quote).map(|(word, _)| word);
    quoted('"').or_else(|| quoted('\'')).unwrap_or_else(|| command.split(is_space).next().unwrap_or(""))
}

/// A folder that is on PATH only while npx (its `_npx` cache) or a package script runs.
fn is_transient_bin_dir(dir: &str) -> bool {
    let parts: Vec<&str> = dir.split(['/', '\\']).filter(|part| !part.is_empty()).collect();
    parts.contains(&"_npx") || parts.ends_with(&["node_modules", ".bin"])
}

/// Whether the program a command starts with is an existing path or a name on PATH. Transient
/// folders do not count.
pub fn command_launcher_exists(command: &str) -> bool {
    let program = command_program(command);
    if program.contains(['/', '\\']) {
        return exists(program);
    }
    let (separator, endings) = if cfg!(windows) {
        (';', format!(";{}", var("PATHEXT").unwrap_or_else(|| ".EXE;.CMD;.BAT;.COM".into())))
    } else {
        (':', String::new())
    };
    let path = var("PATH").unwrap_or_default();
    let mut folders = path.split(separator).filter(|dir| !dir.is_empty() && !is_transient_bin_dir(dir));
    !program.is_empty() && folders.any(|dir| endings.split(';').any(|ending| exists(&join(dir, &format!("{program}{ending}")))))
}

/// Whether `node_modules/.bin` of `from` or of a folder above it has the program.
pub fn local_bin_exists(from: &str, name: &str) -> bool {
    let above = |dir: &String| Some(dirname(dir)).filter(|parent| parent != dir);
    std::iter::successors(Some(from.to_string()), above).any(|dir| {
        let bin = join(&dir, "node_modules/.bin");
        exists(&join(&bin, name)) || exists(&join(&bin, &format!("{name}.cmd")))
    })
}
