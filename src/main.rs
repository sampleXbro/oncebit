//! Command parsing and dispatch. The binary consumes the same library as embedders.
#![forbid(unsafe_code)]

mod agentsmesh;
mod output;
mod projection;
mod storage;

use oncebit::sys::console::{output_lost, write_err, write_out};
use oncebit::{Lesson, Query};
use std::env;
use std::path::PathBuf;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "
Lessons, shared with AgentsMesh (.agentsmesh/lessons/lessons.json):
  oncebit init --lessons        set the feature up in this project
  oncebit lessons <command>     recall, capture and curate; oncebit lessons --help lists the commands
  oncebit mcp                   serve the lessons tools over MCP

Exact index of files, symbols and failed checks (lessons.oncebit):
  oncebit teach --id ID --rule TEXT --evidence REF [--file PATH [--symbol NAME]] [--check ID]
  oncebit recall [--file PATH [--symbol NAME]]... [--check ID]... [--limit N]
  oncebit candidates --agentsmesh [--file PATH [--symbol NAME]]... [--check ID]...
  oncebit validate
  Storage: --db FILE.oncebit (default: lessons.oncebit of this checkout) or --agentsmesh (read only).
  Symbol names qualify the preceding file. Checks are identifiers, never commands.";

#[derive(Default)]
struct Args {
    db: Option<String>,
    agentsmesh: bool,
    files: Vec<(String, Option<String>)>,
    checks: Vec<String>,
    limit: Option<usize>,
    id: Option<String>,
    rule: Option<String>,
    evidence: Option<String>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args> {
    let mut a = Args::default();
    while let Some(flag) = args.next() {
        if flag == "--agentsmesh" && !a.agentsmesh {
            a.agentsmesh = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--db" if a.db.is_none() => a.db = Some(value),
            "--id" if a.id.is_none() => a.id = Some(value),
            "--rule" if a.rule.is_none() => a.rule = Some(value),
            "--evidence" if a.evidence.is_none() => a.evidence = Some(value),
            "--file" => a.files.push((value, None)),
            "--symbol" => {
                let (_, symbol) = a.files.last_mut().ok_or("--symbol needs --file")?;
                if symbol.replace(value).is_some() { return Err("repeat --file for each symbol".into()); }
            }
            "--check" => a.checks.push(value),
            "--limit" if a.limit.is_none() => {
                let n = value.parse()?;
                if !(1..=100).contains(&n) { return Err("--limit must be 1..100".into()); }
                a.limit = Some(n);
            }
            _ => return Err(format!("unknown or duplicate option {flag}").into()),
        }
    }
    if a.agentsmesh && a.db.is_some() { return Err("choose --db or --agentsmesh".into()); }
    Ok(a)
}

fn run(words: Vec<String>) -> Result<()> {
    let mut args = words.into_iter();
    let command = args.next().unwrap_or_else(|| "--help".into());
    match command.as_str() {
        "--help" | "-h" => {
            write_out(&format!("oncebit {}\n{HELP}\n", env!("CARGO_PKG_VERSION")));
            return Ok(());
        }
        "--version" => { write_out(concat!(env!("CARGO_PKG_VERSION"), "\n")); return Ok(()); }
        "teach" | "validate" | "recall" | "candidates" => {}
        _ => return Err("expected lessons, init, mcp, teach, recall, candidates or validate".into()),
    }
    let a = parse(args)?;
    let path = match a.db.as_deref() {
        Some(db) => PathBuf::from(db),
        None => storage::default_store(&env::current_dir()?),
    };
    let targets = !a.files.is_empty() || !a.checks.is_empty();
    if command == "teach" {
        if a.agentsmesh || a.limit.is_some() { return Err("teach only accepts standalone storage and lesson fields".into()); }
        let mut item = Lesson::new(&a.id.ok_or("--id required")?, &a.rule.ok_or("--rule required")?)?
            .with_evidence(&a.evidence.ok_or("--evidence required")?)?;
        for (file, sym) in a.files {
            item = match sym { Some(name) => item.symbol(&file, &name)?, None => item.file(&file)? };
        }
        for id in a.checks { item = item.check(&id)?; }
        return storage::teach(&path, item);
    }
    if a.id.is_some() || a.rule.is_some() || a.evidence.is_some() {
        return Err("lesson fields are for teach only".into());
    }
    if command == "candidates" && (!a.agentsmesh || a.limit.is_some()) {
        return Err("candidates requires --agentsmesh and takes no display limit".into());
    }
    let index = match (a.agentsmesh, command.as_str()) {
        (true, "validate") => agentsmesh::validate()?,
        (true, _) => agentsmesh::load()?,
        (false, _) => storage::load(&path)?,
    };
    if command == "validate" {
        if targets || a.limit.is_some() { return Err("validate accepts only storage options".into()); }
        write_out(&format!("{{\"lessons\":{}}}\n", index.len()));
        return Ok(());
    }
    if !targets { return Err(format!("{command} needs a file or failed check").into()); }
    let mut query = Query::default();
    for (file, sym) in a.files {
        query = match sym { Some(name) => query.symbol(&file, &name)?, None => query.file(&file)? };
    }
    for id in a.checks { query = query.failed_check(&id)?; }
    if command == "candidates" {
        // IDs alone are smaller than their records in the size-bounded snapshot.
        // The host knows which IDs remain eligible and applies the final cap.
        let hits = index.linked_candidates(&query);
        output::candidates(&hits);
        return Ok(());
    }
    let hits = index.recall(&query, a.limit.unwrap_or(3));
    output::recall(&hits);
    Ok(())
}

fn main() {
    let words: Vec<String> = env::args_os().skip(1).map(|word| word.to_string_lossy().into_owned()).collect();
    if let Some(code) = oncebit::cli::run(&words) {
        std::process::exit(if output_lost() { code.max(1) } else { code });
    }
    let result = run(words);
    if let Err(e) = &result {
        write_err(&format!("oncebit: {e}\n"));
    }
    if result.is_err() || output_lost() {
        std::process::exit(2);
    }
}
