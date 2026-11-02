# SM-6 Annex B: Block-Level FunctionDeclaration Semantics (Research)

Scope: research document only. No engine source changes.
Target runtime: Bang! (`dev/bang-runtime`), ES2022-ish web-browser host.

## 1. What is Annex B in ECMAScript?

- ECMAScript's main body specifies the "strict" and standard semantics.
- **Annex B (normative, optional)**: "Additional ECMAScript Features for Web Browsers".
- Content is normative **but optional** for non-browser hosts; required for web browsers.
- Features in Annex B have undesirable characteristics and exist for legacy web-compat.
- Annex B.3.x covers additional **syntax/semantics** for web browsers, including:
  - B.3.2 `__proto__` property
  - B.3.3 Block-Level Function Declarations Web Legacy Compatibility Semantics
  - B.3.4 (labeled FunctionDeclarations)
  - B.3.5 (HTML-like comments)
  - B.3.6 `caller`/`arguments` legacy access (separate SM-4F task)
- Hosts that are not browsers may opt out, but Bang targets web-compat behavior, so Annex B applies when conditions hold.

## 2. Block-level function declarations: strict vs sloppy

### Strict mode

- A `FunctionDeclaration` directly inside a block statement is **block-scoped** (lexical).
- No hoisting out of the block: the binding lives in the block's declarative environment.
- No creation of a binding in the enclosing function/global scope.
- `eval` does not introduce new bindings into surrounding scope in strict mode.
- Annex B does **not** apply in strict mode, so statement-position function declarations (e.g. inside `if`/`while`/`for` bodies) are `SyntaxError` (see `sm3-early-errors.md` 3.8).

### Sloppy (non-strict) mode

- Annex B.3.3 "Block-Level Function Declarations Web Legacy Compatibility Semantics" applies (when host is web browser / supports it).
- A block-level function declaration is treated as **both**:
  - a lexical binding in the block scope (like `let`), AND
  - a var binding in the enclosing function/global scope (hoisted), synchronized at the declaration point.
- Informally: "let AND var at the same time".

## 3. Conditions for Annex B to apply

Annex B.3.3 applies only when ALL of the following hold:

1. Host is a web browser (or otherwise supports Block-Level Function Declarations Web Legacy Compatibility Semantics). Bang: yes (web-compat target).
2. Code is **non-strict** (sloppy mode). Strict mode disables Annex B entirely.
3. The function declaration is **directly contained** in the `StatementList` of a `Block`, `CaseClause`, or `DefaultClause` (i.e., a block-level declaration, not an arbitrary statement position? Note: Annex B grammar also permits FunctionDeclaration as a Statement in sloppy mode for web compat; but the hoisting semantics of B.3.3 specifically target block/case/default clause containment).
4. The block is contained (transitively) in a function body or script/module top-level body (`body Contains x`).
5. Not inside a class body: class bodies are always strict mode code, so Annex B never applies there.
6. Not in module code: modules are strict mode code, so Annex B does not apply.

Additional notes:
- The hoisting is to the **nearest enclosing function** environment (or global/script environment), not to block scope's outer lexical env if that differs (function vs global).
- `eval` interaction: in sloppy mode, `eval` may introduce bindings; Annex B function declarations inside eval'd code follow sloppy rules.

## 4. Precise semantics (Annex B.3.3)

High-level algorithm (conceptual):

For a sloppy script/function body, at instantiation time:

1. Collect `declaredFunctionNames` / `declaredVarNames` etc. as usual.
2. If strict is false and host supports web-legacy compat, then for each `FunctionDeclaration` directly contained in the StatementList of any Block/CaseClause/DefaultClause `x` such that body Contains `x`:
   - Let `F` be the function object created for that declaration.
   - Create a **mutable binding** in the enclosing function/global variable environment for the function name (if not already present), initialized to `undefined` (var semantics), UNLESS the name is already a lexical binding in that scope (then skip? implementation-defined edge).
   - The block's own lexical environment gets its own binding initialized to `F` at block entry (let semantics, TDZ-less for function decls).
   - At the point where the declaration is evaluated (block execution reaches it), synchronize: set the enclosing (var) binding to the block binding's current value (i.e., `(var) name = (let) name`).
3. Because the block binding is `let`-like, closures created inside the block capture the block binding; closures created outside capture the var binding.

The "let AND var" duality yields the surprising example (from dev.to / TC39):

```js
var a = -1;
(function () {
  const printOuter = () => console.log(a);
  {
    const printInner = () => console.log(a);
    printOuter(); // outer: undefined  (var binding not yet synced)
    printInner(); // inner: function a(){} (block binding hoisted)
    a = 1;
    printOuter(); // outer: undefined
    printInner(); // inner: 1
    function a() {} // sync point: (var) a = (let) a
    printOuter(); // outer: 1
    printInner(); // inner: 1
    a = 2;
    printOuter(); // outer: 1  (var binding was synced to 1, not following later)
    printInner(); // inner: 2
  }
})();
console.log('outermost:', a); // outermost: -1
```

In strict mode, all `outer:` would be `-1` (no var binding; block binding only).

## 5. Interaction with existing BFH (Block-level FunctionDeclaration Hoisting)

Bang's compiler currently implements **BFH**: at block entry, for each `Stmt::Function` directly in the block body, it emits `MakeFunction`, `DeclareVar`, `StoreVar` into the **current** (block) environment (see `compiler.rs` ~740-760). The function is also skipped during normal statement compilation.

Relation to Annex B:

- Bang's BFH makes the function available throughout the block (block-scoped hoisting) — this matches strict-mode block-scoped function declaration semantics (no TDZ).
- However, Bang's BFH does **not** create a separate binding in the enclosing function/global scope, nor does it synchronize var/let bindings. Therefore it currently implements only the **block-scoped half** of Annex B, not the web-legacy **var half**.
- In sloppy mode, to be spec-compliant, Bang would need:
  - block-scoped binding (already via BFH `DeclareVar`/`StoreVar` in block env), AND
  - an enclosing-scope var binding created at function/global instantiation, initialized `undefined`, AND
  - a sync assignment at the declaration's evaluation point setting enclosing var = block binding.
- In strict mode, only the block-scoped binding is needed; Annex B var hoisting must NOT happen.
- Bang's strict-mode tracking (SM-3) now exists; the compiler can gate the var-half of Annex B on `!is_strict` context.

### Key differences summary

| Aspect | Strict mode | Sloppy mode (Annex B) |
|--------|-------------|-----------------------|
| Block binding | yes (block scope) | yes (block scope) |
| Enclosing var binding | no | yes (hoisted, init undefined) |
| Sync at decl point | n/a | yes: outer = inner |
| Closures inside block | capture block binding | capture block binding |
| Closures outside block | cannot see name | see var binding (undefined until sync) |
| Statement-position decls | SyntaxError | allowed (web compat) |

## 6. Implementation planning notes (Bang, future)

- Add strictness awareness to block compilation: gate Annex B var-half on enclosing strict flag.
- Environment model: need to distinguish block declarative env vs enclosing function/global var env; BFH currently uses block env only.
- Sync point: compiler must emit, at the position of the original `function` declaration inside the block, an assignment to the enclosing var binding (if not shadowed by a lexical decl of same name in enclosing scope).
- Name collision rules: if the same name is a lexical (`let`/`const`/`class`) in the enclosing function/global scope, Annex B skips creating the var binding (to avoid duplicate declaration errors). Need check `lexical_decl_names` overlap.
- Case/default clauses: Annex B also covers function decls directly in `case`/`default` statement lists; Bang's switch compilation should apply same hoisting if/when block scoping is extended there.
- No changes made in this research task (docs only).

## 7. References

- ECMA-262 Annex B (normative, optional): "Additional ECMAScript Features for Web Browsers", section B.3.3 "Block-Level Function Declarations Web Legacy Compatibility Semantics".
- MDN: Strict mode — "Block-scoped function declarations".
- dev.to: "Tales from Ecma's Crypt: Annex B.3.3" (Ross Kirsling).
- StackOverflow: "precise semantics of block-level functions in ES6".
- Bang internal: `agents/docs/sm3-early-errors.md` (3.8), `agents/docs/strict-sloppy-audit.md`, `dev/bang-runtime/crates/bang-engine/src/compiler.rs` (BFH ~740).
