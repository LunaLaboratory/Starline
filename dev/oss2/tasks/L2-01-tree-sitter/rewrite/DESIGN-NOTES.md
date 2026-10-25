# DESIGN-NOTES — tsmini (Facet W, clean-room rewrite)

## Provenance & clean-room discipline

- **This crate is a clean-room reimplementation.** It is *inspired by*
  tree-sitter's public design (LR tables over a grammar, immutable CST with byte
  spans, edit-driven incremental reparse) but was written from scratch. No
  tree-sitter source was read or copied.
- **The reference clone was not available.** The task described a read-only
  tree-sitter reference at `agents/temp/oss2/clones/tree-sitter`, but that
  directory did not exist in this environment (only `llvm-project` is present).
  This does not affect clean-room validity — the point of the facet is to design
  independently, from textbook LR/GLR knowledge, not to transcribe upstream code.
- **Authoritative task documents were also absent.** `projects/software/oss2/BRIEF-COMMON.md`
  and `projects/software/oss2/tasks/L2-01-tree-sitter/BRIEF.md` do not exist in the repo (a
  sibling `cmdlog` entry shows the L2-01 clean-room subagent was launched, but
  the brief/clone were not provided). The scope implemented here follows the
  scope summary supplied operationally to this agent (SLR/LALR table generation,
  toy JSON-subset grammar, CST with spans, incremental edit API with node reuse,
  simple error recovery, tests for normal/error/boundary/incremental), the
  conventions of the sibling Facet W briefs (L2-03/L2-04), and the existing
  partial deliverables (below). This discrepancy is recorded here and in the
  final report for the supervisor (`akatsuki`) to reconcile.
- **Predecessor partial work was taken over.** A previous subagent was killed
  mid-work. This effort **continued** from its partial deliverables rather than
  restarting:
  - `Cargo.toml` (crate `tsmini`, MIT, no dependencies, six named test targets)
    — reused as-is, unchanged.
  - `src/json.rs` (dependency-free JSON reader) — reused as-is, unchanged.
  Both are original work under the same no-dependency, clean-room policy; they
  were treated as references/inspiration for style and kept, not rewritten.
  Everything else (`cst`, `regex`, `grammar`, `grammar_json`, `lexer`, `parser`,
  `incremental`, `lib`, and all six test files) was authored here.

## Architecture decisions

**1. JSON grammar files + a hand-written JSON reader.**
Grammar files are JSON so the crate needs no third-party crates. `json.rs`
(the predecessor's) loads them. Terminals carry regexes; nonterminals map to
alternatives; `extras` and `named_tokens` mirror tree-sitter's notions.

**2. Byte-based regex engine (Thompson NFA, leftmost-longest).**
Token matching needs *longest* match, and we want no backtracking blow-up.
A Thompson NFA simulation that tracks the furthest `Match` gives POSIX
leftmost-longest deterministically and runs in O(len × pattern). Working on
bytes keeps spans exact and copes with UTF-8 inside classes (`"[^"]*"`).

**3. SLR(1) *and* LALR(1).**
Both builders are provided. SLR keys reductions by FOLLOW; LALR is built by
constructing the LR(1) automaton and merging states with identical LR(0) cores.
The parser uses **LALR(1)** (more permissive). The bundled JSON-subset grammar
turns out to be conflict-free under both (27 states each) — asserted in tests.
Conflicts are detected and reported rather than silently ignored.

**4. CST as immutable `Rc<Node>` with byte spans.**
Immutability + `Rc` is what makes node reuse (structural sharing) possible.
`named` distinguishes grammar rules / named tokens from anonymous structural
leaves.

**5. Error recovery = bounded panic mode + span-splice.**
On an unexpected token we record a `SyntaxError`, skip tokens until the current
state can shift again (or EOF), and continue so the rest of the input parses.
Skipped regions become `ERROR` nodes spliced into the tree afterwards by span
containment. This is simpler than tree-sitter's error-cost automaton and does
not pop the stack to recover, but it is deterministic, always terminates, and
keeps untouched content parseable. Known limitation: a hard dead-end (e.g. an
unclosed bracket) yields a best-effort partial tree wrapped to span the input.

**6. Incremental = prefix reuse (identity sharing).**
`Edit` describes a byte-range replacement. On reparse, every node strictly
*before* the edit keeps the same span and bytes, so it is shared by `Rc`
identity; the edited region and everything after it is rebuilt with correct
shifted spans. We deliberately do **not** share nodes after the edit by identity
because an `Rc` carries its original (now stale) span — sharing it would corrupt
spans. (This exact bug was caught by the incremental tests during development
and is why the model is prefix-only.) This is a safe, correct subset of
tree-sitter's reuse; full parse-checkpoint reuse is out of scope.

## Testing

`cargo test` passes with **40 tests** (39 integration + 1 doc-test) and no
compiler warnings. Suites: `lexer_regex`, `grammar_tables`, `parse_basic`,
`error_recovery`, `incremental`, `boundary`.

## Environment notes (Windows + OneDrive + WSL)

- Built and tested in WSL; `python` on the Windows PATH is a broken Store stub,
  so Python (when needed) is invoked via its full path.
- The Japanese-character repo path sits inside OneDrive, which intermittently
  reports fresh writes as missing (files vanish from a plain `dir`/glob yet cargo
  still reads them). Writes must be verified after the fact; a couple of files
  had to be re-written for this reason. No data loss to tracked content resulted,
  but it slowed iteration.

## Known limitations / future work

- Single grammar (JSON subset); no grammar (`.js`) compatibility, no `merge`,
  `token`, `seq`, external scanners, or GLR/ambiguity handling.
- Error recovery is greedy single-state; no stack popping / cost-based recovery.
- Incremental reuse is prefix-only; no parse-checkpoint reuse or leading/trailing
  tree re-use around an internal edit.
- Regex supports a pragmatic subset (no backreferences, lookaround, or
  non-greedy quantifiers).
- `to_sexpr` shows all nodes including anonymous tokens (no field names; tsmini
  has no `$field`).
