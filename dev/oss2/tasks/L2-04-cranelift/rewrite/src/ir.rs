//! Three-address SSA intermediate representation.
//!
//! Shape (a deliberately small subset of the Cranelift/CLIF idea, designed from
//! the public CLIF documentation and from standard SSA construction texts):
//!
//! * a function is a graph of *extended basic blocks* — control-flow nodes with
//!   **block parameters** (the "block args" of CLIF) instead of PHI nodes;
//! * every block is a straight-line instruction list ended by one terminator
//!   (`jump`, `brif`, `return`);
//! * values are numbered; each value has exactly one definition, and the
//!   textual form prints them as `v0`, `v1`, ...;
//! * the only scalar type is `i64`. Booleans are `i64` holding 0 or 1.
//!
//! `Display` produces a canonical human-readable text form and
//! [`parse_function`] reads it back; the two are exact inverses, which gives
//! the IR a cheap round-trip test and a way to hand-write expected output.

use std::collections::BTreeMap;
use std::fmt;

use super::lexer::{self, Cursor, Error, Tok};

/// Result of a comparison. Lowered to a machine condition code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Cond {
    pub fn as_str(self) -> &'static str {
        match self {
            Cond::Eq => "eq",
            Cond::Ne => "ne",
            Cond::Lt => "lt",
            Cond::Le => "le",
            Cond::Gt => "gt",
            Cond::Ge => "ge",
        }
    }

    /// The condition that is true exactly when `self` is false.
    pub fn invert(self) -> Cond {
        match self {
            Cond::Eq => Cond::Ne,
            Cond::Ne => Cond::Eq,
            Cond::Lt => Cond::Ge,
            Cond::Le => Cond::Gt,
            Cond::Gt => Cond::Le,
            Cond::Ge => Cond::Lt,
        }
    }

    pub fn parse(s: &str) -> Option<Cond> {
        Some(match s {
            "eq" => Cond::Eq,
            "ne" => Cond::Ne,
            "lt" => Cond::Lt,
            "le" => Cond::Le,
            "gt" => Cond::Gt,
            "ge" => Cond::Ge,
            _ => return None,
        })
    }
}

/// Instruction opcode. Kept flat and small so that instruction selection is a
/// single `match` with no hidden lowering logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opcode {
    Iconst,
    Iadd,
    Isub,
    Imul,
    Idiv,
    Irem,
    Ineg,
    /// Integer compare producing 0/1.
    Icmp,
    Band,
    Bor,
    /// Logical not of a 0/1 value: `v = (a == 0)`.
    Bnot,
    /// `v = load i64 from address a`.
    Load,
    /// `store i64 v to address a`.
    Store,
    Call,
    Jump,
    Brif,
    Return,
}

impl Opcode {
    pub fn as_str(self) -> &'static str {
        match self {
            Opcode::Iconst => "iconst",
            Opcode::Iadd => "iadd",
            Opcode::Isub => "isub",
            Opcode::Imul => "imul",
            Opcode::Idiv => "idiv",
            Opcode::Irem => "irem",
            Opcode::Ineg => "ineg",
            Opcode::Icmp => "icmp",
            Opcode::Band => "band",
            Opcode::Bor => "bor",
            Opcode::Bnot => "bnot",
            Opcode::Load => "load",
            Opcode::Store => "store",
            Opcode::Call => "call",
            Opcode::Jump => "jump",
            Opcode::Brif => "brif",
            Opcode::Return => "return",
        }
    }
}

/// One instruction. Terminators reuse the same struct with `opcode` set to
/// `Jump`/`Brif`/`Return` and the successor block(s) in `blocks`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inst {
    pub opcode: Opcode,
    /// Destination value, when the instruction produces one.
    pub result: Option<u32>,
    /// Operand values.
    pub args: Vec<u32>,
    /// Immediate payload (`iconst`).
    pub imm: Option<i64>,
    /// `icmp` condition.
    pub cond: Option<Cond>,
    /// Callee symbol name (`call`).
    pub callee: Option<String>,
    /// Successor blocks with the values passed to their parameters. A plain
    /// `jump` has one entry, `brif` has two, other opcodes none.
    pub blocks: Vec<(usize, Vec<u32>)>,
}

impl Inst {
    fn plain(opcode: Opcode, result: Option<u32>, args: Vec<u32>) -> Inst {
        Inst {
            opcode,
            result,
            args,
            imm: None,
            cond: None,
            callee: None,
            blocks: Vec::new(),
        }
    }

    pub fn iconst(result: u32, imm: i64) -> Inst {
        let mut i = Inst::plain(Opcode::Iconst, Some(result), Vec::new());
        i.imm = Some(imm);
        i
    }

    pub fn binop(opcode: Opcode, result: u32, a: u32, b: u32) -> Inst {
        Inst::plain(opcode, Some(result), vec![a, b])
    }

    pub fn unop(opcode: Opcode, result: u32, a: u32) -> Inst {
        Inst::plain(opcode, Some(result), vec![a])
    }

    pub fn icmp(result: u32, cond: Cond, a: u32, b: u32) -> Inst {
        let mut i = Inst::binop(Opcode::Icmp, result, a, b);
        i.cond = Some(cond);
        i
    }

    pub fn load(result: u32, addr: u32) -> Inst {
        Inst::plain(Opcode::Load, Some(result), vec![addr])
    }

    pub fn store(addr: u32, val: u32) -> Inst {
        Inst::plain(Opcode::Store, None, vec![addr, val])
    }

    pub fn call(result: u32, callee: &str, args: Vec<u32>) -> Inst {
        let mut i = Inst::plain(Opcode::Call, Some(result), args);
        i.callee = Some(callee.to_string());
        i
    }

    pub fn jump(target: usize, args: Vec<u32>) -> Inst {
        let mut i = Inst::plain(Opcode::Jump, None, Vec::new());
        i.blocks = vec![(target, args)];
        i
    }

    pub fn brif(c: u32, t: usize, targs: Vec<u32>, f: usize, fargs: Vec<u32>) -> Inst {
        let mut i = Inst::plain(Opcode::Brif, None, vec![c]);
        i.blocks = vec![(t, targs), (f, fargs)];
        i
    }

    pub fn ret(val: Option<u32>) -> Inst {
        Inst::plain(Opcode::Return, None, val.into_iter().collect())
    }

    /// True for `jump` / `brif` / `return`.
    pub fn is_terminator(&self) -> bool {
        matches!(self.opcode, Opcode::Jump | Opcode::Brif | Opcode::Return)
    }

    /// Values this instruction reads. Used by the liveness pass and by the
    /// peephole "is this a pure move" test.
    pub fn uses(&self) -> Vec<u32> {
        let mut v = self.args.clone();
        if self.opcode == Opcode::Brif {
            v.extend_from_slice(&self.blocks[0].1);
            v.extend_from_slice(&self.blocks[1].1);
        } else if self.opcode == Opcode::Jump {
            v.extend_from_slice(&self.blocks[0].1);
        }
        v
    }

    /// Value written by this instruction (at most one).
    pub fn def(&self) -> Option<u32> {
        self.result
    }
}

/// A basic block: parameters plus a terminator-ended instruction list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// `Some` for the entry block (whose parameters are the function
    /// arguments); `None` for every other block. Purely documentary — the
    /// printer needs to know where to print the function signature.
    pub is_entry: bool,
    pub params: Vec<u32>,
    pub insts: Vec<Inst>,
}

impl Block {
    pub fn new(params: Vec<u32>) -> Block {
        Block {
            is_entry: false,
            params,
            insts: Vec::new(),
        }
    }

    pub fn entry(params: Vec<u32>) -> Block {
        Block {
            is_entry: true,
            params,
            insts: Vec::new(),
        }
    }
}

/// An SSA function: one entry block plus the rest, in creation order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub blocks: Vec<Block>,
    /// Number of value ids ever created (`v0 .. vN`).
    pub num_values: u32,
}

impl Function {
    pub fn new(name: &str, params: Vec<u32>) -> Function {
        Function {
            name: name.to_string(),
            blocks: vec![Block::entry(params)],
            num_values: 0,
        }
    }

    pub fn entry(&self) -> &Block {
        &self.blocks[0]
    }

    pub fn entry_mut(&mut self) -> &mut Block {
        &mut self.blocks[0]
    }

    pub fn new_value(&mut self) -> u32 {
        let v = self.num_values;
        self.num_values += 1;
        v
    }

    pub fn new_block(&mut self, params: Vec<u32>) -> usize {
        self.blocks.push(Block::new(params));
        self.blocks.len() - 1
    }

    /// Structural self-check used by tests: every value has exactly one
    /// definition and every jump passes exactly as many arguments as the
    /// target block has parameters.
    pub fn validate(&self) -> Result<(), String> {
        let mut defs: BTreeMap<u32, usize> = BTreeMap::new();
        for (bi, b) in self.blocks.iter().enumerate() {
            if b.insts.is_empty() {
                return Err(format!("block {} has no instructions", bi));
            }
            if !b.insts[b.insts.len() - 1].is_terminator() {
                return Err(format!("block {} is not terminator-ended", bi));
            }
            for &p in &b.params {
                if defs.insert(p, bi).is_some() {
                    return Err(format!("value v{} defined twice", p));
                }
            }
            for inst in &b.insts {
                if let Some(r) = inst.result {
                    if defs.insert(r, bi).is_some() {
                        return Err(format!("value v{} defined twice", r));
                    }
                }
                for (target, args) in &inst.blocks {
                    if *target >= self.blocks.len() {
                        return Err(format!("bad successor index {}", target));
                    }
                    if args.len() != self.blocks[*target].params.len() {
                        return Err(format!(
                            "edge into block {} passes {} args for {} params",
                            target,
                            args.len(),
                            self.blocks[*target].params.len()
                        ));
                    }
                }
                for u in inst.uses() {
                    if !defs.contains_key(&u) {
                        return Err(format!("value v{} used before definition", u));
                    }
                }
            }
        }
        Ok(())
    }

    /// Is `v` ever used by a non-parameter instruction anywhere?
    pub fn value_used(&self, v: u32) -> bool {
        self.blocks.iter().any(|b| {
            b.insts.iter().any(|i| {
                i.uses().contains(&v) || i.blocks.iter().any(|(_, a)| a.contains(&v))
            })
        })
    }
}

// ---------------------------------------------------------------------------
// Text form
// ---------------------------------------------------------------------------

fn value_name(v: u32) -> String {
    format!("v{}", v)
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "function ${}({}) {{", self.name, format_sig_params(self))?;
        for (bi, b) in self.blocks.iter().enumerate() {
            write!(f, "block{}(", bi)?;
            for (i, p) in b.params.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}: i64", value_name(*p))?;
            }
            writeln!(f, "):")?;
            for inst in &b.insts {
                write!(f, "    ")?;
                write_inst(f, inst)?;
                writeln!(f, ";")?;
            }
            writeln!(f)?;
        }
        write!(f, "}}")
    }
}

/// Render the signature parameter list `v0: i64, v1: i64`.
fn format_sig_params(func: &Function) -> String {
    func.blocks[0]
        .params
        .iter()
        .map(|p| format!("{}: i64", value_name(*p)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn write_value_list(f: &mut fmt::Formatter<'_>, vs: &[u32]) -> fmt::Result {
    for (i, v) in vs.iter().enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{}", value_name(*v))?;
    }
    Ok(())
}

fn write_inst(f: &mut fmt::Formatter<'_>, inst: &Inst) -> fmt::Result {
    if let Some(r) = inst.result {
        write!(f, "{} = ", value_name(r))?;
    }
    write!(f, "{}", inst.opcode.as_str())?;
    match inst.opcode {
        Opcode::Iconst => write!(f, " {}", inst.imm.unwrap_or(0))?,
        Opcode::Icmp => write!(
            f,
            " {} {}, {}",
            inst.cond.map(|c| c.as_str()).unwrap_or("eq"),
            value_name(inst.args[0]),
            value_name(inst.args[1])
        )?,
        Opcode::Ineg | Opcode::Bnot => write!(f, " {}", value_name(inst.args[0]))?,
        Opcode::Load | Opcode::Iadd | Opcode::Isub | Opcode::Imul | Opcode::Idiv
        | Opcode::Irem | Opcode::Band | Opcode::Bor => {
            write!(f, " ")?;
            write_value_list(f, &inst.args)?;
        }
        Opcode::Store => {
            write!(f, " {}, {}", value_name(inst.args[0]), value_name(inst.args[1]))?
        }
        Opcode::Call => {
            write!(f, " ${}(", inst.callee.clone().unwrap_or_default())?;
            write_value_list(f, &inst.args)?;
            write!(f, ")")?;
        }
        Opcode::Jump => {
            write!(f, " block{}(", inst.blocks[0].0)?;
            write_value_list(f, &inst.blocks[0].1)?;
            write!(f, ")")?;
        }
        Opcode::Brif => {
            write!(f, " {}", value_name(inst.args[0]))?;
            write!(f, " block{}(", inst.blocks[0].0)?;
            write_value_list(f, &inst.blocks[0].1)?;
            write!(f, ") block{}(", inst.blocks[1].0)?;
            write_value_list(f, &inst.blocks[1].1)?;
            write!(f, ")")?;
        }
        Opcode::Return => {
            if let Some(v) = inst.args.first() {
                write!(f, " {}", value_name(*v))?;
            }
        }
    }
    Ok(())
}

/// Parse the canonical text form back into a [`Function`].
///
/// This exists so the IR is self-describing (the parser output can be printed,
/// re-read and compared) and so tests can hand-write expected IR.
pub fn parse_function(src: &str) -> Result<Function, Error> {
    let toks = lexer::tokenize(src)?;
    let mut cur = Cursor::new(toks);
    parse_function_from(&mut cur)
}

/// Parse every function in `src` (for `.clif`-style input files).
pub fn parse_program(src: &str) -> Result<Vec<Function>, Error> {
    let toks = lexer::tokenize(src)?;
    let mut cur = Cursor::new(toks);
    let mut out = Vec::new();
    while !cur.at(&Tok::Eof) {
        out.push(parse_function_from(&mut cur)?);
    }
    Ok(out)
}

fn parse_function_from(cur: &mut Cursor) -> Result<Function, Error> {
    let mut func = Function::new("", Vec::new());

    cur.expect(&Tok::Function, "`function`")?;
    // The name may be written `$name` (as the printer does) or bare.
    cur.eat(&Tok::Dollar);
    let name = ident(cur)?;
    cur.expect(&Tok::LParen, "`(`")?;
    // The signature repeats the entry block's parameters under source names;
    // the block header is the authoritative one, so parse and discard them.
    parse_sig_params(cur)?;
    cur.expect(&Tok::RParen, "`)`")?;
    if cur.eat(&Tok::Arrow) {
        let ty = ident(cur)?;
        if ty != "i64" {
            return Err(Error {
                msg: format!("unknown type `{}`", ty),
                pos: cur.pos(),
            });
        }
    }
    cur.expect(&Tok::LBrace, "`{`")?;
    while !cur.at(&Tok::Eof) && !cur.at(&Tok::RBrace) {
        parse_block(cur, &mut func)?;
    }
    cur.expect(&Tok::RBrace, "`}`")?;
    func.name = name;
    // Entry-ness is only a printing hint: the first block of a parsed function
    // is the entry by construction.
    func.blocks[0].is_entry = true;
    // The text form only mentions the values it uses; recover the count so a
    // re-printed function is identical to the one it was printed from.
    for b in &func.blocks {
        for p in &b.params {
            func.num_values = func.num_values.max(p + 1);
        }
        for i in &b.insts {
            if let Some(r) = i.result {
                func.num_values = func.num_values.max(r + 1);
            }
            for v in i.uses() {
                func.num_values = func.num_values.max(v + 1);
            }
        }
    }
    Ok(func)
}

/// `a: i64, b: i64` — the signature parameter list.
fn parse_sig_params(cur: &mut Cursor) -> Result<(), Error> {
    if cur.at(&Tok::RParen) {
        return Ok(());
    }
    loop {
        ident(cur)?;
        cur.expect(&Tok::Colon, "`:`")?;
        let ty = ident(cur)?;
        if ty != "i64" {
            return Err(Error {
                msg: format!("unknown type `{}`", ty),
                pos: cur.pos(),
            });
        }
        if !cur.eat(&Tok::Comma) {
            return Ok(());
        }
    }
}

fn ident(cur: &mut Cursor) -> Result<String, Error> {
    match cur.bump() {
        Tok::Ident(s) => Ok(s),
        other => Err(Error {
            msg: format!("expected identifier, found {}", lexer::describe(&other)),
            pos: cur.pos(),
        }),
    }
}

fn value_ref(cur: &mut Cursor) -> Result<u32, Error> {
    let pos = cur.pos();
    match cur.bump() {
        Tok::Ident(s) if s.starts_with('v') && s[1..].chars().all(|c| c.is_ascii_digit()) => {
            s[1..].parse::<u32>().map_err(|_| Error {
                msg: "value number too large".to_string(),
                pos,
            })
        }
        other => Err(Error {
            msg: format!("expected a value like v12, found {}", lexer::describe(&other)),
            pos,
        }),
    }
}

/// Parse `blockN(` — an identifier that is exactly `block` + digits.
fn block_ref(cur: &mut Cursor) -> Result<usize, Error> {
    let pos = cur.pos();
    match cur.bump() {
        Tok::Ident(s)
            if s.starts_with("block") && s[5..].chars().all(|c| c.is_ascii_digit()) =>
        {
            s[5..].parse::<usize>().map_err(|_| Error {
                msg: "block number too large".to_string(),
                pos,
            })
        }
        other => Err(Error {
            msg: format!("expected a block like block3, found {}", lexer::describe(&other)),
            pos,
        }),
    }
}

fn value_list(cur: &mut Cursor) -> Result<Vec<u32>, Error> {
    let mut out = Vec::new();
    if cur.at(&Tok::RParen) {
        return Ok(out);
    }
    loop {
        out.push(value_ref(cur)?);
        if !cur.eat(&Tok::Comma) {
            break;
        }
    }
    Ok(out)
}

fn block_with_args(cur: &mut Cursor) -> Result<(usize, Vec<u32>), Error> {
    let target = block_ref(cur)?;
    cur.expect(&Tok::LParen, "`(` after block reference")?;
    let args = value_list(cur)?;
    cur.expect(&Tok::RParen, "`)`")?;
    Ok((target, args))
}

fn parse_block(cur: &mut Cursor, func: &mut Function) -> Result<(), Error> {
    let bi = block_ref(cur)?;
    // Create blocks up to and including `bi` so indices line up.
    while func.blocks.len() <= bi {
        func.blocks.push(Block::new(Vec::new()));
    }
    cur.expect(&Tok::LParen, "`(` after block number")?;
    let params = param_list(cur)?;
    cur.expect(&Tok::RParen, "`)`")?;
    cur.expect(&Tok::Colon, "`:`")?;
    func.blocks[bi] = Block::new(params);
    func.blocks[bi].is_entry = bi == 0;
    loop {
        if cur.at(&Tok::Eof) || cur.at(&Tok::RBrace) || at_block_kw(cur) {
            break;
        }
        let inst = parse_inst(cur, func)?;
        func.blocks[bi].insts.push(inst);
    }
    Ok(())
}

fn param_list(cur: &mut Cursor) -> Result<Vec<u32>, Error> {
    let mut out = Vec::new();
    if cur.at(&Tok::RParen) {
        return Ok(out);
    }
    loop {
        let v = value_ref(cur)?;
        cur.expect(&Tok::Colon, "`:`")?;
        let ty = ident(cur)?;
        if ty != "i64" {
            return Err(Error {
                msg: format!("unknown type `{}`", ty),
                pos: cur.pos(),
            });
        }
        out.push(v);
        if !cur.eat(&Tok::Comma) {
            break;
        }
    }
    Ok(out)
}

fn at_block_kw(cur: &Cursor) -> bool {
    matches!(cur.peek(), Tok::Ident(s) if s.starts_with("block")
        && s[5..].chars().all(|c| c.is_ascii_digit()))
}

/// Opcode names. `return` / `load` / `store` are lexer keywords, everything
/// else is a plain identifier.
fn opcode_name(cur: &mut Cursor) -> Result<String, Error> {
    let s = match cur.peek().clone() {
        Tok::Return => "return".to_string(),
        Tok::Load => "load".to_string(),
        Tok::Store => "store".to_string(),
        Tok::If => "if".to_string(),
        Tok::While => "while".to_string(),
        Tok::Function => "function".to_string(),
        Tok::Let => "let".to_string(),
        Tok::Ident(s) => s,
        other => {
            return Err(Error {
                msg: format!("expected an opcode, found {}", lexer::describe(&other)),
                pos: cur.pos(),
            })
        }
    };
    cur.bump();
    Ok(s)
}

fn parse_inst(cur: &mut Cursor, func: &mut Function) -> Result<Inst, Error> {
    // result value?
    let mut result = None;
    let save = cur.pos();
    if let Tok::Ident(s) = cur.peek() {
        if s.starts_with('v') && s.len() > 1 && s[1..].chars().all(|c| c.is_ascii_digit()) {
            result = Some(value_ref(cur)?);
            cur.expect(&Tok::Eq, "`=`")?;
        }
    }
    let _ = save;
    let opcode_name = opcode_name(cur)?;
    let opcode = Opcode::parse(&opcode_name).ok_or_else(|| Error {
        msg: format!("unknown opcode `{}`", opcode_name),
        pos: cur.pos(),
    })?;
    let inst = match opcode {
        Opcode::Iconst => {
            let imm = match cur.bump() {
                Tok::Int(v) => v,
                Tok::Minus => {
                    let v = match cur.bump() {
                        Tok::Int(v) => v,
                        _ => {
                            return Err(Error {
                                msg: "expected integer after `-`".to_string(),
                                pos: cur.pos(),
                            })
                        }
                    };
                    v.wrapping_neg()
                }
                other => {
                    return Err(Error {
                        msg: format!("expected integer, found {}", lexer::describe(&other)),
                        pos: cur.pos(),
                    })
                }
            };
            Inst::iconst(result.ok_or_else(|| missing_result(cur))?, imm)
        }
        Opcode::Icmp => {
            let cond_name = ident(cur)?;
            let cond = Cond::parse(&cond_name).ok_or_else(|| Error {
                msg: format!("unknown condition `{}`", cond_name),
                pos: cur.pos(),
            })?;
            let a = value_ref(cur)?;
            cur.expect(&Tok::Comma, "`,`")?;
            let b = value_ref(cur)?;
            Inst::icmp(result.ok_or_else(|| missing_result(cur))?, cond, a, b)
        }
        Opcode::Ineg | Opcode::Bnot => {
            let a = value_ref(cur)?;
            Inst::unop(opcode, result.ok_or_else(|| missing_result(cur))?, a)
        }
        Opcode::Load => {
            let a = value_ref(cur)?;
            Inst::load(result.ok_or_else(|| missing_result(cur))?, a)
        }
        Opcode::Store => {
            let a = value_ref(cur)?;
            cur.expect(&Tok::Comma, "`,`")?;
            let v = value_ref(cur)?;
            Inst::store(a, v)
        }
        Opcode::Iadd | Opcode::Isub | Opcode::Imul | Opcode::Idiv | Opcode::Irem
        | Opcode::Band | Opcode::Bor => {
            let a = value_ref(cur)?;
            cur.expect(&Tok::Comma, "`,`")?;
            let b = value_ref(cur)?;
            Inst::binop(
                opcode,
                result.ok_or_else(|| missing_result(cur))?,
                a,
                b,
            )
        }
        Opcode::Call => {
            cur.expect(&Tok::Dollar, "`$` before callee name")?;
            let callee = ident(cur)?;
            cur.expect(&Tok::LParen, "`(`")?;
            let args = value_list(cur)?;
            cur.expect(&Tok::RParen, "`)`")?;
            Inst::call(result.ok_or_else(|| missing_result(cur))?, &callee, args)
        }
        Opcode::Jump => {
            let (t, targs) = block_with_args(cur)?;
            Inst::jump(t, targs)
        }
        Opcode::Brif => {
            let c = value_ref(cur)?;
            let (t, targs) = block_with_args(cur)?;
            let (fb, fargs) = block_with_args(cur)?;
            Inst::brif(c, t, targs, fb, fargs)
        }
        Opcode::Return => {
            if cur.at(&Tok::Semi) {
                Inst::ret(None)
            } else {
                Inst::ret(Some(value_ref(cur)?))
            }
        }
    };
    cur.expect(&Tok::Semi, "`;`")?;
    let _ = func;
    Ok(inst)
}

fn missing_result(cur: &mut Cursor) -> Error {
    Error {
        msg: "instruction produces no result value".to_string(),
        pos: cur.pos(),
    }
}

impl Opcode {
    /// Parse an opcode name back into an [`Opcode`]; `None` for unknown names.
    pub fn parse(s: &str) -> Option<Opcode> {
        Some(match s {
            "iconst" => Opcode::Iconst,
            "iadd" => Opcode::Iadd,
            "isub" => Opcode::Isub,
            "imul" => Opcode::Imul,
            "idiv" => Opcode::Idiv,
            "irem" => Opcode::Irem,
            "ineg" => Opcode::Ineg,
            "icmp" => Opcode::Icmp,
            "band" => Opcode::Band,
            "bor" => Opcode::Bor,
            "bnot" => Opcode::Bnot,
            "load" => Opcode::Load,
            "store" => Opcode::Store,
            "call" => Opcode::Call,
            "jump" => Opcode::Jump,
            "brif" => Opcode::Brif,
            "return" => Opcode::Return,
            _ => return None,
        })
    }
}
