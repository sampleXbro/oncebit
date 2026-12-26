//! The content of a document with its places in the text.
use crate::js::Json;

pub struct Node {
    pub content: Content,
    /// The number of its anchor.
    pub anchor: Option<usize>,
    pub start: usize,
    pub end: usize,
    /// The end of the white space and the comments after it.
    pub after: usize,
}

pub enum Content {
    Scalar(Json),
    /// The name and, if there is one, the number of the anchor before it.
    Alias(String, Option<usize>),
    Seq(Vec<Node>),
    /// A key without a `:` has no value.
    Map(Vec<(Node, Option<Node>)>),
}

impl Node {
    pub fn new(content: Content, start: usize, end: usize, after: usize) -> Self {
        Self { content, anchor: None, start, end, after }
    }

    pub fn is_text(&self, text: &str) -> bool {
        matches!(&self.content, Content::Scalar(Json::Str(own)) if own == text)
    }

    /// The value of a key of this map.
    pub fn get(&self, key: &str) -> Option<&Node> {
        let Content::Map(pairs) = &self.content else { return None };
        pairs.iter().find(|(name, _)| name.is_text(key))?.1.as_ref()
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Option<Node>> {
        let Content::Map(pairs) = &mut self.content else { return None };
        pairs.iter_mut().find(|(name, _)| name.is_text(key)).map(|(_, value)| value)
    }
}
