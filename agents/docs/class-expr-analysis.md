# ClassExpression failures — analysis (Agent shiori, 2026/10/26)

## Summary

- Analysis only. No engine source modified.
- 8 failing Test262 cases mention `ClassExpression`, all with the same root cause:
  `bang-engine` parser does not convert oxc `Expression::ClassExpression` into the Bang AST.
- Failure type: **parse-time unsupported node** (`未対応の式: ClassExpression(...)`), before execution.
- Class declarations are also unsupported (`Statement::ClassDeclaration` is not handled), but those are a separate, larger feature and are not part of these 8 failures (one unrelated `ClassDeclaration` failure exists in `static-init-await-binding-valid.js`).
- Bang already has the runtime machinery needed for the *value* of a class expression (constructor function + prototype + `new` + `instanceof`), so a class expression can be lowered to a constructor function. What is missing is the AST variant and parser/compiler plumbing.

## Failing tests (8)

All from `test262-log.md` (baseline 1058 pass / 177 fail / 485 skip):

1. `test/language/statements/try/dstr/ary-ptrn-elem-id-init-fn-name-class.js`
2. `test/language/statements/try/dstr/obj-ptrn-id-init-fn-name-class.js`
3. `test/language/statements/for-of/dstr/let-obj-ptrn-id-init-fn-name-class.js`
4. `test/language/statements/for-of/dstr/const-obj-ptrn-id-init-fn-name-class.js`
5. `test/language/statements/for-of/dstr/var-obj-ptrn-id-init-fn-name-class.js`
6. `test/language/statements/for-of/dstr/let-ary-ptrn-elem-id-init-fn-name-class.js`
7. `test/language/statements/for-of/dstr/var-ary-ptrn-elem-id-init-fn-name-class.js`
8. `test/language/statements/for-of/dstr/const-ary-ptrn-id-init-fn-name-class.js` (listed in log as `const-ary-ptrn-elem-id-init-fn-name-class.js`)

Observed error for all 8:

```
bang error: 未対応の式: ClassExpression(Class { ... body: ClassBody { body: Vec([]) }, type: ClassExpression, ... })
```

Classification:

| # | Context | Pattern kind | Failure stage | Cause |
|---|---------|--------------|---------------|-------|
| 1-2 | `try` destructuring | array / object | parse (convert_expr) | `ClassExpression` unhandled |
| 3-8 | `for-of` destructuring | array / object, `let`/`const`/`var` | parse (convert_expr) | `ClassExpression` unhandled |

All 8 use an **empty class body** (`ClassBody { body: Vec([]) }`) as a default initializer, and exercise function/class **name inference** from a destructuring binding.

## Root cause

### Parser (`dev/bang-runtime/crates/bang-engine/src/parser.rs`)

- `convert_expr()` (line ~799) has arms for `FunctionExpression`, `ArrowFunctionExpression`, `ObjectExpression`, etc., but **no arm for `Expression::ClassExpression`**. It falls through to:
  ```rust
  other => Err(format!("未対応の式: {other:?}"))
  ```
- `convert_stmt()` has no `Statement::ClassDeclaration` arm either (falls to `未対応の文`), but that path is not exercised by these 8 tests.
- `convert_stmt_maybe_ts()` likewise has no class handling.

### AST (`dev/bang-runtime/crates/bang-engine/src/ast.rs`)

- `Expr` enum has no `Class` variant. There is `Expr::Function` and `Expr::Arrow`, but nothing representing a class expression.
- `Stmt` has no `Class` / `ClassDecl` variant.

### Compiler (`dev/bang-runtime/crates/bang-engine/src/compiler.rs`)

- `compile_expr()` and `compile_stmt()` have no class case.
- Name inference (`infer_function_name`, ~line 693) handles `Expr::Function` (anonymous -> named) and `Expr::Arrow` (converted to `Function`), but not classes. Class expressions also participate in name inference from variable/property/destructuring bindings, so this must be extended.

### VM (`dev/bang-runtime/crates/bang-engine/src/vm.rs`) — existing support

Already sufficient for the *value* of a (method-free, non-inheriting) class expression:

- `Op::MakeFunction` creates a function object with an entry in `fn_protos` (its `prototype` object), with `constructor` back-pointer.
- `new F(args)` creates an object whose `__proto__` is `F.prototype` (`do_new`).
- `F.prototype` is readable (`get_member` on `Value::Func`).
- `instanceof` walks the `fn_protos` / `__proto__` chain.
- Function objects expose `name` from `FuncData`.
- Object property reads traverse `__proto__`.

Gaps that matter only for fuller class support (not for these 8 empty-class tests):

- `set_member` on `Value::Func` is unsupported (throws `TypeError`). Static methods/fields on a class constructor cannot be stored via member assignment.
- Object literal method shorthand / getters / setters are not supported (`ObjectExpression` rejects `PropertyKind != Init`).
- `super`, heritage, private `#fields`, class fields, static blocks are entirely absent.

## Proposed fix design

### 1. AST (`ast.rs`)

Add a class expression variant, mirroring `Expr::Function` but carrying class-specific structure:

```rust
Expr::Class {
    name: String,                 // id name or "<anonymous>"
    heritage: Option<Box<Expr>>,   // extends expression (None for these tests)
    constructor_params: Vec<String>,
    constructor_body: Vec<Stmt>,
    methods: Vec<ClassMethod>,     // instance + static methods
    static_blocks: Vec<Vec<Stmt>>, // ES2022 static {}
}
```

with a helper:

```rust
pub struct ClassMethod {
    pub key: String,              // property name (computed keys later)
    pub computed: bool,
    pub static_: bool,
    pub kind: ClassMethodKind,    // Constructor / Method / Get / Set
    pub function: Box<Expr>,       // Expr::Function
}
```

(If a lighter change is preferred, empty classes can be desugared directly to `Expr::Function { name, params: vec![], body: vec![], is_generator: false }` in the parser; that is enough to make the 8 listed tests pass, but leaves no room for methods.)

### 2. Parser (`parser.rs`)

Add to `convert_expr()`:

```rust
Expression::ClassExpression(c) => convert_class_expr(c),
```

`convert_class_expr` should:

- Determine `name`: `c.id.map(|id| id.name.to_string()).unwrap_or_else(|| "<anonymous>".to_string())`.
- Convert `heritage` via `convert_expr` when `Some`.
- Walk `c.body.body` (`ClassElement`):
  - `MethodDefinition(md)`:
    - If `md.kind == Constructor`: use its `value` (oxc `Function`) as constructor params/body.
    - Else convert `md.value` (Function) with `convert_params`/`convert_body` into `Expr::Function`, record as method with `md.key`, `md.static`, `md.kind`.
  - `PropertyDefinition(pd)`: field initializer (can be deferred / error for now).
  - `StaticBlock(sb)`: collect body statements (deferred).
  - `TSIndexSignature` / TS members: skip in JS mode, error in strict TS mode if desired.
- Reject `abstract` / `declare` in JS execution (or skip for TS type-only) consistently with existing handling.
- Convert computed keys via `convert_expr` where `md.computed`.

Also optionally add `Statement::ClassDeclaration` handling; however the existing parse test `unsupported_syntax_is_error` asserts `class A {}` is an error. If declarations are to be supported, that test must be updated in the same change. For the scope of these 8 failures, keep declarations unsupported.

### 3. Compiler (`compiler.rs`)

Lower `Expr::Class` to a constructor function plus prototype assignment:

1. Compile constructor as `Expr::Function` (`MakeFunction`) -> constructor value on stack.
2. For each instance method: compile its function, then assign to `constructor.prototype.<key>`:
   - read `prototype` (Func property, already supported),
   - the prototype is an `Obj`, so `set_member` on it is supported.
3. For static methods: either
   - add a `props` map to the heap function cell and handle `get_member`/`set_member` for `Value::Func` (recommended), or
   - store statics in a side table keyed by heap index.
4. Heritage (`extends Super`):
   - compile `Super` expression,
   - set `constructor.__proto__`? Bang's Func values do not store `__proto__` currently; instance `__proto__` is set only in `do_new`. For static inheritance and `super` calls, additional VM support is needed. This is beyond the 8 empty-class tests.
5. Fields/initializers: compile as assignments in constructor body (`this.x = init`), reusing existing member assignment on `this` (an Obj).
6. Name inference: extend `infer_function_name`:
   ```rust
   Expr::Class { name, .. } if name == "<anonymous>" => { name = binding_name; ... }
   ```
   Class expressions (like functions) receive their name from the binding in `var C = class {}`, member assignment, and destructuring defaults. The existing call sites in `compile_pattern_binding` (Default arm) and `compile_assign` (`AssignTarget::Var`) already invoke `infer_function_name`, so extending the match is sufficient.

### 4. VM changes (only if statics / heritage are wanted)

- Add property storage to function objects: extend the heap function cell (or a parallel `HashMap<u32, BTreeMap<String, Value>>`) and handle `get_member`/`set_member` for `Value::Func` before throwing `TypeError`.
- For `super` calls inside methods, Bang would need a way to reference the superclass constructor/prototype; this requires lexical `super` binding and is a larger feature.

### 5. Minimal change to make the 8 tests pass

Because all 8 use empty classes, the smallest coherent fix is:

- Parser: convert `Expression::ClassExpression(c)` to
  ```rust
  Expr::Function {
      name: c.id.map(...).unwrap_or("<anonymous>".to_string()),
      params: vec![],
      body: vec![],
      is_generator: false,
  }
  ```
  ignoring methods/heritage (none present in these tests).
- Compiler: no change needed for empty classes; `infer_function_name` already handles `Expr::Function`.

This would move all 8 from parse errors to passing (subject to the class-name assertion in the tests), without touching VM or compiler. The fuller design above is the path to general class support.

## Scope / effort estimate

- Minimal (8 tests): parser only, ~20 lines.
- Name inference correctness: parser change + existing `infer_function_name` arm already covers `Expr::Function`.
- General class support: AST + parser + compiler lowering + VM static-property support + heritage + fields + tests; multi-session feature (consistent with `ES2022.md` marking classes `[ ]`).

## Notes / constraints

- Do not break `crates/bang-engine/tests/parse.rs::unsupported_syntax_is_error`, which asserts `class A {}` (declaration) is still an error. Keep declaration conversion unimplemented unless that test is deliberately updated.
- These 8 failures are independent of the other open buckets (`undefined !== null`, generator error paths, getter/setter, arguments, WithStatement). Fixing class expressions does not affect them.