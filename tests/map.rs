//! The object map against a plain list with the rules of JavaScript: number-like keys first in number order, then the others
//! in the order in which they came. Small maps have no hash table, so the sizes go up and down around that border.
mod common;

use common::{Report, random::Random};
use oncebit::js::Map;

/// The simple version: every step looks at the whole list.
#[derive(Clone, Default)]
struct List(Vec<(String, usize)>);

fn number(key: &str) -> Option<u32> {
    key.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == key)
}

impl List {
    fn at(&self, key: &str) -> Option<usize> {
        self.0.iter().position(|(known, _)| known == key)
    }

    fn insert(&mut self, key: &str, value: usize) -> Option<usize> {
        if let Some(at) = self.at(key) {
            return Some(std::mem::replace(&mut self.0[at].1, value));
        }
        self.0.push((key.to_string(), value));
        // The sort is stable, so the other keys keep their order.
        self.0.sort_by_key(|(key, _)| number(key).map_or(u64::MAX, u64::from));
        None
    }

    fn remove(&mut self, key: &str) -> Option<usize> {
        self.at(key).map(|at| self.0.remove(at).1)
    }
}

const ODD_KEYS: [&str; 16] = ["0", "1", "10", "9", "007", "4294967294", "4294967295", "4294967296", "-1", "1.5", "", "é", "__proto__", "a", "b", "+1"];

fn key(random: &mut Random) -> String {
    if random.chance(40) { random.pick(&ODD_KEYS).to_string() } else { format!("k{}", random.below(22)) }
}

#[test]
fn a_map_behaves_like_a_plain_list() {
    let (mut report, mut largest) = (Report::default(), 0);
    for seed in 0..3000 {
        let mut random = Random::new(seed);
        let size = random.pick(&[&0usize, &3, &8, &9, &20]);
        let pairs: Vec<(String, usize)> = (0..*size).map(|value| (key(&mut random), value)).collect();
        let mut list = List::default();
        for (key, value) in &pairs {
            list.insert(key, *value);
        }
        // The three ways to make a map of a list.
        let mut map: Map<usize> = match random.below(3) {
            0 => pairs.into_iter().collect(),
            1 => Map::from(pairs),
            _ => pairs.into_iter().fold(Map::new(), |mut map, (key, value)| {
                map.insert(key, value);
                map
            }),
        };
        for step in 0..30 {
            let (key, value) = (key(&mut random), 100 + step);
            match random.below(20) {
                0..=8 => report.check((seed, step, &key), map.insert(key.as_str(), value), list.insert(&key, value)),
                9..=15 => report.check((seed, step, &key), map.remove(&key), list.remove(&key)),
                16 => {
                    let odd = random.below(2);
                    map.retain(|key, value| key.len() < 3 || value % 2 == odd);
                    list.0.retain(|(key, value)| key.len() < 3 || value % 2 == odd);
                }
                17 => map = map.clone(),
                18 => {
                    map.iter_mut().for_each(|(_, value)| *value += 1);
                    list.0.iter_mut().for_each(|(_, value)| *value += 1);
                }
                _ => {
                    let at = list.at(&key);
                    report.check((seed, step, &key), map.get_mut(&key).map(|value| std::mem::replace(value, 7)), at.map(|at| std::mem::replace(&mut list.0[at].1, 7)));
                }
            }
            largest = largest.max(map.len());
            let shown: Vec<(String, usize)> = map.iter().map(|(key, value)| (key.to_string(), *value)).collect();
            report.check((seed, step), (map.len(), map.is_empty()), (list.0.len(), list.0.is_empty()));
            for (key, value) in &list.0 {
                report.check((seed, step, key), (map.get(key), map.contains_key(key)), (Some(value), true));
            }
            report.check((seed, step, &key), map.contains_key(&key), list.at(&key).is_some());
            report.check((seed, step), shown, list.0.clone());
        }
    }
    drop(report);
    assert!(largest > 20, "the largest map had {largest} keys");
}
