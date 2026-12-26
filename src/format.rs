//! Portable line format. Tabs separate fields, never part of field values.
use crate::index::Index;
use crate::model::{Error, Key, Lesson};
use std::fmt::Write;

impl Index {
    /// Parse a complete snapshot or return an error. Never return partial matches.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut lines = text.lines();
        if lines.next() != Some("oncebit-v1") {
            return Err(Error("expected oncebit-v1 header".into()));
        }
        let mut index = Self::default();
        let mut pending = None;
        for (i, line) in lines.enumerate() {
            let parts: Vec<_> = line.splitn(4, '\t').collect();
            let step = (|| {
                if let ["lesson", id, rule] = parts.as_slice() {
                    if let Some(item) = pending.take() { index.teach(item)?; }
                    pending = Some(Lesson::new(id, rule)?);
                    return Ok(());
                }
                let item = pending.take().ok_or_else(|| Error("expected lesson".into()))?;
                pending = Some(match parts.as_slice() {
                    ["file", p] => item.file(p)?,
                    ["linked-file", p] => item.linked_file(p)?,
                    ["symbol", p, s] => item.symbol(p, s)?,
                    ["check", id] => item.check(id)?,
                    ["evidence", note] if item.evidence().is_none() => item.with_evidence(note)?,
                    _ => return Err(Error("invalid record".into())),
                });
                Ok(())
            })();
            step.map_err(|e: Error| Error(format!("line {}: {e}", i + 2)))?;
        }
        if let Some(item) = pending { index.teach(item)?; }
        Ok(index)
    }

    /// Serialize in teaching order with deterministic target order.
    pub fn encode(&self) -> String {
        let mut out = String::from("oncebit-v1\n");
        for item in self.lessons() {
            writeln!(out, "lesson\t{}\t{}", item.id(), item.rule()).unwrap();
            if let Some(note) = item.evidence() {
                writeln!(out, "evidence\t{note}").unwrap();
            }
            for key in item.keys() {
                match key {
                    Key::File(p) => writeln!(out, "file\t{p}"),
                    Key::LinkedFile(p) => writeln!(out, "linked-file\t{p}"),
                    Key::Symbol(p, s) => writeln!(out, "symbol\t{p}\t{s}"),
                    Key::Check(c) => writeln!(out, "check\t{c}"),
                }.unwrap();
            }
        }
        out
    }
}
