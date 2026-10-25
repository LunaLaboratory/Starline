# DESIGN-NOTES — clean-room record

Task: **L2-06-oxc, facet W** (clean-room rewrite). Crate: `oxcmini`.
Repo root: `projects/software/oss2/tasks/L2-06-oxc/rewrite/`. Date of work: 2026-10-11 (UTC+9).

This file records **what was consulted** while writing the crate, so that a
reviewer can verify the clean-room claim in `LICENSE`. It is a working log, not
a bibliography of copied text: **no code was copied** from any project, and no
upstream repository was cloned for this facet.

## 1. What was *not* used

* **No `git clone` of oxc** (or of any other project) was performed for facet W.
  The brief allowed `--depth 1` clones for reading, but this implementation was
  written from the language specification and independent design, so cloning was
  unnecessary. (Facets R and S of the same task document the upstream code.)
* No file from `oxc`, `bumpalo`, `swc`, `rome`, `eslint`, `boa` or any other
  codebase was read into the editor, copied, translated or transliterated.
* No vendored source, no generated parser tables, no third-party crate
  dependency (the crate has **zero** dependencies).

## 2. What was used as input knowledge

| Source of knowledge | How it influenced the design |
| --- | --- |
| ECMAScript language specification (public, normative) | Operator precedence and associativity, restricted productions and the automatic-semicolon-insertion rules the lexer's `newline_before` flag supports, string escape sequences, numeric literal grammar, scoping rules (var vs block scoping, hoisting of function declarations), the semantics of `typeof` on an undeclared identifier, "logical" vs "binary" operator distinction, the fact that class *expression* names are bound inside the class body |
| General knowledge of bump-pointer allocators (textbook pattern) | Cursor + chunk model, per-chunk `Layout` for cheap deallocation, geometric chunk growth, dedicated chunks for large requests, alignment by rounding the cursor up |
| The publicly documented *API shape* of arena crates in the Rust ecosystem (`alloc`, `alloc_str`, `alloc_slice`, "deallocation is a no-op") | Guided naming of this crate's own API only. No code involved |
| General knowledge of recursive-descent parsers | Precedence climbing, speculative parse with cursor checkpoint/rollback for arrows, the need for a depth limit to avoid stack exhaustion |
| General knowledge of lint engines (rule objects + visitor) | The `Rule` trait shape, severity levels, diagnostics with position + rule name, a walker shared by all rules |
| ESLint rule *definitions* (`no-debugger`, `eqeqeq`, `no-unused-vars`) as documented behaviour | What the three rules mean, including the `== null` exception convention and the `_`-prefixed "intentionally unused" convention |

Nothing on that list is code. All structure, naming, messages and behaviour
decisions in `src/` are original work; where a rule's *meaning* was taken from
documented behaviour, the wording of the diagnostics is original.

## 3. Design decisions worth recording

1. **Arena references instead of `Box`.** The AST holds `&'a T`, which keeps the
   enums small and guarantees the tree is freed in one `dealloc` per chunk.
   The cost is that the parser must be given the arena up front
   (`parse(arena, source)`), which is exactly the ergonomics oxc-style parser
   crates are known for.
2. **All tokens materialised.** Arrow functions need arbitrary lookahead; a
   token vector turns that into `pos = checkpoint`.
3. **Semantics as a separate, queryable structure.** `Semantic` exposes
   `unresolved()`, `unused_symbols()` and `resolve()`, so the linter rules stay
   declarative and callers (the CLI) can reuse the same information.
4. **Read/write counters instead of a single "referenced" flag.** Needed
   because a write-only binding is unused in the `no-unused-vars-lite` sense.
5. **Explicit rejection of unsupported syntax.** `for…of`, `await`, `yield`,
   regex, template substitutions and `BigInt` produce clear errors rather than
   a silent mis-parse; this was verified by tests that assert the exact message.
6. **Restricted ASI instead of full ASI.** Full ASI is a notorious source of
   subtle bugs; the three cases implemented cover all realistic inputs in the
   supported subset, and the limitation is documented in `README.md`/`SPEC.md`.
7. **Bulk free is tested, not assumed.** `src/arena.rs` counts the chunks it
   releases and the unit tests assert that dropping or resetting an arena frees
   every chunk it created.
8. **`MAX_NESTING_DEPTH`.** Chosen as 128 after observing a stack overflow at
   ~2000 nested parentheses in a debug build; the parser now reports an error
   instead of crashing (there are tests for both sides of the limit).

## 4. Bugs found and fixed during development (kept for the record)

These were found by the test suite written alongside the crate; the tests remain
in place:

* The new-chunk path in `alloc_layout` initially returned the chunk base without
  advancing the cursor, so the first two allocations aliased each other. Caught
  by `values_survive_many_chunk_boundaries`.
* `for (let i = 0; …)` declared `i` in the enclosing scope (the hoisting pass
  treated every `for`-head declarator as a `var`). Fixed: only `var` hoists, and
  `let`/`const` declarators are bound in the head scope.
* Class member *methods* are not bindings, so `no-unused-vars-lite` reports
  neither method names nor field names — the test now documents that only
  parameters and local bindings are reported.
* A class *expression* name is bound twice; the inner binding needed its own
  `BindingKind::ClassName` so it is not reported as unused.

## 5. Similarity review

No line of `src/` is derived from another project's source. The public API names
mirror common arena-crate *conventions* (`alloc`, `alloc_str`, `alloc_slice`),
which is documented above and in `LICENSE`. If a reviewer finds a specific line
that looks derived, stop and raise it rather than patch over it.
