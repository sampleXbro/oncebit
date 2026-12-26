//! What happens outside of collections: between documents, at their start and after a value.
use super::tree::{Item, Part};
use super::{Parser, Piece};
use crate::js::quote;
use crate::yaml::token::{Kind, Token};

fn unexpected<'t>(token: Token, place: &str) -> Piece<'t> {
    let source = if token.source.is_empty() { String::new() } else { format!(": {}", quote(token.source)) };
    Piece::Fault(token.fault(format!("Unexpected {} token in YAML {place}{source}", token.name())))
}

impl Parser<'_> {
    pub fn stream(&mut self) -> bool {
        let token = self.token;
        match token.kind {
            Kind::Directive => self.done.push(Piece::Directive(token)),
            Kind::ByteOrderMark | Kind::Space | Kind::Comment | Kind::Newline => {}
            Kind::DocMode => self.stack.push(Part::with(Kind::Document, token, Item::default())),
            Kind::DocStart => self.stack.push(Part::with(Kind::Document, token, Item::starting(vec![token]))),
            _ => self.done.push(unexpected(token, "stream")),
        }
        true
    }

    pub fn document(&mut self) -> bool {
        let token = self.token;
        let Some(item) = self.stack.last_mut().and_then(Part::open_item) else { return self.line_end() };
        match token.kind {
            Kind::DocStart if !item.start.iter().all(|token| token.kind.is_blank()) => return false,
            Kind::DocStart | Kind::Anchor | Kind::Tag | Kind::Space | Kind::Comment | Kind::Newline => {
                item.start.push(token);
            }
            _ => match self.start_value() {
                Some(value) => self.stack.push(value),
                None => self.done.push(unexpected(token, "document")),
            },
        }
        true
    }

    pub fn document_end(&mut self) -> bool {
        if self.token.kind != Kind::DocMode {
            self.add_to_end();
        }
        true
    }

    pub fn block_scalar(&mut self) -> bool {
        let Some(scalar) = self.stack.last_mut() else { return false };
        match self.token.kind {
            Kind::Space | Kind::Comment | Kind::Newline => scalar.add(self.token),
            Kind::Plain => {
                scalar.token.source = self.token.source;
                self.at_new_line = true;
                self.indent = 0;
                self.pop();
            }
            _ => return false,
        }
        true
    }

    /// After a scalar, a flow collection or the value of a document.
    pub fn line_end(&mut self) -> bool {
        match self.token.kind {
            Kind::Comma | Kind::DocStart | Kind::DocEnd | Kind::FlowEnd | Kind::MapValue => return false,
            Kind::Newline => self.on_key_line = false,
            _ => {}
        }
        self.add_to_end();
        true
    }

    fn add_to_end(&mut self) {
        if let Some(top) = self.stack.last_mut() {
            top.end.push(self.token);
        }
        if self.token.kind == Kind::Newline {
            self.pop();
        }
    }
}
