//! Parser for the selector language.
//!
//! Supported input (a subset of what the reference engine accepts):
//!
//! ```text
//! selector   := engine | css-list
//! engine     := "css=" css-list | "text=" text-value
//! css-list   := complex ("," complex)*
//! complex    := compound (combinator compound)*
//! combinator := ">" | WS
//! compound   := tag? condition*
//! tag        := ident | "*"
//! condition  := "#" ident | "." ident | "[" attr "]"
//! attr       := ident (op value)?
//! op         := "=" | "^=" | "$=" | "*=" | "~="
//! text-value := '"' chars '"' | "'" chars "'" | chars
//! ```
//!
//! Anything outside this grammar produces a [`SelectorError`] instead of
//! being silently ignored.

use std::fmt;

use crate::dom::is_ascii_whitespace;

/// Comparison operator of an attribute condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrOp {
    /// `[attr]` - presence only.
    Exists,
    /// `[attr=value]` - exact match.
    Eq,
    /// `[attr^=value]` - prefix.
    StartsWith,
    /// `[attr$=value]` - suffix.
    EndsWith,
    /// `[attr*=value]` - substring.
    Contains,
    /// `[attr~=value]` - matches one white-space separated word.
    WordMatch,
}

impl AttrOp {
    /// The source representation of the operator, e.g. `"^="`.
    pub fn as_str(self) -> &'static str {
        match self {
            AttrOp::Exists => "",
            AttrOp::Eq => "=",
            AttrOp::StartsWith => "^=",
            AttrOp::EndsWith => "$=",
            AttrOp::Contains => "*=",
            AttrOp::WordMatch => "~=",
        }
    }
}

/// A single condition inside a compound selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    /// `#id`
    Id(String),
    /// `.class`
    Class(String),
    /// `[name op value]`
    Attr {
        name: String,
        op: AttrOp,
        value: String,
    },
}

/// A compound selector: an optional tag plus zero or more conditions.
///
/// `tag == None` means "any element" (written `*` or implied when the
/// compound starts with `#`/`.`/`[`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compound {
    pub tag: Option<String>,
    pub conditions: Vec<Condition>,
}

impl Compound {
    /// An "any element" compound.
    pub fn any() -> Self {
        Compound {
            tag: None,
            conditions: Vec::new(),
        }
    }
}

/// How two compounds of a complex selector are related.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    /// `a b` - descendant.
    Descendant,
    /// `a > b` - direct child.
    Child,
}

impl Combinator {
    /// The source representation of the combinator.
    pub fn as_str(self) -> &'static str {
        match self {
            Combinator::Descendant => " ",
            Combinator::Child => ">",
        }
    }
}

/// One part of a selector: a CSS complex selector or a `text=` engine query.
///
/// A selector list (`a, b`) expands to several parts; a part that is itself a
/// comma list becomes several [`SelectorPart::Css`] entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPart {
    /// A CSS complex selector.
    Css(ComplexSelector),
    /// `text=value` (substring) or `text="value"` (exact).
    Text {
        /// `true` when the value was quoted (`text="exact"`).
        exact: bool,
        /// The (already unquoted) value.
        value: String,
    },
}

/// A complex selector: `compounds[0] combinators[0] compounds[1] ...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComplexSelector {
    /// At least one compound.
    pub compounds: Vec<Compound>,
    /// `combinators.len() == compounds.len() - 1`.
    pub combinators: Vec<Combinator>,
}

impl ComplexSelector {
    /// A single-compound selector.
    pub fn simple(compound: Compound) -> Self {
        ComplexSelector {
            compounds: vec![compound],
            combinators: Vec::new(),
        }
    }

    /// Source-like rendering, used by the doctests and error messages.
    pub fn to_source(&self) -> String {
        let mut out = String::new();
        for (index, compound) in self.compounds.iter().enumerate() {
            if index > 0 {
                out.push_str(self.combinators[index - 1].as_str());
            }
            out.push_str(&compound_to_source(compound));
        }
        out
    }
}

fn compound_to_source(compound: &Compound) -> String {
    let mut out = String::new();
    match &compound.tag {
        Some(tag) => out.push_str(tag),
        None => out.push('*'),
    }
    for condition in &compound.conditions {
        match condition {
            Condition::Id(id) => {
                out.push('#');
                out.push_str(id);
            }
            Condition::Class(class) => {
                out.push('.');
                out.push_str(class);
            }
            Condition::Attr { name, op, value } => {
                out.push('[');
                out.push_str(name);
                out.push_str(op.as_str());
                out.push_str(value);
                out.push(']');
            }
        }
    }
    out
}

/// Result of [`parse_selector`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedSelector {
    /// One or more parts. Empty input never parses, so this is never empty.
    pub parts: Vec<SelectorPart>,
}

impl ParsedSelector {
    /// Source-like rendering of every part, joined by `", "`.
    pub fn to_source(&self) -> String {
        self.parts
            .iter()
            .map(part_to_source)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn part_to_source(part: &SelectorPart) -> String {
    match part {
        SelectorPart::Css(complex) => complex.to_source(),
        SelectorPart::Text { exact, value } => {
            if *exact {
                format!("text=\"{}\"", value)
            } else {
                format!("text={}", value)
            }
        }
    }
}

/// Error produced when a selector cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorError {
    /// Input was empty or white space only.
    Empty,
    /// A specific character was not expected here.
    UnexpectedChar {
        /// Zero-based offset of the offending character.
        position: usize,
        /// The character, if any (none when the input ended).
        found: Option<char>,
        /// What the parser wanted to see.
        expected: &'static str,
    },
    /// A quoted value was never closed.
    UnterminatedString,
    /// A sibling combinator (`+`, `~`) or any other unsupported syntax.
    Unsupported {
        /// The offending character.
        symbol: char,
        /// Zero-based offset of the character.
        position: usize,
        /// What this subset does support.
        expected: &'static str,
    },
    /// Characters left after a complete selector.
    TrailingGarbage {
        /// Zero-based offset where the leftovers start.
        position: usize,
    },
    /// `[attr` was never closed with `]`.
    UnterminatedAttr {
        /// Offset of the opening `[`.
        position: usize,
    },
    /// An unquoted attribute value was empty.
    EmptyAttrValue,
    /// An attribute operator that is not part of this subset.
    UnsupportedAttrOperator {
        /// The operator source text, e.g. `"|="`.
        operator: &'static str,
    },
    /// `text=` without a value.
    EmptyTextValue,
    /// A selector engine prefix that this implementation does not know.
    UnknownEngine {
        /// The engine name, e.g. `xpath`.
        name: String,
    },
}

impl fmt::Display for SelectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SelectorError::Empty => write!(f, "empty selector"),
            SelectorError::UnexpectedChar {
                position,
                found,
                expected,
            } => match found {
                Some(ch) => write!(
                    f,
                    "unexpected character '{}' at position {}: expected {}",
                    ch, position, expected
                ),
                None => write!(f, "unexpected end of input at position {}: expected {}", position, expected),
            },
            SelectorError::UnterminatedString => write!(f, "unterminated quoted string"),
            SelectorError::Unsupported {
                symbol,
                position,
                expected,
            } => write!(
                f,
                "unsupported '{}' at position {}: this subset supports {}",
                symbol, position, expected
            ),
            SelectorError::TrailingGarbage { position } => {
                write!(f, "trailing characters at position {}", position)
            }
            SelectorError::UnterminatedAttr { position } => {
                write!(f, "unterminated attribute selector at position {}", position)
            }
            SelectorError::EmptyAttrValue => write!(f, "empty attribute value"),
            SelectorError::UnsupportedAttrOperator { operator } => {
                write!(f, "attribute operator '{}' is not supported by this subset", operator)
            }
            SelectorError::EmptyTextValue => write!(f, "text= selector without a value"),
            SelectorError::UnknownEngine { name } => {
                write!(f, "unknown selector engine '{}='", name)
            }
        }
    }
}

impl std::error::Error for SelectorError {}

/// Parses a selector string into its parts.
///
/// ```
/// use luna_selector::parser::{parse_selector, SelectorPart};
///
/// let parsed = parse_selector("css=div.foo > p, span").unwrap();
/// assert_eq!(parsed.parts.len(), 2);
/// assert!(matches!(parsed.parts[0], SelectorPart::Css(_)));
///
/// let parsed = parse_selector("text=\"Hi\"").unwrap();
/// assert_eq!(
///     parsed.parts,
///     vec![SelectorPart::Text { exact: true, value: "Hi".to_string() }],
/// );
/// ```
///
/// One selector string carries either a `css=` list or a single `text=` value;
/// the two engines cannot be mixed inside one comma-separated string.
pub fn parse_selector(input: &str) -> Result<ParsedSelector, SelectorError> {
    let mut parser = Parser::new(input);
    parser.parse()
}

/// Parses a plain CSS selector list (without the `css=` prefix).
pub fn parse_css(input: &str) -> Result<Vec<ComplexSelector>, SelectorError> {
    let mut parser = Parser::new(input);
    let list = parser.parse_css_list()?;
    parser.expect_end()?;
    Ok(list)
}

/// Parses a `text=` value, returning `(exact, value)`.
pub fn parse_text_engine(input: &str) -> Result<(bool, String), SelectorError> {
    let mut parser = Parser::new(input);
    let parsed = parser.parse_text_value()?;
    parser.expect_end()?;
    Ok(parsed)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Parser {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn parse(&mut self) -> Result<ParsedSelector, SelectorError> {
        self.skip_ws();
        if self.eof() {
            return Err(SelectorError::Empty);
        }
        if let Some((name, offset)) = self.peek_engine_prefix() {
            self.pos = offset;
            return match name.as_str() {
                "css" => {
                    let list = self.parse_css_list()?;
                    self.expect_end()?;
                    Ok(ParsedSelector {
                        parts: list.into_iter().map(SelectorPart::Css).collect(),
                    })
                }
                "text" => {
                    let (exact, value) = self.parse_text_value()?;
                    self.expect_end()?;
                    Ok(ParsedSelector {
                        parts: vec![SelectorPart::Text { exact, value }],
                    })
                }
                other => Err(SelectorError::UnknownEngine {
                    name: other.to_string(),
                }),
            };
        }
        let list = self.parse_css_list()?;
        self.expect_end()?;
        Ok(ParsedSelector {
            parts: list.into_iter().map(SelectorPart::Css).collect(),
        })
    }

    /// Detects a leading `name=` engine prefix.
    ///
    /// Returns the engine name and the offset just past the `=`. Only a
    /// syntactic prefix (`letters/digits/-/_` followed directly by `=` at the
    /// very beginning of the input) counts, so CSS such as `[href=x]` is not
    /// mistaken for an engine.
    fn peek_engine_prefix(&self) -> Option<(String, usize)> {
        let mut offset = 0;
        while offset < self.chars.len() && is_ident_char(self.chars[offset]) {
            offset += 1;
        }
        if offset == 0 || offset >= self.chars.len() || self.chars[offset] != '=' {
            return None;
        }
        let name: String = self.chars[..offset].iter().collect();
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }
        Some((name, offset + 1))
    }

    fn expect_end(&mut self) -> Result<(), SelectorError> {
        if !self.eof() {
            return Err(SelectorError::TrailingGarbage { position: self.pos });
        }
        Ok(())
    }

    fn eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    fn skip_ws(&mut self) -> bool {
        let start = self.pos;
        while matches!(self.peek(), Some(ch) if is_ascii_whitespace(ch)) {
            self.pos += 1;
        }
        self.pos != start
    }

    fn parse_css_list(&mut self) -> Result<Vec<ComplexSelector>, SelectorError> {
        let mut list = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(',') {
                return Err(SelectorError::UnexpectedChar {
                    position: self.pos,
                    found: Some(','),
                    expected: "a compound selector",
                });
            }
            list.push(self.parse_complex()?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                _ => break,
            }
        }
        if list.is_empty() {
            return Err(SelectorError::Empty);
        }
        Ok(list)
    }

    fn parse_complex(&mut self) -> Result<ComplexSelector, SelectorError> {
        let mut compounds = Vec::new();
        let mut combinators = Vec::new();
        self.skip_ws();
        compounds.push(self.parse_compound()?);
        loop {
            let save = self.pos;
            let saw_ws = self.skip_ws();
            if self.eof() || self.peek() == Some(',') {
                self.pos = save;
                break;
            }
            let combinator = match self.peek() {
                Some('>') => {
                    self.pos += 1;
                    Combinator::Child
                }
                Some('+') | Some('~') => {
                    return Err(SelectorError::Unsupported {
                        symbol: self.peek().unwrap_or(' '),
                        position: self.pos,
                        expected: "descendant (space) and child ('>') combinators only",
                    });
                }
                Some(_) if saw_ws => Combinator::Descendant,
                _ => {
                    self.pos = save;
                    break;
                }
            };
            self.skip_ws();
            combinators.push(combinator);
            compounds.push(self.parse_compound()?);
        }
        Ok(ComplexSelector {
            compounds,
            combinators,
        })
    }

    fn parse_compound(&mut self) -> Result<Compound, SelectorError> {
        let mut compound = Compound::any();
        let mut matched_any = false;

        match self.peek() {
            Some('*') => {
                self.pos += 1;
                matched_any = true;
            }
            Some(ch) if is_ident_start(ch) => {
                compound.tag = Some(self.parse_ident()?);
                matched_any = true;
            }
            _ => {}
        }

        loop {
            match self.peek() {
                Some('#') => {
                    self.pos += 1;
                    let id = self.parse_ident()?;
                    compound.conditions.push(Condition::Id(id));
                    matched_any = true;
                }
                Some('.') => {
                    self.pos += 1;
                    let class = self.parse_ident()?;
                    compound.conditions.push(Condition::Class(class));
                    matched_any = true;
                }
                Some('[') => {
                    let attr = self.parse_attr()?;
                    compound.conditions.push(attr);
                    matched_any = true;
                }
                _ => break,
            }
        }

        if !matched_any {
            return Err(SelectorError::UnexpectedChar {
                position: self.pos,
                found: self.peek(),
                expected: "a tag name, '*', '#id', '.class' or '[attr]'",
            });
        }
        Ok(compound)
    }

    fn parse_ident(&mut self) -> Result<String, SelectorError> {
        let start = self.pos;
        while matches!(self.peek(), Some(ch) if is_ident_char(ch)) {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(SelectorError::UnexpectedChar {
                position: self.pos,
                found: self.peek(),
                expected: "an identifier",
            });
        }
        Ok(self.chars[start..self.pos].iter().collect())
    }

    fn parse_attr(&mut self) -> Result<Condition, SelectorError> {
        let open = self.pos;
        self.pos += 1; // consume '['
        self.skip_ws();
        let name = self.parse_ident()?;
        self.skip_ws();

        let op = match self.peek() {
            Some(']') => {
                self.pos += 1;
                return Ok(Condition::Attr {
                    name,
                    op: AttrOp::Exists,
                    value: String::new(),
                });
            }
            Some('=') => {
                self.pos += 1;
                AttrOp::Eq
            }
            Some('^') if self.peek_at(1) == Some('=') => {
                self.pos += 2;
                AttrOp::StartsWith
            }
            Some('$') if self.peek_at(1) == Some('=') => {
                self.pos += 2;
                AttrOp::EndsWith
            }
            Some('*') if self.peek_at(1) == Some('=') => {
                self.pos += 2;
                AttrOp::Contains
            }
            Some('~') if self.peek_at(1) == Some('=') => {
                self.pos += 2;
                AttrOp::WordMatch
            }
            Some('|') if self.peek_at(1) == Some('=') => {
                // `[lang|=en]` (namespace-aware match) is outside this subset.
                return Err(SelectorError::UnsupportedAttrOperator { operator: "|=" });
            }
            _ => {
                return Err(SelectorError::UnexpectedChar {
                    position: self.pos,
                    found: self.peek(),
                    expected: "an attribute operator or ']'",
                })
            }
        };

        self.skip_ws();
        let value = self.parse_attr_value()?;
        self.skip_ws();
        match self.peek() {
            Some(']') => {
                self.pos += 1;
            }
            _ => {
                return Err(SelectorError::UnterminatedAttr { position: open });
            }
        }
        Ok(Condition::Attr { name, op, value })
    }

    fn parse_attr_value(&mut self) -> Result<String, SelectorError> {
        match self.peek() {
            Some(quote @ '"') | Some(quote @ '\'') => {
                self.pos += 1;
                let mut out = String::new();
                loop {
                    match self.bump() {
                        Some(ch) if ch == quote => break,
                        Some(ch) => out.push(ch),
                        None => return Err(SelectorError::UnterminatedString),
                    }
                }
                // An empty quoted value is valid CSS: `[attr=""]`.
                Ok(out)
            }
            Some(_) => {
                let start = self.pos;
                while matches!(self.peek(), Some(ch) if !is_ascii_whitespace(ch) && ch != ']') {
                    self.pos += 1;
                }
                if self.pos == start {
                    return Err(SelectorError::EmptyAttrValue);
                }
                Ok(self.chars[start..self.pos].iter().collect())
            }
            None => Err(SelectorError::UnexpectedChar {
                position: self.pos,
                found: None,
                expected: "an attribute value",
            }),
        }
    }

    /// Parses the value of `text=`: quoted (exact) or bare (substring).
    fn parse_text_value(&mut self) -> Result<(bool, String), SelectorError> {
        self.skip_ws();
        if let Some(quote @ '"') | Some(quote @ '\'') = self.peek() {
            self.pos += 1;
            let mut out = String::new();
            loop {
                match self.bump() {
                    Some(ch) if ch == quote => break,
                    Some(ch) => out.push(ch),
                    None => return Err(SelectorError::UnterminatedString),
                }
            }
            let out = normalize_selector_ws(&out);
            if out.is_empty() {
                return Err(SelectorError::EmptyTextValue);
            }
            return Ok((true, out));
        }
        // A bare value runs to the end of the selector and is trimmed, so
        // `text= Hello  World ` behaves like `text=Hello World`.
        let start = self.pos;
        while !self.eof() {
            self.pos += 1;
        }
        let value = normalize_selector_ws(&self.chars[start..].iter().collect::<String>());
        if value.is_empty() {
            return Err(SelectorError::EmptyTextValue);
        }
        Ok((false, value))
    }
}

/// Trims the input and collapses inner white-space runs to single spaces so
/// that `text=a  b` and `text=a b` behave identically.
fn normalize_selector_ws(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if crate::dom::is_ascii_whitespace(ch) {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

fn is_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_' || ch == '-' || !ch.is_ascii()
}

fn is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || !ch.is_ascii()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn css(input: &str) -> Result<ParsedSelector, SelectorError> {
        parse_selector(input)
    }

    #[test]
    fn parses_tag_id_class_and_compound() {
        let parsed = css("div#main.foo[data-x=1]").unwrap();
        let part = &parsed.parts[0];
        let complex = match part {
            SelectorPart::Css(complex) => complex,
            other => panic!("unexpected part: {:?}", other),
        };
        assert_eq!(complex.compounds.len(), 1);
        assert_eq!(complex.compounds[0].tag.as_deref(), Some("div"));
        assert_eq!(
            complex.compounds[0].conditions,
            vec![
                Condition::Id("main".to_string()),
                Condition::Class("foo".to_string()),
                Condition::Attr {
                    name: "data-x".to_string(),
                    op: AttrOp::Eq,
                    value: "1".to_string(),
                },
            ]
        );
        assert!(complex.combinators.is_empty());
    }

    #[test]
    fn parses_child_and_descendant_combinators() {
        let parsed = css("ul > li a").unwrap();
        let complex = match &parsed.parts[0] {
            SelectorPart::Css(complex) => complex,
            other => panic!("unexpected part: {:?}", other),
        };
        assert_eq!(complex.compounds.len(), 3);
        assert_eq!(
            complex.combinators,
            vec![Combinator::Child, Combinator::Descendant]
        );
    }

    #[test]
    fn parses_css_engine_prefix_and_list() {
        let parsed = css("css=a, b").unwrap();
        assert_eq!(parsed.parts.len(), 2);
        assert_eq!(parsed.to_source(), "a, b");
    }

    #[test]
    fn parses_text_engine_bare_and_quoted() {
        let parsed = parse_selector("text=Hello World").unwrap();
        assert_eq!(
            parsed.parts,
            vec![SelectorPart::Text {
                exact: false,
                value: "Hello World".to_string(),
            }]
        );
        let parsed = parse_selector("text=\"Hello World\"").unwrap();
        assert_eq!(
            parsed.parts,
            vec![SelectorPart::Text {
                exact: true,
                value: "Hello World".to_string(),
            }]
        );
    }

    #[test]
    fn parses_quoted_attribute_values() {
        let parsed = css("[title=\"a b\"] , [title='c'] , [title=d]").unwrap();
        assert_eq!(parsed.parts.len(), 3);
    }

    #[test]
    fn rejects_broken_input() {
        assert_eq!(parse_selector(""), Err(SelectorError::Empty));
        assert!(matches!(
            parse_selector("   "),
            Err(SelectorError::Empty)
        ));
        assert!(parse_selector(">").is_err());
        assert!(parse_selector("div,,span").is_err());
        assert!(parse_selector("div,").is_err());
        assert!(parse_selector("[attr").is_err());
        assert!(parse_selector("[attr=]").is_err());
        assert!(parse_selector("#").is_err());
        assert!(parse_selector(".").is_err());
        assert!(parse_selector("div + p").is_err());
        assert!(parse_selector("div ~ p").is_err());
        assert!(parse_selector("text=").is_err());
        assert!(parse_selector("text=\"unterminated").is_err());
        assert!(parse_selector("xpath=//div").is_err());
        assert!(parse_selector("div!extra").is_err());
        assert!(parse_selector("text=\"a\" trailing").is_err());
    }
}
