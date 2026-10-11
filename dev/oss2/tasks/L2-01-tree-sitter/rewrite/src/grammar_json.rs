//! Load a [`Grammar`] from a JSON document (using the dependency-free
//! [`crate::json`] reader), plus the bundled toy grammar.
//!
//! Grammar files are JSON so that tsmini ships with **no third-party
//! dependencies**. The accepted schema is:
//!
//! ```json
//! {
//!   "name": "json-subset",
//!   "start": "document",
//!   "tokens": [
//!     {"name": "LBRACE", "regex": "\\{"},
//!     {"name": "STRING", "regex": "\"[^\"]*\""}
//!   ],
//!   "extras": ["WHITESPACE"],
//!   "named_tokens": ["STRING"],
//!   "rules": {
//!     "document": [["value"]],
//!     "value": [["object"], ["array"], ["STRING"]],
//!     "object": [["LBRACE", "members", "RBRACE"], ["LBRACE", "RBRACE"]]
//!   }
//! }
//! ```
//!
//! - `tokens` may be an array of `{name, regex}` objects or an object map
//!   `{name: regex}`.
//! - each `rules` entry maps a nonterminal to a list of alternatives; each
//!   alternative is a list of symbol names. A symbol is a terminal if it names
//!   a token, otherwise a nonterminal (a declared rule).
//! - `extras` lists tokens (commonly whitespace/comments) that the lexer skips
//!   and that never appear in the tree.
//! - `named_tokens` lists tokens that should be surfaced as *named* leaves
//!   (e.g. `STRING`, `NUMBER`); structural tokens stay anonymous.

use crate::grammar::{Grammar, Production, Sym, TerminalDef};
use crate::json::Json;
use std::collections::HashMap;

/// Build a grammar from a parsed JSON document.
pub fn from_json(doc: &Json) -> Result<Grammar, String> {
    let name = doc
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("unnamed")
        .to_string();

    // -- terminals --------------------------------------------------------
    let mut terminals: Vec<TerminalDef> = Vec::new();
    let mut term_index: HashMap<String, usize> = HashMap::new();

    match doc.get("tokens") {
        Some(Json::Arr(items)) => {
            for it in items {
                let tname = it
                    .get("name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "token entry missing 'name'".to_string())?;
                let tregex = it
                    .get("regex")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| format!("token '{}' missing 'regex'", tname))?;
                if term_index.contains_key(tname) {
                    return Err(format!("duplicate token '{}'", tname));
                }
                let idx = terminals.len();
                terminals.push(TerminalDef {
                    name: tname.to_string(),
                    regex: tregex.to_string(),
                });
                term_index.insert(tname.to_string(), idx);
            }
        }
        Some(Json::Obj(pairs)) => {
            for (k, v) in pairs {
                let tregex = v
                    .as_str()
                    .ok_or_else(|| format!("token '{}' must map to a regex string", k))?;
                if term_index.contains_key(k) {
                    return Err(format!("duplicate token '{}'", k));
                }
                let idx = terminals.len();
                terminals.push(TerminalDef {
                    name: k.clone(),
                    regex: tregex.to_string(),
                });
                term_index.insert(k.clone(), idx);
            }
        }
        Some(_) => return Err("'tokens' must be an array or object".to_string()),
        None => {}
    }

    // -- rules ------------------------------------------------------------
    let rules_obj = match doc.get("rules") {
        Some(Json::Obj(pairs)) => pairs,
        _ => return Err("grammar requires a 'rules' object".to_string()),
    };

    let mut nonterminals: Vec<String> = Vec::new();
    let mut nonterm_index: HashMap<String, usize> = HashMap::new();
    for (lhs, _) in rules_obj {
        if nonterm_index.contains_key(lhs) {
            continue;
        }
        let idx = nonterminals.len();
        nonterminals.push(lhs.clone());
        nonterm_index.insert(lhs.clone(), idx);
    }

    let mut prods: Vec<Production> = Vec::new();
    for (lhs_name, alts) in rules_obj {
        let lhs = nonterm_index[lhs_name];
        let alt_arr = alts
            .as_array()
            .ok_or_else(|| format!("rule '{}' must be a list of alternatives", lhs_name))?;
        if alt_arr.is_empty() {
            return Err(format!("rule '{}' has no alternatives", lhs_name));
        }
        for alt in alt_arr {
            let sym_strs = alt
                .as_array()
                .ok_or_else(|| format!("alternative of '{}' must be a list of symbols", lhs_name))?;
            let mut rhs = Vec::with_capacity(sym_strs.len());
            for s in sym_strs {
                let sym_name = s
                    .as_str()
                    .ok_or_else(|| format!("symbol in '{}' must be a string", lhs_name))?;
                if let Some(&t) = term_index.get(sym_name) {
                    rhs.push(Sym::T(t));
                } else if let Some(&n) = nonterm_index.get(sym_name) {
                    rhs.push(Sym::N(n));
                } else {
                    return Err(format!(
                        "rule '{}' references unknown symbol '{}'",
                        lhs_name, sym_name
                    ));
                }
            }
            prods.push(Production { lhs, rhs });
        }
    }

    let start_name = doc
        .get("start")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "grammar requires a 'start' nonterminal".to_string())?;
    let start = *nonterm_index
        .get(start_name)
        .ok_or_else(|| format!("start symbol '{}' is not a declared rule", start_name))?;

    // -- extras / named tokens -------------------------------------------
    let mut extras = Vec::new();
    if let Some(Json::Arr(items)) = doc.get("extras") {
        for it in items {
            if let Some(n) = it.as_str() {
                match term_index.get(n) {
                    Some(&idx) => extras.push(idx),
                    None => return Err(format!("extra '{}' is not a token", n)),
                }
            }
        }
    }
    let mut named_tokens = vec![false; terminals.len()];
    if let Some(Json::Arr(items)) = doc.get("named_tokens") {
        for it in items {
            if let Some(n) = it.as_str() {
                match term_index.get(n) {
                    Some(&idx) => named_tokens[idx] = true,
                    None => return Err(format!("named_token '{}' is not a token", n)),
                }
            }
        }
    }

    // -- augment ----------------------------------------------------------
    // productions[0] must be the augmented rule S' -> start.
    let augmented = nonterminals.len();
    let mut productions = vec![Production {
        lhs: augmented,
        rhs: vec![Sym::N(start)],
    }];
    productions.extend(prods);

    Ok(Grammar {
        name,
        terminals,
        nonterminals,
        productions,
        start,
        extras,
        named_tokens,
        term_index,
        nonterm_index,
    })
}

/// The bundled toy grammar: a tidy JSON subset. Kept as a `const` string so the
/// crate can be exercised with zero I/O.
pub const JSON_SUBSET_GRAMMAR: &str = r#"{
  "name": "json-subset",
  "start": "document",
  "tokens": [
    {"name": "WHITESPACE", "regex": "\\s+"},
    {"name": "STRING",     "regex": "\"[^\"]*\""},
    {"name": "NUMBER",     "regex": "-?[0-9]+(\\.[0-9]+)?"},
    {"name": "LBRACE",     "regex": "\\{"},
    {"name": "RBRACE",     "regex": "\\}"},
    {"name": "LBRACK",     "regex": "\\["},
    {"name": "RBRACK",     "regex": "\\]"},
    {"name": "COLON",      "regex": ":"},
    {"name": "COMMA",      "regex": ","},
    {"name": "TRUE",       "regex": "true"},
    {"name": "FALSE",      "regex": "false"},
    {"name": "NULL",       "regex": "null"}
  ],
  "extras": ["WHITESPACE"],
  "named_tokens": ["STRING", "NUMBER", "TRUE", "FALSE", "NULL"],
  "rules": {
    "document": [["value"]],
    "value": [
      ["object"],
      ["array"],
      ["STRING"],
      ["NUMBER"],
      ["TRUE"],
      ["FALSE"],
      ["NULL"]
    ],
    "object": [
      ["LBRACE", "members", "RBRACE"],
      ["LBRACE", "RBRACE"]
    ],
    "members": [
      ["pair"],
      ["members", "COMMA", "pair"]
    ],
    "pair": [
      ["STRING", "COLON", "value"]
    ],
    "array": [
      ["LBRACK", "elements", "RBRACK"],
      ["LBRACK", "RBRACK"]
    ],
    "elements": [
      ["value"],
      ["elements", "COMMA", "value"]
    ]
  }
}"#;

/// Parse and build the bundled JSON-subset grammar.
pub fn json_subset() -> Grammar {
    let doc = crate::json::parse(JSON_SUBSET_GRAMMAR).expect("bundled grammar is valid JSON");
    from_json(&doc).expect("bundled grammar is well-formed")
}
