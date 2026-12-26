//! Flow maps and lists.
use super::tree::{Item, Part};
use super::Parser;
use crate::yaml::token::Kind;

impl Parser<'_> {
    pub fn flow(&mut self) -> bool {
        let token = self.token;
        let [.., parent, flow] = self.stack.as_mut_slice() else { return false };
        if token.kind == Kind::FlowBreak {
            while self.stack.last().is_some_and(|top| top.kind() == Kind::Flow) {
                self.pop();
            }
            return true;
        }
        if !flow.end.is_empty() {
            let is_colon = token.kind == Kind::MapValue;
            let ends_key = is_colon && parent.token.indent == flow.token.indent
                || token.kind == Kind::Newline && parent.items.last().is_some_and(|item| item.sep.is_none());
            if parent.kind() == Kind::BlockMap && ends_key {
                return false;
            }
            return if is_colon && parent.kind() != Kind::Flow { self.turn_into_map() } else { self.line_end() };
        }
        match token.kind {
            Kind::Comma | Kind::ExplicitKey => match flow.items.last_mut().filter(|item| item.sep.is_none()) {
                Some(item) => item.start.push(token),
                None => flow.items.push(Item::starting(vec![token])),
            },
            Kind::MapValue => match flow.open_item() {
                Some(item) => item.sep.get_or_insert_with(Vec::new).push(token),
                None => flow.items.push(Item::of_colon(Vec::new(), token)),
            },
            Kind::Space | Kind::Comment | Kind::Newline | Kind::Anchor | Kind::Tag => flow.add(token),
            Kind::FlowEnd => flow.end.push(token),
            kind if kind.is_scalar() && flow.open_item().is_none_or(|item| item.sep.is_none()) => {
                flow.add_key(Part::new(token));
            }
            _ => match self.start_value() {
                Some(value) => self.stack.push(value),
                None => return false,
            },
        }
        true
    }
}
