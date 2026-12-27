//! The commands behind `oncebit index`: they read and write the exact index.
use crate::{Result, output, project_index, storage};
use oncebit::cli::{flags::{is_on, string}, parse::Parsed};
use oncebit::sys::console::write_out;
use oncebit::{Lesson, Query};
use std::env;
use std::path::PathBuf;

const NO_STORE: &str = "there is no exact index here, `oncebit index add` makes one. For lessons use `oncebit query` or \
    `oncebit validate`.";

/// The targets of a call, each symbol with its file.
fn targets(parsed: &Parsed) -> Result<(Vec<(&str, Option<&str>)>, Vec<&str>)> {
    let (mut files, mut checks) = (Vec::new(), Vec::new());
    for (name, value) in &parsed.values {
        match *name {
            "file" => files.push((value.as_str(), None)),
            "check" => checks.push(value.as_str()),
            "symbol" => {
                let (_, symbol): &mut (&str, Option<&str>) = files.last_mut().ok_or("--symbol needs --file in front of it")?;
                if symbol.replace(value).is_some() { return Err("repeat --file for each symbol".into()); }
            }
            _ => {}
        }
    }
    Ok((files, checks))
}

pub(super) fn run(command: &str, parsed: &Parsed) -> Result<()> {
    let text = |name: &str| string(&parsed.flags, name);
    let project = command == "index candidates" || is_on(&parsed.flags, "project");
    if project && text("db").is_some() { return Err("choose --db or --project".into()); }
    let path = match text("db") {
        Some(db) => PathBuf::from(db),
        None => storage::default_store(&env::current_dir()?),
    };
    let (files, checks) = targets(parsed)?;
    if command == "index add" {
        let needed = |name: &str| text(name).ok_or_else(|| format!("--{name} is required"));
        let mut item = Lesson::new(needed("id")?, needed("rule")?)?.with_evidence(needed("evidence")?)?;
        for (file, symbol) in files {
            item = match symbol { Some(name) => item.symbol(file, name)?, None => item.file(file)? };
        }
        for id in checks { item = item.check(id)?; }
        return storage::teach(&path, item);
    }
    if !project && text("db").is_none() && path.symlink_metadata().is_err() {
        return Err(NO_STORE.into());
    }
    let index = match (project, command) {
        (true, "index validate") => project_index::validate()?,
        (true, _) => project_index::load()?,
        (false, _) => storage::load(&path)?,
    };
    if command == "index validate" {
        write_out(&format!("{{\"lessons\":{}}}\n", index.len()));
        return Ok(());
    }
    if files.is_empty() && checks.is_empty() { return Err(format!("`oncebit {command}` needs a --file or a --check").into()); }
    let mut query = Query::default();
    for (file, symbol) in files {
        query = match symbol { Some(name) => query.symbol(file, name)?, None => query.file(file)? };
    }
    for id in checks { query = query.failed_check(id)?; }
    if command == "index candidates" {
        // IDs alone are smaller than their records in the size-bounded snapshot.
        // The host knows which IDs remain eligible and applies the final cap.
        output::candidates(&index.linked_candidates(&query));
    } else {
        output::recall(&index.recall(&query, limit(text("limit"))?));
    }
    Ok(())
}

fn limit(typed: Option<&str>) -> Result<usize> {
    let number = typed.map_or(Ok(3), str::parse).ok().filter(|number| (1..=100).contains(number));
    Ok(number.ok_or("--limit must be a number from 1 to 100")?)
}
