//! The tree that the parser builds. It keeps every token, because the place of a token decides
//! whether it is allowed there.
use crate::yaml::token::{Kind, Token};

/// A document, a scalar or a collection. With any other kind it is a token that fits nowhere.
pub struct Part<'t> {
    /// The source is the text of a scalar or the bracket that opens a flow collection.
    pub token: Token<'t>,
    /// A document has one item with its value, a block scalar one with its header.
    pub items: Vec<Item<'t>>,
    /// The closing bracket and what follows in the same line.
    pub end: Vec<Token<'t>>,
}

#[derive(Default)]
pub struct Item<'t> {
    pub start: Vec<Token<'t>>,
    pub has_explicit_key: bool,
    pub key: Option<Box<Part<'t>>>,
    /// The tokens between key and value. Without them the item has no key either.
    pub sep: Option<Vec<Token<'t>>>,
    pub value: Option<Box<Part<'t>>>,
}

pub fn has(tokens: &[Token], kind: Kind) -> bool {
    tokens.iter().any(|token| token.kind == kind)
}

/// Takes the tokens that stand before a key in its own line.
pub fn split_key_props<'t>(props: &mut Vec<Token<'t>>) -> Vec<Token<'t>> {
    let ends = [Kind::DocStart, Kind::ExplicitKey, Kind::MapValue, Kind::SeqItem, Kind::Newline];
    let from = props.iter().rposition(|token| ends.contains(&token.kind)).map_or(0, |i| i + 1);
    let spaces = props.iter().skip(from).take_while(|token| token.kind == Kind::Space).count();
    props.split_off(from + spaces)
}

impl<'t> Item<'t> {
    pub fn starting(start: Vec<Token<'t>>) -> Self {
        Self { start, ..Self::default() }
    }

    /// An empty key with its `:`.
    pub fn of_colon(start: Vec<Token<'t>>, colon: Token<'t>) -> Self {
        Self { start, sep: Some(vec![colon]), ..Self::default() }
    }

    /// The item with a key and nothing after it yet.
    pub fn with_key(self, key: Part<'t>) -> Self {
        Self { key: Some(Box::new(key)), sep: Some(Vec::new()), ..self }
    }

    fn is_empty_line(&self) -> bool {
        let is_space = |token: &Token| matches!(token.kind, Kind::Newline | Kind::Space);
        self.sep.is_none() && self.value.is_none() && self.start.iter().all(is_space)
    }

    /// Takes the lines after an empty value from the second line break on: they belong to the next item.
    pub fn split_lines(&mut self, indent: usize) -> Vec<Token<'t>> {
        let Some(sep) = &mut self.sep else { return Vec::new() };
        let stays = |token: &Token| match token.kind {
            Kind::Newline | Kind::Space => false,
            Kind::Comment => token.indent > indent,
            _ => true,
        };
        let from = sep.iter().rposition(stays).map_or(0, |i| i + 1);
        let second = (from..sep.len()).filter(|i| sep[*i].kind == Kind::Newline).nth(1);
        second.map_or(Vec::new(), |i| sep.split_off(i))
    }
}

impl<'t> Part<'t> {
    pub fn new(token: Token<'t>) -> Self {
        Self { token, items: Vec::new(), end: Vec::new() }
    }

    /// A part of this kind that starts at `token`.
    pub fn with(kind: Kind, token: Token<'t>, item: Item<'t>) -> Self {
        Self { token: Token { kind, source: "", ..token }, items: vec![item], end: Vec::new() }
    }

    pub fn kind(&self) -> Kind {
        self.token.kind
    }

    pub fn is_flow_value(&self) -> bool {
        self.kind().is_scalar() || self.kind() == Kind::Flow
    }

    /// The last item, unless it is complete.
    pub fn open_item(&mut self) -> Option<&mut Item<'t>> {
        self.items.last_mut().filter(|item| item.value.is_none())
    }

    /// Adds a token to the open item, or to a new one.
    pub fn add(&mut self, token: Token<'t>) {
        match self.open_item() {
            Some(Item { sep: Some(sep), .. }) => sep.push(token),
            Some(item) => item.start.push(token),
            None => self.items.push(Item::starting(vec![token])),
        }
    }

    pub fn add_key(&mut self, key: Part<'t>) {
        let item = if self.open_item().is_some() { self.items.pop() } else { None };
        self.items.push(item.unwrap_or_default().with_key(key));
    }

    pub fn add_value(&mut self, value: Part<'t>) {
        let value = Some(Box::new(value));
        match self.open_item() {
            Some(item) => item.value = value,
            None => self.items.push(Item { value, ..Item::default() }),
        }
    }

    /// Adds a line break, which also ends a comment after the last value.
    pub fn add_newline(&mut self, newline: Token<'t>) {
        let value = self.items.last_mut().and_then(|item| item.value.as_mut());
        match value.filter(|value| value.end.last().is_some_and(|token| token.kind == Kind::Comment)) {
            Some(value) => value.end.push(newline),
            None => self.add(newline),
        }
    }

    /// Adds white space or a comment. A comment that is indented more than this collection belongs
    /// to the value above it.
    pub fn add_blank(&mut self, blank: Token<'t>) {
        let is_deeper = blank.kind == Kind::Comment && blank.indent > self.token.indent;
        match self.items.as_mut_slice() {
            [.., Item { value: Some(above), .. }, last]
                if is_deeper && last.is_empty_line() && (above.kind() == Kind::Flow || !above.end.is_empty()) =>
            {
                above.end.append(&mut last.start);
                above.end.push(blank);
                self.items.pop();
            }
            _ => self.add(blank),
        }
    }

    /// The entries of a flow list were read as keys. Without a `:` they are values.
    pub fn turn_keys_into_values(&mut self) {
        let is_list = self.token.source == "[";
        for item in self.items.iter_mut().filter(|item| is_list && item.value.is_none()) {
            let is_pair = has(&item.start, Kind::ExplicitKey);
            let Some(mut sep) = item.sep.take_if(|sep| !is_pair && !has(sep, Kind::MapValue)) else { continue };
            item.value = item.key.take();
            match item.value.as_mut().filter(|value| value.is_flow_value()) {
                Some(value) => value.end.append(&mut sep),
                None => item.start.append(&mut sep),
            }
        }
    }

    /// Takes the lines after the last item of a block collection: they belong to the part around it.
    pub fn split_trailing_lines(&mut self) -> Vec<Token<'t>> {
        let indent = self.token.indent;
        let is_outside = |token: &Token| match token.kind {
            Kind::Comment => indent == 0 || token.indent < indent,
            kind => kind.is_blank(),
        };
        let is_trailing =
            |item: &Item| item.sep.is_none() && item.value.is_none() && item.start.iter().all(is_outside);
        if !self.kind().is_block() || !self.items.last().is_some_and(is_trailing) {
            return Vec::new();
        }
        self.items.pop().map_or(Vec::new(), |item| item.start)
    }
}
