//! In-memory posting lists and deterministic query selection.
use crate::model::{Error, Key, Lesson, Query};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

// Higher scores win. At equal strength, prefer the key shared by fewer lessons.
type Score = (Reason, Reverse<usize>);
type Hit = (usize, Score);

/// Ordered from weakest to strongest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    File,
    Symbol,
    FailedCheck,
}

#[derive(Debug)]
pub struct Match<'a> {
    pub lesson: &'a Lesson,
    pub reason: Reason,
}

/// Each posting stores a lesson offset. Immutable queries can share an index.
#[derive(Debug, Default)]
pub struct Index {
    lessons: Vec<Lesson>,
    ids: BTreeSet<String>,
    postings: BTreeMap<Key, Vec<usize>>,
}

impl Index {
    pub fn len(&self) -> usize {
        self.lessons.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lessons.is_empty()
    }

    pub(crate) fn lessons(&self) -> &[Lesson] {
        &self.lessons
    }

    /// Reject unscoped and duplicate rules without modifying the index.
    pub fn teach(&mut self, lesson: Lesson) -> Result<(), Error> {
        if !lesson.has_targets() {
            return Err(Error(format!("{} has no target", lesson.id())));
        }
        if !self.ids.insert(lesson.id().to_owned()) {
            return Err(Error(format!("duplicate ID: {}", lesson.id())));
        }
        let offset = self.len();
        for key in lesson.keys() {
            self.postings.entry(key.clone()).or_default().push(offset);
        }
        self.lessons.push(lesson);
        Ok(())
    }

    /// Prefer the strongest match, then the least shared target, then stable ID.
    pub fn recall(&self, query: &Query, limit: usize) -> Vec<Match<'_>> {
        self.rank(query.keys(), limit)
    }

    /// Leave ordinary file matching and the final eligibility cutoff to the host.
    pub fn linked_candidates(&self, query: &Query) -> Vec<Match<'_>> {
        let linked = query.keys().filter(|key| !matches!(key, Key::File(_)));
        self.rank(linked, self.len())
    }

    fn collect_hits<'q>(&self, keys: impl Iterator<Item = &'q Key>) -> Vec<Hit> {
        let mut postings = keys
            .filter_map(|key| {
                let ids = self.postings.get(key)?;
                let reason = match key {
                    Key::File(_) | Key::LinkedFile(_) => Reason::File,
                    Key::Symbol(..) => Reason::Symbol,
                    Key::Check(_) => Reason::FailedCheck,
                };
                Some((ids.as_slice(), (reason, Reverse(ids.len()))))
            })
            .peekable();

        let Some((ids, score)) = postings.next() else {
            return Vec::new();
        };
        // One posting contains each lesson at most once. Only overlapping lists
        // need a map to keep the strongest reason for each lesson.
        if postings.peek().is_none() {
            ids.iter().map(|&offset| (offset, score)).collect()
        } else {
            let mut best = HashMap::with_capacity(ids.len());
            for (list, weight) in std::iter::once((ids, score)).chain(postings) {
                for &offset in list {
                    let current = best.entry(offset).or_insert(weight);
                    *current = (*current).max(weight);
                }
            }
            best.into_iter().collect()
        }
    }

    fn rank<'q>(&self, keys: impl Iterator<Item = &'q Key>, limit: usize) -> Vec<Match<'_>> {
        if limit == 0 {
            return Vec::new();
        }
        let mut hits = self.collect_hits(keys);
        // The unique ID makes ordering independent of both input and hash iteration.
        let compare = |(a, x): &Hit, (b, y): &Hit| {
            y.cmp(x)
                .then_with(|| self.lessons[*a].id().cmp(self.lessons[*b].id()))
        };
        if limit < hits.len() {
            hits.select_nth_unstable_by(limit, compare);
            hits.truncate(limit);
        }
        hits.sort_unstable_by(compare);
        hits.into_iter()
            .map(|(offset, (reason, _))| Match { lesson: &self.lessons[offset], reason })
            .collect()
    }
}
