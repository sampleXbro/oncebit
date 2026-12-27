//! A string-keyed map with JavaScript object order: array-index keys first in number
//! order, then the others in insertion order. Setting an existing key keeps its place.
use std::collections::{BTreeMap, HashMap};

/// With so few keys a look at each is faster than a hash table. Nearly every object of a graph or a log is that small.
const SMALL: usize = 8;

#[derive(Clone, Debug)]
pub struct Map<V> {
    entries: Vec<(String, V)>,
    /// The place of every key. A map that never had more than `SMALL` keys has none.
    index: Option<Box<HashMap<String, usize>>>,
    /// How many leading entries are array-index keys.
    digits: usize,
}

/// The numeric value of a canonical array index (`"0"`, `"17"`), up to 2^32 - 2.
fn array_index(key: &str) -> Option<u32> {
    let plain = key == "0" || (!key.starts_with('0') && key.bytes().all(|b| b.is_ascii_digit()));
    if key.is_empty() || key.len() > 10 || !plain {
        return None;
    }
    key.parse::<u32>().ok().filter(|n| *n < u32::MAX)
}

impl<V> Default for Map<V> {
    fn default() -> Self {
        Self { entries: Vec::new(), index: None, digits: 0 }
    }
}

impl<V> Map<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn find(&self, key: &str) -> Option<usize> {
        match &self.index {
            Some(index) => index.get(key).copied(),
            None => self.entries.iter().position(|(known, _)| known == key),
        }
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.find(key).is_some()
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.find(key).map(|at| &self.entries[at].1)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        self.find(key).map(|at| &mut self.entries[at].1)
    }

    pub fn insert(&mut self, key: impl Into<String>, value: V) -> Option<V> {
        let key = key.into();
        if let Some(at) = self.find(&key) {
            return Some(std::mem::replace(&mut self.entries[at].1, value));
        }
        let at = match array_index(&key) {
            Some(n) => {
                let head = &self.entries[..self.digits];
                let at = head.partition_point(|(k, _)| array_index(k).is_some_and(|m| m < n));
                self.digits += 1;
                at
            }
            None => self.entries.len(),
        };
        self.entries.insert(at, (key, value));
        self.reindex(at);
        None
    }

    pub fn remove(&mut self, key: &str) -> Option<V> {
        let at = self.find(key)?;
        if let Some(index) = &mut self.index {
            index.remove(key);
        }
        let (_, value) = self.entries.remove(at);
        if at < self.digits {
            self.digits -= 1;
        }
        self.reindex(at);
        Some(value)
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&str, &V) -> bool) {
        self.entries.retain(|(k, v)| keep(k, v));
        self.digits = self.entries.iter().take_while(|(k, _)| array_index(k).is_some()).count();
        self.index = None;
        self.reindex(0);
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&str, &V)> + ExactSizeIterator {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (k.as_str(), v))
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator {
        self.entries.iter().map(|(k, _)| k.as_str())
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        self.entries.iter().map(|(_, v)| v)
    }

    /// Notes the places from this one on. A map that just became large gets its index here.
    fn reindex(&mut self, from: usize) {
        let places = self.entries.iter().enumerate().map(|(at, (key, _))| (key, at));
        match &mut self.index {
            Some(index) => places.skip(from).for_each(|(key, at)| match index.get_mut(key) {
                Some(place) => *place = at,
                None => {
                    index.insert(key.clone(), at);
                }
            }),
            None if self.entries.len() > SMALL => self.index = Some(Box::new(places.map(|(key, at)| (key.clone(), at)).collect())),
            None => {}
        }
    }
}

impl<V: PartialEq> PartialEq for Map<V> {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

/// Fast for any keys: the number-like ones are put in front in one step, not each on its own.
impl<K: Into<String>, V> FromIterator<(K, V)> for Map<V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(items: I) -> Self {
        let mut map = Self::new();
        let mut numbers = BTreeMap::new();
        for (key, value) in items {
            let key = key.into();
            match array_index(&key) {
                Some(n) => drop(numbers.insert(n, (key, value))),
                None => drop(map.insert(key, value)),
            }
        }
        if !numbers.is_empty() {
            map.digits = numbers.len();
            map.entries = numbers.into_values().chain(map.entries).collect();
            map.reindex(0);
        }
        map
    }
}

/// Takes the list as it is when no key is there twice and none is a number, as in nearly every JSON text.
impl<V> From<Vec<(String, V)>> for Map<V> {
    fn from(entries: Vec<(String, V)>) -> Self {
        let mut map = Self { entries, index: None, digits: 0 };
        map.reindex(0);
        let is_twice = |(at, (key, _)): (usize, &(String, V))| map.entries[..at].iter().any(|(known, _)| known == key);
        let has_twins = match &map.index {
            Some(index) => index.len() < map.len(),
            None => map.entries.iter().enumerate().any(is_twice),
        };
        if has_twins || map.keys().any(|key| array_index(key).is_some()) { map.entries.into_iter().collect() } else { map }
    }
}

impl<V> IntoIterator for Map<V> {
    type Item = (String, V);
    type IntoIter = std::vec::IntoIter<(String, V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}
