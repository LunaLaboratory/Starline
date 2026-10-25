# luna-selector

`luna-selector` is a **clean-room Rust subset** of the Playwright selector engine.
It parses a selector string, resolves it against an in-memory DOM and returns
the matching nodes in document order.

- Crate: `luna-selector` 0.1.0
- License: `MIT OR Apache-2.0`
- Dependencies: **none** (Rust standard library only)

## What the specification is based on

The semantics were derived exclusively from the in-repo design analysis

- `projects/software/oss4/reports/01-playwright-analysis.md`
  - section 6 ("リバースエンジニアリング: selector エンジンの意味論") - the
    built-in engine list (`css`, `text`, ...), the `parse -> query -> match`
    shape, white-space normalisation for text, document-order results.
  - section 15.1 ("selector 解決のデータフロー") - "selector string -> AST ->
    per-part query/matches -> handles" pipeline.

**No Playwright source code was read, cloned, copied or translated.** The code
here is an independent implementation written from that design description.

## Usage

```toml
[dependencies]
luna-selector = { path = "../oss4/luna-selector" }
```

```rust
use luna_selector::{matches, query, query_nodes};
use luna_selector::dom::Document;

let mut doc = Document::new();
let html = doc.element(None, "html", &[]).unwrap();
let body = doc.element(Some(html), "body", &[]).unwrap();
let div = doc.element(Some(body), "div", &[("class", "list"), ("data-count", "2")]).unwrap();
let p = doc.element(Some(div), "p", &[("class", "first")]).unwrap();
doc.text_node(p, "Hello ").unwrap();
let span = doc.element(Some(p), "span", &[]).unwrap();
doc.text_node(span, "world").unwrap();

// CSS subset
assert_eq!(query(&doc, "div.list[data-count=2] > p.first").unwrap(), vec![p]);
assert_eq!(query(&doc, "css=div p span").unwrap(), vec![span]);

// Text engine
assert_eq!(query(&doc, "text=hello").unwrap(), vec![p]);
assert_eq!(query(&doc, "text=\"Hello world\"").unwrap(), vec![p]);

// Single-node matching
assert!(matches(&doc, "body > div", div).unwrap());
assert!(!matches(&doc, "body > p", p).unwrap());

// Or clones of the matched nodes
let nodes = query_nodes(&doc, "span").unwrap();
assert_eq!(nodes[0].element().unwrap().tag, "span");
```

### API surface

| Item | Meaning |
|---|---|
| `Document` | Arena-backed minimal DOM (`element`, `text_node`, `set_attr`, `document_order`, `text_of`, ...) |
| `NodeId` | Handle of a node; every query result is a `Vec<NodeId>` |
| `query(doc, selector)` | Resolves a selector, document order |
| `query_nodes(doc, selector)` | Same, but returns cloned `Node`s |
| `query_parsed(doc, &ParsedSelector)` | Resolves an already parsed selector |
| `matches(doc, selector, id)` | Does one node satisfy the selector? |
| `matches_complex`, `matches_compound`, `text_matches` | Public primitives of the matcher |
| `parser::parse_selector` | `String -> ParsedSelector` (AST) |
| `parser::SelectorError` | Typed parse error (`Display` + `std::error::Error`) |

### Supported syntax

| Syntax | Notes |
|---|---|
| `div`, `*` | Tag name, case-insensitive |
| `#id` | `id` attribute |
| `.class` | `class` white-space word membership |
| `[attr]` | Attribute presence |
| `[attr=value]`, `[attr="value"]`, `[attr='value']` | Exact value, bare or quoted |
| `[attr^=v]`, `[attr$=v]`, `[attr*=v]`, `[attr~=v]` | Prefix / suffix / substring / word |
| `[attr=""]` | Empty value is valid CSS |
| `a b` | Descendant combinator |
| `a > b` | Direct child combinator |
| `div.foo[data-x=1]` | Compound selector (AND of conditions) |
| `a, b` | Selector list; union, de-duplicated, document order |
| `css=...` | Engine prefix, equivalent to the bare CSS list |
| `text=Hello` | Substring, case-insensitive |
| `text="Hello"` | Exact, case-sensitive |

Whitespace inside a `text=` value is normalised (trim + collapse), and element
text is normalised the same way before comparison, so `text="Hello  world"`
matches text stored as `Hello\n  world`.

### Matching semantics

- Results are **document order** (pre-order walk over every root) and
  de-duplicated across the parts of a selector list.
- Compound conditions are AND-ed; selectors are evaluated right-to-left,
  walking ancestors for ` ` and the single parent for `>`.
- `text=` returns only the **innermost** matching elements: on
  `<div>Hello <b>Hello</b></div>` the result is `<b>`, not the wrapper. The
  same rule applies to `matches(doc, "text=...", id)`.

## Non-goals / known limitations

- **Not a complete CSS engine.** No pseudo-classes/elements (`:hover`,
  `:nth-child()`, `::before`, ...), no `:not()`/`:is()`, no sibling
  combinators (`+`, `~`), no namespace `[lang|=en]`, no `i`/`s` case flags.
- **Not a complete Playwright selector engine.** Only the `css` and `text`
  engines exist; `xpath`, `id`, `role`, `data-testid`, `nth`, `internal:*`,
  `_react`, `_vue` and user-registered engines return
  `SelectorError::UnknownEngine`. No shadow-DOM piercing, no visibility
  (`visible`), no layout scoring for text, no caching layer, no auto-waiting.
- **One engine per selector string.** `css=` accepts a comma list, but
  `h1, text="Hi"` (mixing engines in one string) is rejected with
  `SelectorError::TrailingGarbage`; run `query` twice instead.
- **No accessibility semantics.** `role=` is not supported, so ARIA-based
  locators cannot be expressed.
- **No HTML parsing.** The DOM is built programmatically
  (`Document::element` / `Document::text_node`); there is no HTML or XML
  parser, and no `className`-style live collections.
- **Text comparison is ASCII-case-insensitive only** for the bare form; full
  Unicode case folding is not implemented.
- The scope element itself *is* a candidate (so `css=html` matches the root).
  There is no `:scope` reference syntax.
- Performance is a straightforward O(candidates x depth) scan: no indexes,
  no caches, no caching of parsed selectors. Fine for tests, not for a
  browser.

## Tests

```bash
cargo test
```

- `tests/css_selectors.rs` - normal cases: tags, ids, classes, attributes,
  combinators, compounds, lists, `css=` prefix, document order, `matches`.
- `tests/text_selector.rs` - `text=` substring / exact, normalisation,
  innermost selection, single-node matching.
- `tests/errors_and_edges.rs` - abnormal input (every invalid form must be
  `Err`), selects that match nothing (empty list), builder and DOM edge
  cases.
- `src/parser.rs` and `src/engine.rs` additionally carry unit tests.

## Layout

```
luna-selector/
├── Cargo.toml
├── README.md        (this file)
├── CHANGELOG.md
├── src/lib.rs       public API
├── src/dom.rs       minimal DOM + white-space normalisation
├── src/parser.rs    selector grammar -> AST
├── src/engine.rs    query / match implementation
└── tests/           normal, abnormal and boundary cases
```
