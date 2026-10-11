//! A minimal, self-contained DOM used by the selector engine.
//!
//! The tree lives in a flat arena (`Vec<Node>`) and every node is addressed by
//! a [`NodeId`]. This keeps the API free of `Rc<RefCell<..>>` while still
//! allowing cheap parent lookups (needed by the descendant / child
//! combinators of the matcher).
//!
//! Only what a selector engine needs is modelled: elements (tag + attributes),
//! text nodes and the parent/children relationships between them.

use std::fmt;

/// Handle of a node inside a [`Document`].
pub type NodeId = usize;

/// Kind of a [`Node`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    /// An element such as `div`.
    Element,
    /// A text node.
    Text,
}

/// An element: a tag name (always stored lower-cased) and an attribute list.
///
/// Duplicate attributes are not de-duplicated; lookup returns the first match,
/// which mirrors how a browser serialises a parsed document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Lower-cased tag name, e.g. `"div"`.
    pub tag: String,
    /// `(name, value)` pairs. Names are stored lower-cased.
    pub attrs: Vec<(String, String)>,
}

impl Element {
    /// Creates an element with the given tag name and no attributes.
    pub fn new(tag: impl Into<String>) -> Self {
        Element {
            tag: tag.into().to_ascii_lowercase(),
            attrs: Vec::new(),
        }
    }

    /// Value of `name`, or `None` when the attribute is absent.
    pub fn attr(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.attrs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Returns `true` when the attribute is present (even with an empty value).
    pub fn has_attr(&self, name: &str) -> bool {
        self.attr(name).is_some()
    }

    /// Inserts or replaces `name`.
    pub fn set_attr(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into().to_ascii_lowercase();
        if let Some(slot) = self.attrs.iter_mut().find(|(key, _)| *key == name) {
            slot.1 = value.into();
        } else {
            self.attrs.push((name, value.into()));
        }
    }

    /// Value of the `id` attribute.
    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    /// `class` attribute membership test (`[class~=value]` semantics).
    pub fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .map(|classes| classes.split_ascii_whitespace().any(|token| token == class))
            .unwrap_or(false)
    }
}

/// A node of the tree: either an element or a text string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Parent element, or `None` for a root.
    pub parent: Option<NodeId>,
    /// Child nodes, in document order.
    pub children: Vec<NodeId>,
    /// Payload.
    pub data: NodeData,
}

/// Payload of a [`Node`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeData {
    /// Element payload.
    Element(Element),
    /// Text payload.
    Text(String),
}

impl Node {
    /// Kind of this node.
    pub fn ty(&self) -> NodeType {
        match self.data {
            NodeData::Element(_) => NodeType::Element,
            NodeData::Text(_) => NodeType::Text,
        }
    }

    /// Element payload, or `None` for text nodes.
    pub fn element(&self) -> Option<&Element> {
        match &self.data {
            NodeData::Element(element) => Some(element),
            NodeData::Text(_) => None,
        }
    }

    /// Text payload, or `None` for elements.
    pub fn text(&self) -> Option<&str> {
        match &self.data {
            NodeData::Text(text) => Some(text),
            NodeData::Element(_) => None,
        }
    }
}

/// Error returned by the DOM builder helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomError {
    /// No node with this id exists in the document.
    NoSuchNode(NodeId),
    /// The referenced node is not an element (it is text).
    NotAnElement(NodeId),
}

impl fmt::Display for DomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomError::NoSuchNode(id) => write!(f, "no such node: {}", id),
            DomError::NotAnElement(id) => write!(f, "node {} is not an element", id),
        }
    }
}

impl std::error::Error for DomError {}

/// A minimal document: a flat arena plus parent/children links.
#[derive(Debug, Clone)]
pub struct Document {
    nodes: Vec<Node>,
}

impl Default for Document {
    fn default() -> Self {
        Document::new()
    }
}

impl Document {
    /// Creates an empty document.
    pub fn new() -> Self {
        Document { nodes: Vec::new() }
    }

    /// Number of nodes (elements and text) in the document.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` when the document has no nodes at all.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Appends an element below `parent`.
    ///
    /// `parent` is `None` when appending a new root. Returns the id of the new
    /// node, or a [`DomError`] when `parent` does not exist or is text.
    pub fn element(
        &mut self,
        parent: Option<NodeId>,
        tag: &str,
        attrs: &[(&str, &str)],
    ) -> Result<NodeId, DomError> {
        self.check_parent(parent)?;
        let mut element = Element::new(tag);
        for (name, value) in attrs {
            element.set_attr(*name, *value);
        }
        let id = self.nodes.len();
        self.nodes.push(Node {
            parent,
            children: Vec::new(),
            data: NodeData::Element(element),
        });
        if let Some(parent) = parent {
            self.nodes[parent].children.push(id);
        }
        Ok(id)
    }

    /// Appends a text node below `parent`.
    pub fn text_node(&mut self, parent: NodeId, text: &str) -> Result<NodeId, DomError> {
        self.check_parent(Some(parent))?;
        let id = self.nodes.len();
        self.nodes.push(Node {
            parent: Some(parent),
            children: Vec::new(),
            data: NodeData::Text(text.to_string()),
        });
        self.nodes[parent].children.push(id);
        Ok(id)
    }

    /// Sets (or inserts) an attribute on an element node.
    pub fn set_attr(&mut self, id: NodeId, name: &str, value: &str) -> Result<(), DomError> {
        self.element_mut(id)?.set_attr(name, value);
        Ok(())
    }

    /// Node with the given id, or `None`.
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// Element payload of `id`, or `None` when it is a text node / unknown.
    ///
    /// (Named `element_at` so it cannot clash with the builder method
    /// `Document::element`.)
    pub fn element_at(&self, id: NodeId) -> Option<&Element> {
        self.get(id).and_then(Node::element)
    }

    /// Mutable element payload of `id`, or `None`.
    pub fn element_mut(&mut self, id: NodeId) -> Result<&mut Element, DomError> {
        match self.nodes.get_mut(id) {
            Some(node) => match node.data {
                NodeData::Element(ref mut element) => Ok(element),
                NodeData::Text(_) => Err(DomError::NotAnElement(id)),
            },
            None => Err(DomError::NoSuchNode(id)),
        }
    }

    /// Nearest ancestor *element* of `id` (skips nothing: parents are always
    /// elements in this model, but the `Option` documents that intent).
    pub fn parent_element(&self, id: NodeId) -> Option<NodeId> {
        let parent = self.get(id)?.parent?;
        match self.get(parent)?.ty() {
            NodeType::Element => Some(parent),
            NodeType::Text => None,
        }
    }

    /// First element root of the document, if any.
    pub fn root(&self) -> Option<NodeId> {
        self.nodes
            .iter()
            .position(|node| node.parent.is_none() && node.ty() == NodeType::Element)
    }

    /// All node ids in document order (pre-order walk over every root).
    pub fn document_order(&self) -> Vec<NodeId> {
        let mut out = Vec::with_capacity(self.nodes.len());
        for id in 0..self.nodes.len() {
            if self.nodes[id].parent.is_none() {
                self.walk_from(id, &mut out);
            }
        }
        out
    }

    /// All element ids in document order.
    pub fn elements_in_document_order(&self) -> Vec<NodeId> {
        self.document_order()
            .into_iter()
            .filter(|id| self.get(*id).map(Node::ty) == Some(NodeType::Element))
            .collect()
    }

    /// `id` followed by all of its descendants, in document order.
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        if self.get(id).is_some() {
            self.walk_from(id, &mut out);
        }
        out
    }

    /// Normalised text content of the subtree rooted at `id`.
    ///
    /// Text is concatenated in document order and then run through
    /// [`normalize_whitespace`] (trim + collapse), which is the same
    /// normalisation the reference engine applies before text matching.
    pub fn text_of(&self, id: NodeId) -> Option<String> {
        self.get(id)?;
        let mut raw = String::new();
        for node in self.descendants(id) {
            if let Some(text) = self.get(node).and_then(Node::text) {
                raw.push_str(text);
            }
        }
        Some(normalize_whitespace(&raw))
    }

    fn walk_from(&self, id: NodeId, out: &mut Vec<NodeId>) {
        out.push(id);
        let children = self.nodes[id].children.clone();
        for child in children {
            self.walk_from(child, out);
        }
    }

    fn check_parent(&self, parent: Option<NodeId>) -> Result<(), DomError> {
        match parent {
            Some(id) => match self.get(id) {
                Some(node) if node.ty() == NodeType::Element => Ok(()),
                Some(_) => Err(DomError::NotAnElement(id)),
                None => Err(DomError::NoSuchNode(id)),
            },
            None => Ok(()),
        }
    }
}

/// Collapses every run of ASCII white space into a single `U+0020` and trims
/// both ends. Matches the "normalizeWhiteSpace" behaviour the reference
/// engine documents for its text selector.
pub fn normalize_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if is_ascii_whitespace(ch) {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

/// ASCII white space, as used by HTML for the `class` attribute and text.
pub(crate) fn is_ascii_whitespace(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}
