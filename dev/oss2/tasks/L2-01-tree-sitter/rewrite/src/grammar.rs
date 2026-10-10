//! Grammar representation, FIRST/FOLLOW analysis, LR(0) automaton and
//! SLR(1) + LALR(1) parse-table construction.
//!
//! A [`Grammar`] is an ordinary **context-free grammar** in (almost) BNF:
//! terminals are described by regular expressions (consumed by the lexer) and
//! nonterminals by lists of alternatives. From a grammar we derive:
//!
//! - nullable / FIRST sets,
//! - FOLLOW sets,
//! - the canonical collection of LR(0) item sets,
//! - an **SLR(1)** action/goto table (reduce actions keyed by FOLLOW), and
//! - an **LALR(1)** table (built by constructing the LR(1) automaton and then
//!   merging states that share the same LR(0) core).
//!
//! The parser uses the LALR(1) table by default. SLR(1) is also produced so
//! callers can see where FOLLOW is too coarse (the grammar tables test).
//!
//! Conflicts are *detected and reported*, not silently ignored, so a grammar
//! author learns when a rule is neither SLR nor LALR.

use std::collections::{BTreeSet, HashMap, HashSet};

/// A grammar symbol: a terminal `T(i)`, a nonterminal `N(h)`, or the
/// end-of-input marker `End`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Sym {
    T(usize),
    N(usize),
    End,
}

/// A terminal: a name and the regular expression that recognises it.
#[derive(Clone, Debug)]
pub struct TerminalDef {
    pub name: String,
    pub regex: String,
}

/// A single production `lhs -> rhs`.
#[derive(Clone, Debug)]
pub struct Production {
    pub lhs: usize,
    pub rhs: Vec<Sym>,
}

/// A context-free grammar.
#[derive(Clone, Debug)]
pub struct Grammar {
    pub name: String,
    /// Terminals, indexed `0..n_terminals`. Token regexes live here.
    pub terminals: Vec<TerminalDef>,
    /// Nonterminal names. The augmented start symbol is **not** stored here;
    /// it has index `n_nonterminals()` and only appears in `productions[0]`.
    pub nonterminals: Vec<String>,
    /// All productions. `productions[0]` is the augmented `S' -> start`.
    pub productions: Vec<Production>,
    /// Index into `nonterminals` of the declared start symbol.
    pub start: usize,
    /// Terminal indices treated as "extras" (whitespace/comments skipped by the
    /// lexer and omitted from the tree).
    pub extras: Vec<usize>,
    /// By terminal index: whether the token is a "named" token (e.g. `NUMBER`).
    pub named_tokens: Vec<bool>,
    pub term_index: HashMap<String, usize>,
    pub nonterm_index: HashMap<String, usize>,
}

/// First / nullable / FOLLOW analysis results.
pub struct Sets {
    /// FIRST set per nonterminal; a terminal index, with `End` stored as the
    /// out-of-range index `n_terminals`.
    pub first: Vec<HashSet<usize>>,
    pub nullable: Vec<bool>,
    /// FOLLOW set per nonterminal; same `End == n_terminals` convention.
    pub follow: Vec<HashSet<usize>>,
    /// Number of terminals, i.e. the sentinel used for `End` in the sets.
    pub n_terminals: usize,
}

/// A parse-table action for a (state, terminal) cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Error,
    Shift(usize),
    Reduce(usize),
    Accept,
}

/// An LR parse table (valid for both SLR and LALR; the difference is only how
/// reduce actions were computed).
#[derive(Clone, Debug)]
pub struct ParseTable {
    /// `action[state][terminal]`; the `End` column has index `n_terminals`.
    pub action: Vec<Vec<Action>>,
    /// `goto[state][nonterminal]` = next state, or `usize::MAX` for no edge.
    pub goto: Vec<Vec<usize>>,
    pub start_state: usize,
    /// Conflict descriptions (empty when the grammar is unambiguous for this
    /// class of parser).
    pub conflicts: Vec<String>,
}

impl Grammar {
    pub fn n_terminals(&self) -> usize {
        self.terminals.len()
    }
    pub fn n_nonterminals(&self) -> usize {
        self.nonterminals.len()
    }
    pub fn terminal_name(&self, i: usize) -> &str {
        &self.terminals[i].name
    }
    pub fn nonterminal_name(&self, i: usize) -> &str {
        &self.nonterminals[i]
    }
    /// Index of the augmented start nonterminal `S'`.
    pub fn augmented(&self) -> usize {
        self.nonterminals.len()
    }

    /// lhs nonterminal -> production indices (for closure computations).
    fn by_lhs(&self) -> Vec<Vec<usize>> {
        let mut m = vec![Vec::new(); self.n_nonterminals()];
        for (i, p) in self.productions.iter().enumerate() {
            m[p.lhs].push(i);
        }
        m
    }

    // -- FIRST / nullable / FOLLOW ------------------------------------------

    pub fn compute_sets(&self) -> Sets {
        // Size FIRST/nullable/FOLLOW to cover every LHS that appears, including
        // the augmented start symbol (index `n_nonterminals()`).
        let nn = self
            .productions
            .iter()
            .map(|p| p.lhs)
            .max()
            .map_or(0, |m| m + 1);
        let nt = self.n_terminals();
        let mut first: Vec<HashSet<usize>> = vec![HashSet::new(); nn];
        let mut nullable = vec![false; nn];

        let mut changed = true;
        while changed {
            changed = false;
            for p in &self.productions {
                let lhs = p.lhs;
                let mut all_null = true;
                for sym in &p.rhs {
                    match sym {
                        Sym::T(t) => {
                            if first[lhs].insert(*t) {
                                changed = true;
                            }
                            all_null = false;
                            break;
                        }
                        Sym::End => {
                            if first[lhs].insert(nt) {
                                changed = true;
                            }
                            all_null = false;
                            break;
                        }
                        Sym::N(h) => {
                            for x in first[*h].clone() {
                                if first[lhs].insert(x) {
                                    changed = true;
                                }
                            }
                            if !nullable[*h] {
                                all_null = false;
                                break;
                            }
                        }
                    }
                }
                if all_null && !nullable[lhs] {
                    nullable[lhs] = true;
                    changed = true;
                }
            }
        }

        // FIRST of a symbol sequence, folding in `la` when the whole sequence
        // is nullable. `la` may itself be the End sentinel (`nt`).
        let first_of_seq = |seq: &[Sym], la: usize| -> (HashSet<usize>, bool) {
            let mut out = HashSet::new();
            for sym in seq {
                match sym {
                    Sym::T(t) => {
                        out.insert(*t);
                        return (out, false);
                    }
                    Sym::End => {
                        out.insert(nt);
                        return (out, false);
                    }
                    Sym::N(h) => {
                        for x in &first[*h] {
                            out.insert(*x);
                        }
                        if !nullable[*h] {
                            return (out, false);
                        }
                    }
                }
            }
            out.insert(la);
            (out, true)
        };

        let mut follow: Vec<HashSet<usize>> = vec![HashSet::new(); nn];
        follow[self.start].insert(nt); // End ∈ FOLLOW(start)
        changed = true;
        while changed {
            changed = false;
            for p in &self.productions {
                let lhs = p.lhs;
                for (i, sym) in p.rhs.iter().enumerate() {
                    if let Sym::N(b) = sym {
                        let (trailer, all_null) = first_of_seq(&p.rhs[i + 1..], nt);
                        for x in &trailer {
                            if follow[*b].insert(*x) {
                                changed = true;
                            }
                        }
                        if all_null {
                            for x in follow[lhs].clone() {
                                if follow[*b].insert(x) {
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        Sets {
            first,
            nullable,
            follow,
            n_terminals: nt,
        }
    }

    // -- LR(0) automaton ----------------------------------------------------

    /// Kernel item: (production index, dot position). The full item set is the
    /// closure.
    type Item = (usize, usize);

    fn closure0(&self, kernel: BTreeSet<Item>) -> BTreeSet<Item> {
        let mut closure: BTreeSet<Item> = kernel.clone();
        let mut stack: Vec<Item> = kernel.into_iter().collect();
        while let Some((prod, dot)) = stack.pop() {
            let rhs = &self.productions[prod].rhs;
            if dot < rhs.len() {
                if let Sym::N(b) = rhs[dot] {
                    for (i, p) in self.productions.iter().enumerate() {
                        if p.lhs == *b {
                            let it = (i, 0);
                            if closure.insert(it) {
                                stack.push(it);
                            }
                        }
                    }
                }
            }
        }
        closure
    }

    fn goto0(&self, items: &BTreeSet<Item>, sym: Sym) -> BTreeSet<Item> {
        let mut kernel = BTreeSet::new();
        for (prod, dot) in items {
            let rhs = &self.productions[*prod].rhs;
            if *dot < rhs.len() && rhs[*dot] == sym {
                kernel.insert((*prod, dot + 1));
            }
        }
        if kernel.is_empty() {
            kernel
        } else {
            self.closure0(kernel)
        }
    }

    /// The canonical collection of LR(0) item sets and the transition function.
    fn lr0(&self) -> (Vec<BTreeSet<Item>>, Vec<HashMap<Sym, usize>>) {
        let start = self.closure0({
            let mut s = BTreeSet::new();
            s.insert((0, 0));
            s
        });
        let mut states = vec![start.clone()];
        let mut index: HashMap<BTreeSet<Item>, usize> = HashMap::new();
        index.insert(start, 0);
        let mut trans: Vec<HashMap<Sym, usize>> = vec![HashMap::new()];

        let mut i = 0;
        while i < states.len() {
            // Collect transition symbols after the dot in this state.
            let mut syms: BTreeSet<Sym> = BTreeSet::new();
            for (prod, dot) in &states[i] {
                let rhs = &self.productions[*prod].rhs;
                if *dot < rhs.len() {
                    syms.insert(rhs[*dot]);
                }
            }
            for sym in syms {
                let next = self.goto0(&states[i], sym);
                if next.is_empty() {
                    continue;
                }
                let next_id = if let Some(&id) = index.get(&next) {
                    id
                } else {
                    let id = states.len();
                    states.push(next.clone());
                    trans.push(HashMap::new());
                    index.insert(next, id);
                    id
                };
                trans[i].insert(sym, next_id);
            }
            i += 1;
        }
        (states, trans)
    }

    // -- SLR(1) table -------------------------------------------------------

    pub fn slr_table(&self) -> ParseTable {
        let sets = self.compute_sets();
        let (states, trans) = self.lr0();
        self.build_slr(&sets, &states, &trans)
    }

    fn build_slr(
        &self,
        sets: &Sets,
        states: &[BTreeSet<(usize, usize)>],
        trans: &[HashMap<Sym, usize>],
    ) -> ParseTable {
        let ns = states.len();
        let nt = self.n_terminals();
        let nn = self.n_nonterminals();
        let mut action = vec![vec![Action::Error; nt + 1]; ns];
        let mut goto = vec![vec![usize::MAX; nn]; ns];
        let mut conflicts = Vec::new();

        for (s, items) in states.iter().enumerate() {
            for &(prod, dot) in items {
                let rhs = &self.productions[prod].rhs;
                if dot < rhs.len() {
                    match rhs[dot] {
                        Sym::T(t) => {
                            let dest = trans[s][&Sym::T(t)];
                            set_action(&mut action[s][t], Action::Shift(dest), s, t, "shift", &mut conflicts);
                        }
                        Sym::N(h) => {
                            if let Some(&dest) = trans[s].get(&Sym::N(h)) {
                                goto[s][h] = dest;
                            }
                        }
                        Sym::End => {}
                    }
                } else {
                    // Complete item.
                    let lhs = self.productions[prod].lhs;
                    if prod == 0 {
                        set_action(&mut action[s][nt], Action::Accept, s, nt, "accept", &mut conflicts);
                    } else {
                        for &t in &sets.follow[lhs] {
                            set_action(&mut action[s][t], Action::Reduce(prod), s, t, "reduce", &mut conflicts);
                        }
                    }
                }
            }
        }
        ParseTable {
            action,
            goto,
            start_state: 0,
            conflicts,
        }
    }

    // -- LALR(1) table ------------------------------------------------------

    // LR(1) item: (production index, dot position, lookahead terminal index;
    // End is `n_terminals`).
    type Item1 = (usize, usize, usize);

    fn closure1(&self, sets: &Sets, kernel: BTreeSet<Item1>) -> BTreeSet<Item1> {
        let by_lhs = self.by_lhs();
        let mut result = kernel;
        let mut stack: Vec<Item1> = result.iter().copied().collect();
        while let Some((prod, dot, la)) = stack.pop() {
            let rhs = &self.productions[prod].rhs;
            if dot < rhs.len() {
                if let Sym::N(b) = rhs[dot] {
                    let (trailer, _all_null) = self.first_of_seq1(sets, &rhs[dot + 1..], la);
                    for &p2 in &by_lhs[b] {
                        for &x in &trailer {
                            let it = (p2, 0, x);
                            if result.insert(it) {
                                stack.push(it);
                            }
                        }
                    }
                }
            }
        }
        result
    }

    fn first_of_seq1(&self, sets: &Sets, seq: &[Sym], la: usize) -> (HashSet<usize>, bool) {
        let nt = sets.n_terminals;
        let mut out = HashSet::new();
        for sym in seq {
            match sym {
                Sym::T(t) => {
                    out.insert(*t);
                    return (out, false);
                }
                Sym::End => {
                    out.insert(nt);
                    return (out, false);
                }
                Sym::N(h) => {
                    for x in &sets.first[*h] {
                        out.insert(*x);
                    }
                    if !sets.nullable[*h] {
                        return (out, false);
                    }
                }
            }
        }
        out.insert(la);
        (out, true)
    }

    fn goto1(&self, sets: &Sets, items: &BTreeSet<Item1>, sym: Sym) -> BTreeSet<Item1> {
        let mut kernel = BTreeSet::new();
        for (prod, dot, la) in items {
            let rhs = &self.productions[*prod].rhs;
            if *dot < rhs.len() && rhs[*dot] == sym {
                kernel.insert((*prod, dot + 1, *la));
            }
        }
        if kernel.is_empty() {
            kernel
        } else {
            self.closure1(sets, kernel)
        }
    }

    pub fn lalr_table(&self) -> ParseTable {
        let sets = self.compute_sets();
        let nt = sets.n_terminals;

        // Full LR(1) automaton.
        let start = {
            let mut k = BTreeSet::new();
            k.insert((0usize, 0usize, nt));
            self.closure1(&sets, k)
        };
        let mut states = vec![start.clone()];
        let mut index: HashMap<BTreeSet<Item1>, usize> = HashMap::new();
        index.insert(start, 0);
        let mut trans: Vec<HashMap<Sym, usize>> = vec![HashMap::new()];

        let mut i = 0;
        while i < states.len() {
            let mut syms: BTreeSet<Sym> = BTreeSet::new();
            for (prod, dot, _la) in &states[i] {
                let rhs = &self.productions[*prod].rhs;
                if *dot < rhs.len() {
                    syms.insert(rhs[*dot]);
                }
            }
            for sym in syms {
                let next = self.goto1(&sets, &states[i], sym);
                if next.is_empty() {
                    continue;
                }
                let next_id = if let Some(&id) = index.get(&next) {
                    id
                } else {
                    let id = states.len();
                    states.push(next.clone());
                    trans.push(HashMap::new());
                    index.insert(next, id);
                    id
                };
                trans[i].insert(sym, next_id);
            }
            i += 1;
        }

        // Merge LR(1) states that share the same LR(0) core (prod,dot set).
        type Core = BTreeSet<(usize, usize)>;
        let mut core_of: Vec<Core> = Vec::with_capacity(states.len());
        let mut core_index: HashMap<Core, usize> = HashMap::new();
        let mut merged: Vec<BTreeSet<Item1>> = Vec::new();
        for s in &states {
            let core: Core = s.iter().map(|&(p, d, _)| (p, d)).collect();
            let id = *core_index.entry(core.clone()).or_insert_with(|| {
                merged.push(BTreeSet::new());
                merged.len() - 1
            });
            for &(p, d, la) in s {
                merged[id].insert((p, d, la));
            }
            core_of.push(core);
        }
        let mut lalr_goto: HashMap<(usize, Sym), usize> = HashMap::new();
        for (s, tmap) in trans.iter().enumerate() {
            let from = core_index[&core_of[s]];
            for (&sym, &s2) in tmap {
                let to = core_index[&core_of[s2]];
                lalr_goto.insert((from, sym), to);
            }
        }

        // Build the table from merged states.
        let ms = merged.len();
        let nt2 = self.n_terminals();
        let nn = self.n_nonterminals();
        let mut action = vec![vec![Action::Error; nt2 + 1]; ms];
        let mut goto = vec![vec![usize::MAX; nn]; ms];
        let mut conflicts = Vec::new();

        for (s, items) in merged.iter().enumerate() {
            for &(prod, dot, la) in items {
                let rhs = &self.productions[prod].rhs;
                if dot < rhs.len() {
                    match rhs[dot] {
                        Sym::T(t) => {
                            let dest = lalr_goto[&(s, Sym::T(t))];
                            set_action(&mut action[s][t], Action::Shift(dest), s, t, "shift", &mut conflicts);
                        }
                        Sym::N(h) => {
                            if let Some(&dest) = lalr_goto.get(&(s, Sym::N(h))) {
                                goto[s][h] = dest;
                            }
                        }
                        Sym::End => {}
                    }
                } else {
                    if prod == 0 {
                        // Accept on End lookahead.
                        if la == nt2 {
                            set_action(&mut action[s][nt2], Action::Accept, s, nt2, "accept", &mut conflicts);
                        }
                    } else {
                        set_action(&mut action[s][la], Action::Reduce(prod), s, la, "reduce", &mut conflicts);
                    }
                }
            }
        }
        ParseTable {
            action,
            goto,
            start_state: 0,
            conflicts,
        }
    }

    /// Textual dump of a rule name for debugging.
    pub fn describe_prod(&self, prod: usize) -> String {
        let p = &self.productions[prod];
        let lhs = if p.lhs == self.augmented() {
            "S'".to_string()
        } else {
            self.nonterminals[p.lhs].clone()
        };
        let rhs: Vec<String> = p
            .rhs
            .iter()
            .map(|s| self.sym_name(*s))
            .collect();
        format!("{} -> {}", lhs, rhs.join(" "))
    }

    pub fn sym_name(&self, s: Sym) -> String {
        match s {
            Sym::T(t) => self.terminals[t].name.clone(),
            Sym::N(h) => {
                if h == self.augmented() {
                    "S'".to_string()
                } else {
                    self.nonterminals[h].clone()
                }
            }
            Sym::End => "END".to_string(),
        }
    }
}

/// Write an action into a cell, recording a conflict string if the cell already
/// holds a different action. Resolution keeps a deterministic action (shift over
/// reduce; lower production index over higher) so a single table remains usable.
fn set_action(cell: &mut Action, new: Action, state: usize, term: usize, kind: &str, conflicts: &mut Vec<String>) {
    if *cell == Action::Error {
        *cell = new;
        return;
    }
    if *cell == new {
        return;
    }
    conflicts.push(format!(
        "state {} terminal {}: {} conflicts with {:?}",
        state, term, kind, cell
    ));
    // Prefer shifting over reducing on shift/reduce conflicts.
    if let (Action::Reduce(_), Action::Shift(_)) = (*cell, new) {
        *cell = new;
    }
}
