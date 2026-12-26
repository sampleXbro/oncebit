//! What stands before a key or a value: a mark, an anchor, a tag, comments and white space.
use crate::yaml::fault::Fault;
use crate::yaml::token::{Kind, Token};

const TAB: &str = "Tabs are not allowed as indentation";

/// Where a group of tokens stands.
pub struct Place<'t> {
    /// The name of the flow collection around it.
    pub flow: Option<&'static str>,
    /// The mark that belongs there.
    pub mark: Kind,
    /// What follows the group.
    pub next: Option<Token<'t>>,
    pub offset: usize,
    /// The indentation of the collection around it.
    pub indent: usize,
    pub at_line_start: bool,
}

#[derive(Default)]
pub struct Props<'t> {
    pub mark: Option<Token<'t>>,
    pub comma: Option<Token<'t>>,
    pub anchor: Option<Token<'t>>,
    pub tag: Option<Token<'t>>,
    pub has_comment: bool,
    pub has_newline: bool,
    /// The last line break after an anchor or a tag.
    pub newline_after: Option<usize>,
    /// Where the anchor or the tag starts, or the end.
    pub start: usize,
    pub end: usize,
    at_newline: bool,
    has_space: bool,
    needs_space: bool,
    /// White space with a tab, which is an error where indentation counts.
    tab: Option<Token<'t>>,
}

impl<'t> Place<'t> {
    pub fn read(&self, tokens: &[Token<'t>]) -> Result<Props<'t>, Fault> {
        let is_start = self.at_line_start;
        let mut props = Props { at_newline: is_start, has_space: is_start, ..Props::default() };
        for token in tokens {
            props.check_space_before(token)?;
            let is_content = !matches!(token.kind, Kind::Comment | Kind::Newline);
            if let Some(tab) = props.tab.take().filter(|_| is_content && props.at_newline) {
                return Err(tab.fault(TAB));
            }
            self.take(&mut props, *token)?;
        }
        if let Some(next) = &self.next {
            props.check_space_before(next)?;
        }
        let is_indent = |tab: &Token| props.at_newline && tab.indent <= self.indent
            || self.next.is_some_and(|next| next.kind.is_block());
        if let Some(tab) = props.tab.filter(is_indent) {
            return Err(tab.fault(TAB));
        }
        props.end = tokens.last().map_or(self.offset, Token::end);
        let first = [props.anchor, props.tag].iter().flatten().map(|token| token.offset).min();
        props.start = first.unwrap_or(props.end);
        Ok(props)
    }

    fn take(&self, props: &mut Props<'t>, token: Token<'t>) -> Result<(), Fault> {
        let has_props = props.anchor.is_some() || props.tag.is_some();
        match token.kind {
            Kind::Space => {
                let is_flow_document =
                    self.mark == Kind::DocStart && self.next.is_some_and(|next| next.kind == Kind::Flow);
                let is_checked = self.flow.is_none() && !is_flow_document;
                props.tab = Some(token).filter(|token| is_checked && token.source.contains('\t'));
                props.has_space = true;
            }
            Kind::Newline => {
                props.has_newline = true;
                props.newline_after = if has_props { Some(token.offset) } else { None };
                props.at_newline = true;
                props.has_space = true;
            }
            Kind::Comment if props.has_space => {
                props.has_comment = true;
                props.at_newline = false;
            }
            Kind::Comment => return Err(token.fault(super::COMMENT_WITHOUT_SPACE)),
            kind if kind == self.mark && has_props => {
                return Err(token.fault(format!("Anchors and tags must be after the {} indicator", token.source)));
            }
            _ => self.set(props, token)?,
        }
        Ok(())
    }

    /// Keeps a token that may be there only once.
    fn set(&self, props: &mut Props<'t>, token: Token<'t>) -> Result<(), Fault> {
        let slot = match token.kind {
            Kind::Anchor => &mut props.anchor,
            Kind::Tag => &mut props.tag,
            kind if kind == self.mark => &mut props.mark,
            Kind::Comma if self.flow.is_some() => &mut props.comma,
            _ => return Err(token.fault(format!("Unexpected {} token", token.name()))),
        };
        if slot.replace(token).is_some() {
            return Err(token.fault(match token.kind {
                Kind::Anchor => "A node can have at most one anchor".into(),
                Kind::Tag => "A node can have at most one tag".into(),
                _ => format!("Unexpected {} in {}", token.source, self.flow.unwrap_or("collection")),
            }));
        }
        props.at_newline = matches!(token.kind, Kind::SeqItem | Kind::ExplicitKey);
        props.has_space = false;
        props.needs_space = matches!(token.kind, Kind::Anchor | Kind::Tag);
        Ok(())
    }
}

impl Props<'_> {
    /// Whether there is neither a mark nor an anchor nor a tag.
    pub fn is_empty(&self) -> bool {
        self.mark.is_none() && self.anchor.is_none() && self.tag.is_none()
    }

    /// An anchor or a tag needs white space after it.
    fn check_space_before(&mut self, token: &Token) -> Result<(), Fault> {
        let is_space = matches!(token.kind, Kind::Space | Kind::Newline | Kind::Comma)
            || token.kind == Kind::Plain && token.source.is_empty();
        if std::mem::take(&mut self.needs_space) && !is_space {
            let message = "Tags and anchors must be separated from the next token by white space";
            return Err(Fault::at(token.offset, message));
        }
        Ok(())
    }

    /// The place of an empty value after these tokens: before the last lines, but after spaces.
    pub fn empty_place(&self, tokens: &[Token]) -> usize {
        let blank = tokens.iter().rev().take_while(|token| token.kind.is_blank()).count();
        let (before, blank) = tokens.split_at(tokens.len() - blank);
        let spaces = blank.iter().take_while(|token| token.kind == Kind::Space && !before.is_empty());
        let length = |token: &Token| token.source.len();
        self.end - blank.iter().map(length).sum::<usize>() + spaces.map(length).sum::<usize>()
    }
}
