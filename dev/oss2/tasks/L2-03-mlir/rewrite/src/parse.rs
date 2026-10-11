//! Lexer + recursive-descent parser for the textual form.
//!
//! Grammar (simplified subset of the MLIR textual format):
//!
//! ```text
//! module  := "builtin" "." "module" "{" op* "}"
//! op      := results? name (( attrs )? regions? ftype?)?        // generic
//! op      := results? name <dialect-specific tail>              // custom
//! results := value-ref ("," value-ref)* "=" ?
//! name    := bare-dotted-ident | quoted-string                   // quoted => generic
//! regions := "(" "{" block "}" ... ")"  |  "{" block "}"          // via ParseCtx
//! ftype   := ":" "(" type,* ")" "->" (type | "(" type,* ")" | "()")
//! ```
//!
//! Newlines are insignificant; ops are delimited by grammar alone (an
//! operand list runs until the first token that cannot continue it).
//!
//! Value identity follows *textual encounter order*: the Nth value defined
//! in the text gets id N-... (ids are handed out by the arena in encounter
//! order). The printer numbers values in exactly the same order, so
//! `print(parse(s)) == s` for printer-produced text.
//!
//! Nesting of regions and of attributes is bounded ([`MAX_REGION_DEPTH`],
//! [`MAX_ATTR_DEPTH`]) so recursive-descent cannot overflow the stack on
//! hostile input.

use crate::dialect::DialectRegistry;
use crate::ir::{Attribute, BlockId, Ir, MAX_REGION_DEPTH, OpId, RegionKind, Type, Value, ValueId, ROOT_OP_NAME};
use std::collections::{BTreeMap, HashMap};
use std::fmt;

/// Maximum attribute-value nesting depth (independent safety bound).
pub const MAX_ATTR_DEPTH: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// bare word, dots allowed inside: `toycalc.add`, `i64`, `eq`
    Ident(String),
    /// `%0`, `%arg0`
    ValueRef(String),
    /// `@name`
    SymbolRef(String),
    /// `^name`
    BlockRef(String),
    Int(i64),
    Float(f64),
    /// "string literal" (escapes already decoded)
    Str(String),
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Equal,
    Arrow,
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
}

#[derive(Debug)]
pub struct ParseError {
    pub line: u32,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: error: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.' || c == '$'
}

fn is_value_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$' || c == '.'
}

fn lex(text: &str) -> Result<Vec<Token>, ParseError> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut line = 1u32;
    let mut toks = Vec::new();

    let push = |tok: Tok, ln: u32, toks: &mut Vec<Token>| {
        toks.push(Token { tok, line: ln });
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // comments
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start_line = line;
            i += 2;
            let mut closed = false;
            while i + 1 < chars.len() {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    closed = true;
                    break;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            if !closed {
                return Err(ParseError {
                    line: start_line,
                    message: "unterminated block comment".into(),
                });
            }
            i += 2;
            continue;
        }

        let start = i;
        match c {
            '(' => {
                push(Tok::LParen, line, &mut toks);
                i += 1;
            }
            ')' => {
                push(Tok::RParen, line, &mut toks);
                i += 1;
            }
            '{' => {
                push(Tok::LBrace, line, &mut toks);
                i += 1;
            }
            '}' => {
                push(Tok::RBrace, line, &mut toks);
                i += 1;
            }
            '[' => {
                push(Tok::LBracket, line, &mut toks);
                i += 1;
            }
            ']' => {
                push(Tok::RBracket, line, &mut toks);
                i += 1;
            }
            ',' => {
                push(Tok::Comma, line, &mut toks);
                i += 1;
            }
            ':' => {
                push(Tok::Colon, line, &mut toks);
                i += 1;
            }
            '=' => {
                push(Tok::Equal, line, &mut toks);
                i += 1;
            }
            '-' => {
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    push(Tok::Arrow, line, &mut toks);
                    i += 2;
                } else if i + 1 < chars.len() && chars[i + 1].is_ascii_digit() {
                    i = lex_number(&chars, i, line, &mut toks)?;
                } else {
                    return Err(ParseError {
                        line,
                        message: "unexpected '-' (expected '->' or a number)".into(),
                    });
                }
            }
            '%' | '@' | '^' => {
                let sigil = c;
                i += 1;
                let j = i;
                while i < chars.len() && is_value_name_char(chars[i]) {
                    i += 1;
                }
                if i == j {
                    return Err(ParseError {
                        line,
                        message: format!("'{}' must be followed by a name", sigil),
                    });
                }
                let name: String = chars[j..i].iter().collect();
                let tok = match sigil {
                    '%' => Tok::ValueRef(name),
                    '@' => Tok::SymbolRef(name),
                    _ => Tok::BlockRef(name),
                };
                push(tok, line, &mut toks);
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let ch = chars[i];
                    if ch == '"' {
                        closed = true;
                        i += 1;
                        break;
                    }
                    if ch == '\\' && i + 1 < chars.len() {
                        let esc = chars[i + 1];
                        match esc {
                            '"' => s.push('"'),
                            '\\' => s.push('\\'),
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            other => {
                                return Err(ParseError {
                                    line,
                                    message: format!("unknown string escape '\\{}'", other),
                                });
                            }
                        }
                        i += 2;
                        continue;
                    }
                    s.push(ch);
                    i += 1;
                }
                if !closed {
                    return Err(ParseError {
                        line,
                        message: "unterminated string literal".into(),
                    });
                }
                push(Tok::Str(s), line, &mut toks);
            }
            c if c.is_ascii_digit() => {
                i = lex_number(&chars, i, line, &mut toks)?;
            }
            c if c.is_alphabetic() || c == '_' => {
                let j = i;
                while i < chars.len() && is_ident_char(chars[i]) {
                    i += 1;
                }
                let ident: String = chars[j..i].iter().collect();
                push(Tok::Ident(ident), line, &mut toks);
            }
            _ => {
                return Err(ParseError {
                    line,
                    message: format!("unexpected character '{}'", c),
                });
            }
        }
        let _ = start;
    }

    toks.push(Token { tok: Tok::Eof, line });
    Ok(toks)
}

/// Lex an integer or float starting at `i`; returns the new index.
fn lex_number(chars: &[char], i: usize, line: u32, toks: &mut Vec<Token>) -> Result<usize, ParseError> {
    let mut j = i;
    if chars[j] == '-' {
        j += 1;
    }
    while j < chars.len() && chars[j].is_ascii_digit() {
        j += 1;
    }
    let mut is_float = false;
    // fractional part: '.' followed by a digit (so `x.0` stays an ident)
    if j + 1 < chars.len() && chars[j] == '.' && chars[j + 1].is_ascii_digit() {
        is_float = true;
        j += 1;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
    }
    let text: String = chars[i..j].iter().collect();
    if is_float {
        match text.parse::<f64>() {
            Ok(v) => toks.push(Token {
                tok: Tok::Float(v),
                line,
            }),
            Err(_) => {
                return Err(ParseError {
                    line,
                    message: format!("invalid number '{}'", text),
                })
            }
        }
    } else {
        match text.parse::<i64>() {
            Ok(v) => toks.push(Token {
                tok: Tok::Int(v),
                line,
            }),
            Err(_) => {
                return Err(ParseError {
                    line,
                    message: format!("integer literal out of range: '{}'", text),
                })
            }
        }
    }
    Ok(j)
}

/// Token cursor with one-token lookahead helpers.
pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0 }
    }

    pub fn peek(&self) -> &Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)].tok
    }

    pub fn peek_at(&self, n: usize) -> &Tok {
        let idx = (self.pos + n).min(self.toks.len() - 1);
        &self.toks[idx].tok
    }

    pub fn line(&self) -> u32 {
        self.toks[self.pos.min(self.toks.len() - 1)].line
    }

    pub fn next(&mut self) -> Token {
        let t = self.toks[self.pos.min(self.toks.len() - 1)].clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    pub fn eat(&mut self, t: &Tok) -> bool {
        if self.peek() == t {
            self.next();
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, t: &Tok, what: &str) -> Result<(), ParseError> {
        if self.peek() == t {
            self.next();
            Ok(())
        } else {
            Err(ParseError {
                line: self.line(),
                message: format!("expected {}, found {:?}", what, self.peek()),
            })
        }
    }
}

/// Mutable parse state: the IR under construction plus scoping bookkeeping.
pub struct ParseCtx<'a> {
    pub ir: &'a mut Ir,
    block_stack: Vec<BlockId>,
    defined: HashMap<String, ValueId>,
    pub registry: &'a DialectRegistry,
}

impl<'a> ParseCtx<'a> {
    pub fn current_block(&self) -> BlockId {
        *self.block_stack.last().expect("block stack is empty")
    }

    pub fn push_block(&mut self, block: BlockId) {
        self.block_stack.push(block);
    }

    pub fn pop_block(&mut self) {
        self.block_stack.pop();
    }

    /// Number of nested regions below the module (0 at module level).
    pub fn region_depth(&self) -> usize {
        self.block_stack.len() - 1
    }

    /// True if entering one more region would exceed [`MAX_REGION_DEPTH`].
    pub fn nesting_would_exceed(&self) -> bool {
        self.block_stack.len() >= MAX_REGION_DEPTH
    }

    /// Parse `{` ops `}` into the current block (the block must already be
    /// pushed by the caller).
    pub fn parse_brace_body(&mut self, p: &mut Parser) -> Result<(), String> {
        p.expect(&Tok::LBrace, "'{' to open a region")
            .map_err(|e| e.to_string())?;
        let inner = self.parse_ops_until_rbrace(p);
        if inner.is_ok() {
            p.expect(&Tok::RBrace, "'}' to close a region")
                .map_err(|e| e.to_string())?;
        }
        inner
    }

    pub fn define(&mut self, name: &str, id: ValueId) -> Result<(), String> {
        if self.defined.insert(name.to_string(), id).is_some() {
            return Err(format!("value %{} is defined more than once", name));
        }
        Ok(())
    }

    pub fn lookup(&self, name: &str) -> Result<Value, String> {
        self.defined
            .get(name)
            .map(|id| Value {
                id: *id,
                ty: self.ir.values[*id as usize].ty.clone(),
            })
            .ok_or_else(|| format!("use of undefined value %{}", name))
    }

    pub fn push_current_block_op(&mut self, op: OpId) -> Result<(), String> {
        let block = self.current_block();
        self.ir.push_op(block, op);
        Ok(())
    }

    /// Parse ops until the closing `}` of the current block (not consumed).
    pub fn parse_ops_until_rbrace(&mut self, p: &mut Parser) -> Result<(), String> {
        let registry = self.registry;
        while !matches!(p.peek(), Tok::RBrace) {
            if matches!(p.peek(), Tok::Eof) {
                return Err("unexpected end of file: missing '}'".into());
            }
            parse_op(p, registry, self).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Parse one region (`{` ops `}`) and attach it to `owner`.
    pub fn parse_region(
        &mut self,
        p: &mut Parser,
        owner: OpId,
        kind: RegionKind,
    ) -> Result<crate::ir::RegionId, String> {
        p.expect(&Tok::LBrace, "'{' to open a region")
            .map_err(|e| e.to_string())?;
        if self.nesting_would_exceed() {
            return Err(format!(
                "region nesting depth exceeds the maximum of {}",
                MAX_REGION_DEPTH
            ));
        }
        let region = self.ir.alloc_region(kind);
        self.ir.add_region_to_op(owner, region);
        let block = self.ir.alloc_block();
        self.ir.add_block_to_region(region, block);
        self.push_block(block);
        let inner = self.parse_ops_until_rbrace(p);
        self.pop_block();
        if inner.is_ok() {
            p.expect(&Tok::RBrace, "'}' to close a region")
                .map_err(|e| e.to_string())?;
        }
        inner?;
        Ok(region)
    }
}

/// Entry point: parse a whole module.
pub fn parse_module_text(text: &str, registry: &DialectRegistry) -> Result<Ir, ParseError> {
    let toks = lex(text)?;
    let mut p = Parser::new(toks);
    let mut ir = Ir::new();
    let root_block = ir.root_block();
    {
        let mut ctx = ParseCtx {
            ir: &mut ir,
            block_stack: vec![root_block],
            defined: HashMap::new(),
            registry,
        };
        let line = p.line();
        match p.next().tok {
            Tok::Ident(ref s) if s == ROOT_OP_NAME || s == "module" => {}
            other => {
                return Err(ParseError {
                    line,
                    message: format!("expected 'builtin.module', found {:?}", other),
                })
            }
        }
        p.expect(&Tok::LBrace, "'{' to open the module body")?;
        while !matches!(p.peek(), Tok::RBrace) {
            if matches!(p.peek(), Tok::Eof) {
                return Err(ParseError {
                    line: p.line(),
                    message: "unexpected end of file in module body".into(),
                });
            }
            parse_op(&mut p, registry, &mut ctx)?;
        }
        p.expect(&Tok::RBrace, "'}' to close the module body")?;
        if !matches!(p.peek(), Tok::Eof) {
            return Err(ParseError {
                line: p.line(),
                message: format!("unexpected trailing input after module: {:?}", p.peek()),
            });
        }
    }
    Ok(ir)
}

/// Parse one operation into the current block.
fn parse_op(p: &mut Parser, registry: &DialectRegistry, ctx: &mut ParseCtx) -> Result<(), ParseError> {
    let line = p.line();

    // result names
    let mut result_names: Vec<String> = Vec::new();
    if matches!(p.peek(), Tok::ValueRef(_)) {
        loop {
            if let Tok::ValueRef(name) = p.peek().clone() {
                result_names.push(name);
                p.next();
                if p.eat(&Tok::Comma) {
                    continue;
                }
            }
            break;
        }
        p.expect(
            &Tok::Equal,
            "'=' between the result name(s) and the operation name",
        )
        .map_err(|e| ParseError { line, message: e.message })?;
    }

    // op name (quoted => always generic)
    let (name, quoted) = match p.next().tok {
        Tok::Ident(s) => (s, false),
        Tok::Str(s) => (s, true),
        other => {
            return Err(ParseError {
                line,
                message: format!("expected operation name, found {:?}", other),
            })
        }
    };

    if !quoted {
        match registry.dialect_for_op(&name) {
            Some(dialect) => {
                if let Some(res) = dialect.parse_op(&name, p, ctx) {
                    let op = res.map_err(|message| ParseError { line, message })?;
                    bind_results(p, ctx, op, &result_names)?;
                    return Ok(());
                }
                // registered but no custom syntax -> generic form
            }
            None => {
                return Err(ParseError {
                    line,
                    message: format!(
                        "unknown operation '{}': no dialect registered (write it in the quoted generic form \"{}\" instead)",
                        name, name
                    ),
                });
            }
        }
    }

    let op = parse_generic_op(p, ctx, &name).map_err(|message| ParseError { line, message })?;
    bind_results(p, ctx, op, &result_names)?;
    Ok(())
}

fn bind_results(
    p: &Parser,
    ctx: &mut ParseCtx,
    op: OpId,
    names: &[String],
) -> Result<(), ParseError> {
    if names.is_empty() {
        return Ok(());
    }
    let n_results = ctx.ir.op(op).num_results();
    if names.len() != n_results {
        return Err(ParseError {
            line: p.line(),
            message: format!(
                "operation declares {} result(s) but {} value name(s) were given",
                n_results,
                names.len()
            ),
        });
    }
    for (i, name) in names.iter().enumerate() {
        let v = ctx.ir.op(op).results[i].clone();
        ctx.define(name, v.id)
            .map_err(|message| ParseError {
                line: p.line(),
                message,
            })?;
    }
    Ok(())
}

/// Generic form: `"name"(%a, %b) {attrs} ({regions}) : (ins) -> outs`
fn parse_generic_op(p: &mut Parser, ctx: &mut ParseCtx, name: &str) -> Result<OpId, String> {
    let line = p.line();
    let op = ctx.ir.alloc_op_with_line(name, Some(line));

    // ( operands )
    p.expect(&Tok::LParen, "'(' after the operation name")
        .map_err(|e| e.to_string())?;
    if !p.eat(&Tok::RParen) {
        loop {
            let v = parse_operand(p, ctx)?;
            ctx.ir.op_mut(op).operands.push(v);
            if p.eat(&Tok::Comma) {
                continue;
            }
            p.expect(&Tok::RParen, "')' to close the operand list")
                .map_err(|e| e.to_string())?;
            break;
        }
    }

    // attributes?
    if matches!(p.peek(), Tok::LBrace) && looks_like_attr_dict(p) {
        parse_attr_dict(p, ctx, op)?;
    }

    // regions?
    if matches!(p.peek(), Tok::LParen) {
        p.next(); // '(' of the parenthesized region list
        if !p.eat(&Tok::RParen) {
            loop {
                ctx.parse_region(p, op, RegionKind::Graph)?;
                if p.eat(&Tok::Comma) {
                    continue;
                }
                p.expect(&Tok::RParen, "')' to close the region list")
                    .map_err(|e| e.to_string())?;
                break;
            }
        }
    } else if matches!(p.peek(), Tok::LBrace) {
        ctx.parse_region(p, op, RegionKind::Graph)?;
    }

    // : function type
    if p.eat(&Tok::Colon) {
        let (ins, outs) = parse_function_type(p)?;
        let opd = ctx.ir.op(op);
        if ins.len() != opd.operands.len() {
            return Err(format!(
                "generic op '{}' declares {} operand type(s) but has {} operand(s)",
                name,
                ins.len(),
                opd.operands.len()
            ));
        }
        for (i, t) in ins.iter().enumerate() {
            if *t != opd.operands[i].ty {
                return Err(format!(
                    "operand {} of generic op '{}' has type {} but {} was declared",
                    i, name, opd.operands[i].ty, t
                ));
            }
        }
        for t in outs {
            ctx.ir.add_op_result(op, t);
        }
    }

    ctx.push_current_block_op(op)?;
    Ok(op)
}

fn parse_operand(p: &mut Parser, ctx: &ParseCtx) -> Result<Value, String> {
    match p.next().tok {
        Tok::ValueRef(name) => ctx.lookup(&name),
        other => Err(format!("expected an operand (%value), found {:?}", other)),
    }
}

/// Decide whether a `{` at the cursor opens an attribute dictionary
/// (`{k = v, ...}` / `{flag}` / `{}`) or a region list. The cursor sits ON
/// the `{`, so the interesting tokens are at offsets 1 and 2.
fn looks_like_attr_dict(p: &Parser) -> bool {
    match (p.peek_at(1), p.peek_at(2)) {
        (Tok::RBrace, _) => true,                  // "{}" empty dictionary
        (Tok::Ident(_), Tok::Equal) => true,       // {k = v}
        (Tok::Ident(_), Tok::RBrace) => true,      // {flag} unit attr
        (Tok::Ident(_), Tok::Comma) => true,       // {flag, k = v, ...}
        _ => false,
    }
}

fn parse_attr_dict(p: &mut Parser, ctx: &mut ParseCtx, op: OpId) -> Result<(), String> {
    p.expect(&Tok::LBrace, "'{' to open an attribute dictionary")
        .map_err(|e| e.to_string())?;
    if p.eat(&Tok::RBrace) {
        return Ok(());
    }
    loop {
        let key = match p.next().tok {
            Tok::Ident(s) => s,
            other => return Err(format!("expected an attribute name, found {:?}", other)),
        };
        let value = if p.eat(&Tok::Equal) {
            parse_attr(p, 0)?
        } else {
            Attribute::Unit
        };
        ctx.ir.op_mut(op).attributes.push((key, value));
        if p.eat(&Tok::Comma) {
            if p.eat(&Tok::RBrace) {
                return Ok(());
            }
            continue;
        }
        p.expect(&Tok::RBrace, "'}' to close an attribute dictionary")
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
}

pub fn parse_attr(p: &mut Parser, depth: usize) -> Result<Attribute, String> {
    if depth > MAX_ATTR_DEPTH {
        return Err(format!(
            "attribute nesting exceeds the maximum depth of {}",
            MAX_ATTR_DEPTH
        ));
    }
    match p.next().tok {
        Tok::Int(v) => Ok(Attribute::Int(v)),
        Tok::Float(v) => Ok(Attribute::Float(v)),
        Tok::Str(s) => Ok(Attribute::Str(s)),
        Tok::Ident(s) => match s.as_str() {
            "unit" => Ok(Attribute::Unit),
            _ => match Type::from_name(&s) {
                Some(t) => Ok(Attribute::Type(t)),
                None => Err(format!("unknown attribute or type name '{}'", s)),
            },
        },
        Tok::LBracket => {
            let mut items = Vec::new();
            if p.eat(&Tok::RBracket) {
                return Ok(Attribute::Array(items));
            }
            loop {
                items.push(parse_attr(p, depth + 1)?);
                if p.eat(&Tok::Comma) {
                    if p.eat(&Tok::RBracket) {
                        return Ok(Attribute::Array(items));
                    }
                    continue;
                }
                p.expect(&Tok::RBracket, "']' to close an array attribute")
                    .map_err(|e| e.to_string())?;
                return Ok(Attribute::Array(items));
            }
        }
        Tok::LBrace => {
            let mut map = BTreeMap::new();
            if p.eat(&Tok::RBrace) {
                return Ok(Attribute::Dict(map));
            }
            loop {
                let key = match p.next().tok {
                    Tok::Ident(s) => s,
                    other => return Err(format!("expected an attribute name, found {:?}", other)),
                };
                let value = if p.eat(&Tok::Equal) {
                    parse_attr(p, depth + 1)?
                } else {
                    Attribute::Unit
                };
                map.insert(key, value);
                if p.eat(&Tok::Comma) {
                    if p.eat(&Tok::RBrace) {
                        return Ok(Attribute::Dict(map));
                    }
                    continue;
                }
                p.expect(&Tok::RBrace, "'}' to close a dictionary attribute")
                    .map_err(|e| e.to_string())?;
                return Ok(Attribute::Dict(map));
            }
        }
        other => Err(format!("expected an attribute value, found {:?}", other)),
    }
}

pub fn parse_type(p: &mut Parser) -> Result<Type, String> {
    match p.peek().clone() {
        Tok::Ident(name) => match Type::from_name(&name) {
            Some(t) => {
                p.next();
                Ok(t)
            }
            None => Err(format!("expected a type, found unknown type name '{}'", name)),
        },
        Tok::LParen => {
            p.next();
            let mut ins = Vec::new();
            if !p.eat(&Tok::RParen) {
                loop {
                    ins.push(parse_type(p)?);
                    if p.eat(&Tok::Comma) {
                        continue;
                    }
                    p.expect(&Tok::RParen, "')' to close an input type list")
                        .map_err(|e| e.to_string())?;
                    break;
                }
            }
            p.expect(&Tok::Arrow, "'->' in a function type")
                .map_err(|e| e.to_string())?;
            let outs = parse_type_list_or_single(p)?;
            Ok(Type::Function(ins, outs))
        }
        other => Err(format!("expected a type, found {:?}", other)),
    }
}

fn parse_type_list_or_single(p: &mut Parser) -> Result<Vec<Type>, String> {
    if matches!(p.peek(), Tok::LParen) {
        p.next();
        let mut outs = Vec::new();
        if !p.eat(&Tok::RParen) {
            loop {
                outs.push(parse_type(p)?);
                if p.eat(&Tok::Comma) {
                    continue;
                }
                p.expect(&Tok::RParen, "')' to close an output type list")
                    .map_err(|e| e.to_string())?;
                break;
            }
        }
        Ok(outs)
    } else {
        Ok(vec![parse_type(p)?])
    }
}

pub fn parse_function_type(p: &mut Parser) -> Result<(Vec<Type>, Vec<Type>), String> {
    match parse_type(p)? {
        Type::Function(ins, outs) => Ok((ins, outs)),
        other => Err(format!("expected a function type, found {}", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        lex(s).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn lex_basics() {
        assert_eq!(
            toks("builtin.module %0 = \"a.b\"() {x = 1} : (i64) -> i64"),
            vec![
                Tok::Ident("builtin.module".into()),
                Tok::ValueRef("0".into()),
                Tok::Equal,
                Tok::Str("a.b".into()),
                Tok::LParen,
                Tok::RParen,
                Tok::LBrace,
                Tok::Ident("x".into()),
                Tok::Equal,
                Tok::Int(1),
                Tok::RBrace,
                Tok::Colon,
                Tok::LParen,
                Tok::Ident("i64".into()),
                Tok::RParen,
                Tok::Arrow,
                Tok::Ident("i64".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn lex_negative_and_float() {
        assert_eq!(toks("-3"), vec![Tok::Int(-3), Tok::Eof]);
        assert_eq!(toks("-2.5"), vec![Tok::Float(-2.5), Tok::Eof]);
        assert_eq!(toks("1.5"), vec![Tok::Float(1.5), Tok::Eof]);
    }

    #[test]
    fn lex_comments_skipped() {
        assert_eq!(
            toks("i64 // trailing comment\ni1 /* block */ index"),
            vec![
                Tok::Ident("i64".into()),
                Tok::Ident("i1".into()),
                Tok::Ident("index".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn unterminated_string_errors() {
        assert!(lex("\"abc").is_err());
    }
}
