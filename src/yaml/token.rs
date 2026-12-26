//! Tokens: the smallest pieces of a YAML text.
use super::fault::Fault;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    ByteOrderMark,
    Directive,
    /// The content of a document starts here.
    DocMode,
    DocStart,
    DocEnd,
    Newline,
    Space,
    Comment,
    SeqItem,
    ExplicitKey,
    MapValue,
    Comma,
    FlowStart,
    FlowEnd,
    /// A flow collection stops without its bracket.
    FlowBreak,
    Anchor,
    Tag,
    Alias,
    /// A plain scalar, or the lines of a block scalar.
    Plain,
    SingleQuoted,
    DoubleQuoted,
    BlockHeader,
    Unknown,
    // Built from tokens by the parser.
    Document,
    BlockScalar,
    BlockMap,
    BlockSeq,
    Flow,
}

impl Kind {
    /// The kind of a piece of text. A plain scalar has no mark of its own, so the lexer names it.
    pub fn of(source: &str) -> Self {
        match source {
            "\u{feff}" => Self::ByteOrderMark,
            "---" => Self::DocStart,
            "..." => Self::DocEnd,
            "\n" | "\r\n" => Self::Newline,
            "-" => Self::SeqItem,
            "?" => Self::ExplicitKey,
            ":" => Self::MapValue,
            "," => Self::Comma,
            "{" | "[" => Self::FlowStart,
            "}" | "]" => Self::FlowEnd,
            _ => match source.as_bytes().first() {
                Some(b' ' | b'\t') => Self::Space,
                Some(b'#') => Self::Comment,
                Some(b'%') => Self::Directive,
                Some(b'&') => Self::Anchor,
                Some(b'!') => Self::Tag,
                Some(b'*') => Self::Alias,
                Some(b'\'') => Self::SingleQuoted,
                Some(b'"') => Self::DoubleQuoted,
                Some(b'|' | b'>') => Self::BlockHeader,
                _ => Self::Unknown,
            },
        }
    }

    pub fn is_blank(self) -> bool {
        matches!(self, Self::Newline | Self::Space | Self::Comment)
    }

    /// An alias or a scalar that is not a block scalar.
    pub fn is_scalar(self) -> bool {
        matches!(self, Self::Alias | Self::Plain | Self::SingleQuoted | Self::DoubleQuoted)
    }

    pub fn is_block(self) -> bool {
        matches!(self, Self::BlockMap | Self::BlockSeq)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Token<'t> {
    pub kind: Kind,
    /// The byte where it starts.
    pub offset: usize,
    /// The indentation at its place; `- `, `? ` and `: ` at the start of a line count too.
    pub indent: usize,
    pub source: &'t str,
}

impl Token<'_> {
    pub fn end(&self) -> usize {
        self.offset + self.source.len()
    }

    pub fn fault(&self, message: impl Into<String>) -> Fault {
        Fault::span(self.offset, self.end(), message)
    }

    /// The name used in messages.
    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::ByteOrderMark => "byte-order-mark",
            Kind::Directive => "directive-line",
            Kind::DocMode => "doc-mode",
            Kind::DocStart => "doc-start",
            Kind::DocEnd => "doc-end",
            Kind::Newline => "newline",
            Kind::Space => "space",
            Kind::Comment => "comment",
            Kind::SeqItem => "seq-item-ind",
            Kind::ExplicitKey => "explicit-key-ind",
            Kind::MapValue => "map-value-ind",
            Kind::Comma => "comma",
            Kind::FlowStart if self.source == "{" => "flow-map-start",
            Kind::FlowStart => "flow-seq-start",
            Kind::FlowEnd if self.source == "}" => "flow-map-end",
            Kind::FlowEnd => "flow-seq-end",
            Kind::FlowBreak => "flow-error-end",
            Kind::Anchor => "anchor",
            Kind::Tag => "tag",
            Kind::Alias => "alias",
            Kind::Plain => "scalar",
            Kind::SingleQuoted => "single-quoted-scalar",
            Kind::DoubleQuoted => "double-quoted-scalar",
            Kind::BlockHeader => "block-scalar-header",
            _ => "unknown",
        }
    }
}
