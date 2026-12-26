//! The plain value of a document. An alias stands for a copy of the value at its anchor.
use super::node::{Content, Node};
use crate::js::number::num;
use crate::js::{Json, Map};
use std::collections::HashMap;

/// How many copies of one value the aliases may make, also through other aliases.
const MAX_COPIES: usize = 100;
/// How much memory all copies may take together, in bytes.
const MAX_COPIED: usize = 1 << 24;
/// About the memory of a value without its text.
const VALUE_SIZE: usize = 64;

struct Anchor<'n> {
    node: &'n Node,
    /// The anchor itself and its aliases so far.
    count: usize,
    /// The highest number of copies inside of the node, once it is known.
    weight: usize,
    /// Missing while the value is being built.
    value: Option<Json>,
}

#[derive(Default)]
struct Values<'n> {
    anchors: HashMap<usize, Anchor<'n>>,
    copied: usize,
}

pub fn value(root: &Node) -> Result<Json, String> {
    Values::default().value(root)
}

impl<'n> Values<'n> {
    fn value(&mut self, node: &'n Node) -> Result<Json, String> {
        if let Some(id) = node.anchor {
            self.anchors.insert(id, Anchor { node, count: 1, weight: 0, value: None });
        }
        let value = match &node.content {
            Content::Scalar(value) => value.clone(),
            Content::Alias(name, target) => self.alias(name, *target)?,
            Content::Seq(nodes) => Json::Arr(nodes.iter().map(|node| self.value(node)).collect::<Result<_, _>>()?),
            Content::Map(pairs) => {
                let mut map = Map::new();
                for (key, value) in pairs {
                    let key = key_text(self.value(key)?)?;
                    map.insert(key, value.as_ref().map_or(Ok(Json::Null), |value| self.value(value))?);
                }
                Json::Obj(map)
            }
        };
        if let Some(anchor) = node.anchor.and_then(|id| self.anchors.get_mut(&id)) {
            anchor.value = Some(copy(&value, &mut self.copied)?);
        }
        Ok(value)
    }

    fn alias(&mut self, name: &str, target: Option<usize>) -> Result<Json, String> {
        let known = target.and_then(|id| self.anchors.get(&id));
        let unresolved = || format!("Unresolved alias (the anchor must be set before the alias): {name}");
        let weight = known.map(|anchor| if anchor.weight == 0 { self.weight(anchor.node) } else { anchor.weight });
        let anchor = target.and_then(|id| self.anchors.get_mut(&id)).ok_or_else(unresolved)?;
        anchor.count += 1;
        anchor.weight = weight.unwrap_or(0);
        if anchor.count * anchor.weight > MAX_COPIES {
            return Err("Excessive alias count indicates a resource exhaustion attack".into());
        }
        let is_inside = || format!("The alias {name} inside of its own anchor is not supported");
        copy(anchor.value.as_ref().ok_or_else(is_inside)?, &mut self.copied)
    }

    fn weight(&self, node: &Node) -> usize {
        let of_pair = |(key, value): &(Node, Option<Node>)| {
            self.weight(key).max(value.as_ref().map_or(1, |value| self.weight(value)))
        };
        match &node.content {
            Content::Scalar(_) => 1,
            Content::Alias(_, target) => {
                let anchor = target.and_then(|id| self.anchors.get(&id));
                anchor.map_or(0, |anchor| anchor.count * anchor.weight)
            }
            Content::Seq(nodes) => nodes.iter().map(|node| self.weight(node)).max().unwrap_or(0),
            Content::Map(pairs) => pairs.iter().map(of_pair).max().unwrap_or(0),
        }
    }
}

fn copy(value: &Json, copied: &mut usize) -> Result<Json, String> {
    *copied += size(value);
    if *copied > MAX_COPIED { Err("The aliases copy too much text".into()) } else { Ok(value.clone()) }
}

fn size(value: &Json) -> usize {
    VALUE_SIZE + match value {
        Json::Str(text) => text.len(),
        Json::Arr(items) => items.iter().map(size).sum(),
        Json::Obj(map) => map.iter().map(|(key, value)| key.len() + size(value)).sum(),
        _ => 0,
    }
}

fn key_text(key: Json) -> Result<String, String> {
    match key {
        Json::Null => Ok(String::new()),
        Json::Bool(value) => Ok(value.to_string()),
        Json::Num(value) => Ok(num(value)),
        Json::Str(text) => Ok(text),
        Json::Arr(_) | Json::Obj(_) => Err("A list or a map as a key is not supported".into()),
    }
}
