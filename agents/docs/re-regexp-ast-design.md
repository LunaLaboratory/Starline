# RegExp Syntax and Pattern AST Design (Bang! Runtime)

- Author: regast (v1)
- Worktree: fix-function-hoisting
- Status: design only (no engine source changes)
- Related: `agents/docs/re0-regexp-design.md` (backend/runtime design)

## 1. Goal

Define the ECMAScript RegExp grammar surface that Bang! must accept and design a
Pattern AST (owned Rust types) that mirrors how `oxc` parses RegExp literals.
This document is the prerequisite for M3 (regex literals in parser) of the
backend design and for later compiler/VM integration.

Non-goals: no changes to `vm.rs`, `compiler.rs`, `gc.rs`, or `parser.rs` in this
task. Only this design document is added.

## 2. ECMAScript RegExp grammar (overview)

ECMAScript specifies RegExp in two layers:

1. **Lexical grammar** `RegularExpressionLiteral`:
   ```
   / RegularExpressionBody / RegularExpressionFlags
   ```
   The body is parsed with its own terminator/escape rules (a `/` ends the
   literal unless escaped; line terminators are not allowed unescaped).

2. **Pattern grammar** (parsed when `u`/`v` or normal mode):
   ```
   Pattern           ::= Disjunction
   Disjunction       ::= Alternative | Disjunction "|" Alternative
   Alternative       ::= [empty] | Alternative Term
   Term              ::= Assertion
                       | Atom
                       | Atom Quantifier
   Assertion         ::= "^" | "$" | "\b" | "\B"
                       | "(?=" Disjunction ")"
                       | "(?!" Disjunction ")"
                       | "(?<=" Disjunction ")"
                       | "(?<!" Disjunction ")"
   Quantifier        ::= QuantifierPrefix
                       | QuantifierPrefix "?"
   QuantifierPrefix  ::= "*" | "+" | "?" | "{" DecimalDigits "}"
                       | "{" DecimalDigits "," "}"
                       | "{" DecimalDigits "," DecimalDigits "}"
   Atom              ::= PatternCharacter
                       | "."
                       | "\" AtomEscape
                       | CharacterClass
                       | "(" Disjunction ")"
                       | "(?:" Disjunction ")"
                       | "(?<" Name ">" Disjunction ")"
                       | "(?i:...)" style inline modifiers (u/v modes)
                       | "\q{...}" (v flag only)
   CharacterClass    ::= "[" [^] ClassContents "]"
   ClassContents     ::= ClassRanges / set operations (intersection/subtraction in v mode)
   ```

Important semantic axes:

- Flags: `g i m s u v y d` (subset validity depends on engine support).
- `u` (unicode) vs `v` (unicodeSets) are mutually exclusive.
- Named capture groups `(?<name>...)` and backreferences `\k<name>`, `\1`.
- Lookahead/lookbehind assertions.
- Character class set operations only in `v` mode.

Bang! does not need to re-implement this parser: `oxc` already provides
`oxc_regular_expression::LiteralParser`, which validates and produces a full
Pattern AST. Bang! only needs to (a) enable the option, (b) convert the oxc AST
into owned Bang! types.

## 3. How oxc parses RegExp literals

- `oxc_parser::Parser` parses `/.../` into `Expression::RegExpLiteral`.
- The literal contains `RegExp { pattern: RegExpPattern { text, pattern }, flags }`.
- `RegExpPattern.text` is always the raw pattern string.
- `RegExpPattern.pattern` is `Option<Box<Pattern>>`:
  - `Some` only when `ParseOptions.parse_regular_expression == true` **and**
    flags are valid **and** the pattern parses successfully.
  - `None` otherwise (pattern kept as text only).
- `LiteralParser::parse()` reports diagnostics for invalid patterns/flags; oxc
  surfaces them as parser diagnostics.

Default `ParseOptions::parse_regular_expression` is `false`. Bang! currently calls
`Parser::new(...)` without overriding options, so `pattern` is always `None`
today. This is gap #1.

## 4. Bang! Pattern AST (design)

Mirror `oxc_regular_expression::ast` but as owned types (no allocator/arena),
so they can live in Bang!'s long-lived AST and be cloned by the GC/compiler
paths like other `Expr` nodes.

Proposed additions to `dev/bang-runtime/crates/bang-engine/src/ast.rs`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct RegExpFlags {
    pub global: bool,        // g
    pub ignore_case: bool,   // i
    pub multiline: bool,     // m
    pub dot_all: bool,       // s
    pub unicode: bool,       // u
    pub unicode_sets: bool,  // v
    pub sticky: bool,        // y
    pub has_indices: bool,   // d
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegExpLiteral {
    pub source: String,              // text between slashes
    pub flags: RegExpFlags,
    pub pattern: Option<Box<Pattern>>, // None if not parsed / invalid
}

// Pattern AST (owned mirror of oxc_regular_expression::ast)
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub body: Disjunction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Disjunction {
    pub alternatives: Vec<Alternative>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alternative {
    pub terms: Vec<Term>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    BoundaryAssertion(BoundaryAssertion),
    LookAroundAssertion(LookAroundAssertion),
    Quantifier(Quantifier),
    Character(Character),
    Dot(Dot),
    CharacterClassEscape(CharacterClassEscape),
    UnicodePropertyEscape(UnicodePropertyEscape),
    CharacterClass(CharacterClass),
    CapturingGroup(CapturingGroup),
    IgnoreGroup(IgnoreGroup),
    IndexedReference(IndexedReference),
    NamedReference(NamedReference),
}

// ... (BoundaryAssertion, LookAroundAssertion, Quantifier, Character,
//      CharacterClassEscape, UnicodePropertyEscape, Dot, CharacterClass,
//      CharacterClassContents, CharacterClassRange, ClassStringDisjunction,
//      ClassString, CapturingGroup, IgnoreGroup, Modifiers, IndexedReference,
//      NamedReference)
```

The full leaf types should mirror oxc's field names as closely as possible to
make the converter mechanical and to keep future parity with upstream. Spans can
be omitted in the first iteration (Bang! AST has no spans today) but may be
added later for diagnostics; omitting them keeps `PartialEq`/`Clone` cheap.

`Expr` variant:

```rust
Expr::RegExp(RegExpLiteral),
```

Rationale for storing the parsed Pattern in the AST even though the VM will
eventually compile it to `regress::Regex`: the Pattern AST enables

- source regeneration / `RegExp.prototype.source`,
- static validation and early errors at parse time,
- future optimizations (e.g. detecting literal-only patterns),
- debugging/pretty-printing.

The VM may discard the Pattern after compilation and keep only the compiled
payload plus `source`/`flags`; keeping it in the AST is harmless and mirrors
oxc.

## 5. Converter plan (oxc -> Bang!)

Add to `convert_expr` in `parser.rs` (design; not implemented here):

```rust
Expression::RegExpLiteral(lit) => {
    let flags = convert_regexp_flags(lit.regex.flags);
    let pattern = match &lit.regex.pattern.pattern {
        Some(p) => Some(Box::new(convert_pattern(p)?)),
        None => None,
    };
    Ok(Expr::RegExp(RegExpLiteral {
        source: lit.regex.pattern.text.to_string(),
        flags,
        pattern,
    }))
}
```

Plus a recursive `convert_pattern(&oxc_regular_expression::ast::Pattern) -> Result<Pattern, String>`.

Pattern conversion should be exhaustive over `Term` variants; unknown variants
return `Err("未対応のRegExp Term: ...")`, consistent with existing converter
style.

## 6. Parser changes needed (summary)

1. **Enable regex parsing** in both `parse_ts` and `parse_js` (if added):
   ```rust
   let parsed = Parser::new(&allocator, source, SourceType::ts())
       .with_options(ParseOptions {
           parse_regular_expression: true,
           ..ParseOptions::default()
       })
       .parse();
   ```
2. **Add `Expression::RegExpLiteral` arm** to `convert_expr`.
3. **Add owned Pattern AST types + `Expr::RegExp`** to `ast.rs`.
4. **Add flag converter** `oxc_regular_expression`/`oxc_ast` flags -> Bang flags.
5. **Diagnostics propagation**: oxc already returns diagnostics for invalid
   regex literals and invalid flags; Bang!'s `parse_ts` already joins them into
   `Err(String)`. No new plumbing needed, but the error text should be
   recognizable as a RegExp SyntaxError (see section 7).

## 7. Error handling for invalid patterns

### 7.1 Parse-time (regex literals)

- Invalid pattern syntax, invalid flags, and `u`+`v` combination are reported by
  oxc as parser diagnostics. Bang! propagates them as `Err(String)` from
  `parse_ts`/`parse`. These are **early errors** at compile time, matching
  ECMAScript where malformed regex literals are SyntaxErrors during parsing.
- Recommended: prefix/wrap the joined diagnostic so callers can map to
  `SyntaxError`, e.g. `RegExp syntax error: <oxc message>`.

### 7.2 Runtime (`new RegExp(source, flags)`)

- The constructor receives strings; validation happens at runtime. Invalid
  input must throw `SyntaxError` (not a generic error) and must not partially
  mutate `lastIndex`.
- Use `regress`/`oxc_regular_expression::LiteralParser` to validate/compile;
  on failure, throw `SyntaxError` with the parser message.
- Flag validation order should follow Test262 expectations: validate flags
  first, then pattern (implementation detail to be pinned by tests).

### 7.3 Malformed escapes / mode mismatches

- Non-`u` mode allows Annex B web-compat escapes; `u`/`v` modes enforce strict
  escape rules. Defer exact behavior to the backend (`regress`) but surface its
  errors as `SyntaxError`.
- Duplicate named groups across alternatives are allowed in ES; ensure the
  chosen backend supports them (regress does).

### 7.4 Resource limits

- Backtracking engines (regress) can be exponential. Enforce:
  - maximum pattern length,
  - maximum number of capture groups,
  - (optional) match timeout.
- Exceeding limits throws `SyntaxError` (compile) or `RegExpError`/`Error`
  (runtime), documented in `re0-regexp-design.md`.

## 8. Validation strategy

- Add parser tests: valid literals (`/abc/g`, `/(?<n>x)+/u`, `/[a-z]/v`) parse
  to `Expr::RegExp` with `pattern = Some`.
- Add parser tests: invalid literals (`/(/`, `/a/z`, `/a/uv`) produce `Err`
  containing the diagnostic.
- Add round-trip test: `source` equals original pattern text.
- Later (VM milestone): Test262 RegExp + String RegExp cases.

## 9. Milestones (AST/parser slice)

1. A1: Add owned Pattern AST types + `Expr::RegExp` to `ast.rs`.
2. A2: Enable `parse_regular_expression` option in parser.
3. A3: Add converter arm + recursive converter.
4. A4: Parser tests for valid/invalid literals.
5. A5: Wire `Expr::RegExp` through compiler/VM (separate task, touches
   compiler.rs/vm.rs).

This document covers A1-A4 design; A5 is out of scope here.
