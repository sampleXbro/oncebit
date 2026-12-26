//! Block maps and lists, where the indentation decides what belongs together.
use super::tree::{has, split_key_props, Item, Part};
use super::Parser;
use crate::yaml::token::{Kind, Token};

impl<'t> Parser<'t> {
    pub fn block_map(&mut self) -> bool {
        let token = self.token;
        let Some(map) = self.stack.last_mut() else { return false };
        let indent = map.token.indent;
        match token.kind {
            Kind::Newline => {
                self.on_key_line = false;
                map.add_newline(token);
                return true;
            }
            Kind::Space | Kind::Comment => {
                map.add_blank(token);
                return true;
            }
            _ if token.indent < indent => return false,
            _ => {}
        }
        let Some(item) = map.items.last_mut() else { return false };
        let at_map_indent = !self.on_key_line && token.indent == indent;
        let is_next = at_map_indent && (item.sep.is_some() || item.has_explicit_key) && token.kind != Kind::SeqItem;
        let is_new = is_next || item.value.is_some();
        let mut start = if is_next && item.value.is_none() { item.split_lines(indent) } else { Vec::new() };
        match token.kind {
            Kind::Anchor | Kind::Tag if is_new => {
                self.on_key_line = true;
                start.push(token);
                map.items.push(Item::starting(start));
            }
            Kind::Anchor | Kind::Tag => map.add(token),
            Kind::ExplicitKey if item.sep.is_none() && !item.has_explicit_key => {
                self.on_key_line = true;
                item.start.push(token);
                item.has_explicit_key = true;
            }
            Kind::ExplicitKey => {
                self.on_key_line = true;
                start.push(token);
                let next = Item { has_explicit_key: true, ..Item::starting(start) };
                if is_new { map.items.push(next) } else { self.stack.push(Part::with(Kind::BlockMap, token, next)) }
            }
            Kind::MapValue => {
                self.on_key_line = true;
                self.map_colon(start, is_next);
            }
            kind if kind.is_scalar() && !is_new && item.sep.is_some() => self.stack.push(Part::new(token)),
            kind if kind.is_scalar() => {
                self.on_key_line = true;
                if is_new {
                    map.items.push(Item::starting(start));
                }
                map.add_key(Part::new(token));
            }
            kind => {
                let is_same_line = item.sep.as_ref().is_some_and(|sep| !has(sep, Kind::Newline));
                if kind == Kind::SeqItem && is_same_line && !item.has_explicit_key {
                    self.attach(Part::new(token));
                    return true;
                }
                let Some(value) = self.start_value() else { return false };
                if let Some(map) = self.stack.last_mut().filter(|_| at_map_indent && kind != Kind::SeqItem) {
                    map.items.push(Item::starting(start));
                }
                self.stack.push(value);
            }
        }
        true
    }

    fn map_colon(&mut self, mut start: Vec<Token<'t>>, is_next: bool) {
        let colon = self.token;
        let Some(map) = self.stack.last_mut() else { return };
        let Some(item) = map.items.last_mut() else { return };
        let is_explicit = item.has_explicit_key;
        let nested = match &mut item.sep {
            None if is_explicit && !has(&item.start, Kind::Newline) => {
                Item::of_colon(split_key_props(&mut item.start), colon)
            }
            None => {
                item.sep = Some(vec![colon]);
                return;
            }
            Some(_) if item.value.is_some() || is_next && !is_explicit => {
                map.items.push(Item::of_colon(start, colon));
                return;
            }
            Some(sep) if has(sep, Kind::MapValue) => Item::of_colon(start, colon),
            Some(sep) => {
                let is_flow_key = item.key.as_ref().is_some_and(|key| key.is_flow_value());
                if !is_explicit || !is_flow_key || has(sep, Kind::Newline) {
                    sep.append(&mut start);
                    sep.push(colon);
                    return;
                }
                sep.push(colon);
                let start = split_key_props(&mut item.start);
                Item { start, key: item.key.take(), sep: item.sep.take(), ..Item::default() }
            }
        };
        self.stack.push(Part::with(Kind::BlockMap, colon, nested));
    }

    pub fn block_seq(&mut self) -> bool {
        let token = self.token;
        let Some(seq) = self.stack.last_mut() else { return false };
        let is_deeper = token.indent > seq.token.indent;
        let is_same = token.indent == seq.token.indent;
        match token.kind {
            Kind::Newline => seq.add_newline(token),
            Kind::Space | Kind::Comment => seq.add_blank(token),
            Kind::Anchor | Kind::Tag if is_deeper && seq.open_item().is_some() => seq.add(token),
            Kind::SeqItem if is_same => match seq.open_item().filter(|item| !has(&item.start, Kind::SeqItem)) {
                Some(item) => item.start.push(token),
                None => seq.items.push(Item::starting(vec![token])),
            },
            _ => match if is_deeper { self.start_value() } else { None } {
                Some(value) => self.stack.push(value),
                None => return false,
            },
        }
        true
    }

    /// The part that starts with the current token, if a value can start with it.
    pub fn start_value(&mut self) -> Option<Part<'t>> {
        let token = self.token;
        match token.kind {
            Kind::BlockHeader => Some(Part::with(Kind::BlockScalar, token, Item::starting(vec![token]))),
            Kind::FlowStart => Some(Part::new(Token { kind: Kind::Flow, ..token })),
            Kind::SeqItem => Some(Part::with(Kind::BlockSeq, token, Item::starting(vec![token]))),
            Kind::ExplicitKey => {
                self.on_key_line = true;
                let mut start = self.take_key_props();
                start.push(token);
                Some(Part::with(Kind::BlockMap, token, Item { has_explicit_key: true, ..Item::starting(start) }))
            }
            Kind::MapValue => {
                self.on_key_line = true;
                let start = self.take_key_props();
                Some(Part::with(Kind::BlockMap, token, Item::of_colon(start, token)))
            }
            kind => kind.is_scalar().then(|| Part::new(token)),
        }
    }

    /// Takes what stands before a key out of the part on top of the stack.
    fn take_key_props(&mut self) -> Vec<Token<'t>> {
        let parent = self.stack.last_mut().filter(|part| part.kind() != Kind::Flow);
        match parent.and_then(|part| part.items.last_mut()) {
            Some(Item { sep: Some(sep), .. }) => split_key_props(sep),
            Some(item) => split_key_props(&mut item.start),
            None => Vec::new(),
        }
    }

    /// The part on top of the stack is a key: a map takes its place.
    pub fn turn_into_map(&mut self) -> bool {
        let Some(mut key) = self.stack.pop() else { return false };
        let start = self.take_key_props();
        key.turn_keys_into_values();
        let bracket = usize::from(key.kind() == Kind::Flow).min(key.end.len());
        let mut sep = key.end.split_off(bracket);
        sep.push(self.token);
        self.on_key_line = true;
        let token = key.token;
        let item = Item { sep: Some(sep), ..Item::starting(start).with_key(key) };
        self.stack.push(Part::with(Kind::BlockMap, token, item));
        true
    }
}
