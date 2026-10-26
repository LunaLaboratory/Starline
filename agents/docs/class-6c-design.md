# Phase 6C — Class Methods & Accessors: Detailed Design

Agent: [yomogi](v1)
Worktree: `analysis/class-6c-design` (branch `analysis/class-6c-design`)
Base commit: `9e1660c` (Phase 6B heritage merged; 1107 pass / 128 fail / 485 skip, cargo 186 green)
Scope: **design only**. No engine source modified.
Dependencies: `agents/docs/class-expr-analysis.md`, `agents/docs/getter-setter-analysis.md`, `agents/docs/getter-setter-design.md`.

## 0. Goals and constraints

- Support class **methods** (ordinary + constructor) and **accessors** (get/set) on class expressions, with correct placement (instance → `C.prototype`, static → `C`), `this` binding, prototype-chain lookup, and override.
- Reuse the existing Getter/Setter property model (Option A `Property::Data`/`Property::Accessor`) and accessor machinery (`define_accessor`/`sync_call_value`).
- Prepare `[[HomeObject]]` on method functions for future `super` resolution (Phase 6D+).
- Preserve existing test baselines; no regressions.
- No engine source changes in this phase (design + test plan only).

## 1. Current state (Phase 6B)

`Expr::Class` already exists (see `class-expr-analysis.md` §1):

```rust
Expr::Class {
    name: String,
    heritage: Option<Box<Expr>>,
    constructor_params: Vec<String>,
    constructor_body: Vec<Stmt>,
    methods: Vec<ClassMethod>,
    static_blocks: Vec<Vec<Stmt>>,
}
```

with

```rust
pub struct ClassMethod {
    pub key: String,
    pub computed: bool,
    pub static_: bool,
    pub kind: ClassMethodKind,   // Constructor / Method / Get / Set (existing)
    pub function: Box<Expr>,      // Expr::Function
}
```

Compiler lowers `Expr::Class`: `MakeFunction` for constructor; instance methods assigned to prototype via `SetProp`; heritage sets `Derived.prototype.__proto__ = Base.prototype` and `Derived.__proto__ = Base`.

Phase 6C refines this into a **common `ClassElement` representation**, distinguishes `MethodKind::Constructor` from ordinary methods, adds accessor integration, computed-key evaluation order, duplicate handling, and HomeObject storage.

## 2. AST changes

### 2.1 Common ClassElement representation

Replace `ClassMethod` with a unified `ClassElement`:

```rust
// ast.rs
pub enum ClassElement {
    Method {
        kind: MethodKind,        // Ordinary | Constructor
        is_static: bool,
        key: PropertyKey,
        function: Box<Expr>,      // Expr::Function
    },
    Accessor {
        kind: AccessorKind,      // Get | Set
        is_static: bool,
        key: PropertyKey,
        function: Box<Expr>,      // Expr::Function (getter/setter)
    },
}

pub enum MethodKind {
    Ordinary,
    Constructor,
}

pub enum AccessorKind {
    Get,
    Set,
}

pub enum PropertyKey {
    Static(String),              // identifier / string / numeric literal key
    Computed(Box<Expr>),         // [expr]
    Private(String),             // #name  (parsed but not lowered in 6C; reserved)
}
```

`Expr::Class` becomes:

```rust
Expr::Class {
    name: String,
    heritage: Option<Box<Expr>>,
    elements: Vec<ClassElement>,   // replaces methods/static_blocks split
}
```

Rationale for unifying:
- Single ordered list preserves **source definition order**, which is required for duplicate handling (§8) and computed-key evaluation (§7).
- `MethodKind::Constructor` distinguishes the constructor from ordinary methods without a separate field.
- Accessors share the same placement rules as methods (§3), differing only in the define path (accessor vs data).

Migration note: existing `methods: Vec<ClassMethod>` + `static_blocks` are folded into `elements`. `static_blocks` (ES2022) remain out of scope for 6C (§12) but the variant shape leaves room.

### 2.2 PropertyKey vs existing PropKey

Reuse the `PropKey { Static(String), Computed(Expr) }` introduced by getter/setter design (§3 of that doc) for object literals, but extend with `Private`. For 6C, only `Static` and `Computed` are lowered; `Private` is parsed-and-rejected at compile time (or skipped) until private fields land.

## 3. Placement rules

| Element | Target object |
|---|---|
| Instance method (Ordinary/Constructor? no — constructor is special) | `C.prototype` via `SetProp` (data property, writable:false? configurable:true? see §6) |
| Instance accessor (Get/Set) | `C.prototype` via `DefineAccessor` (accessor property) |
| Static method (Ordinary) | `C` (constructor function) via new func-property storage (§5) or `SetProp` on `C` |
| Static accessor (Get/Set) | `C` via `DefineAccessor` on `C` |

Constructor is **not** placed on the prototype; it **is** `C` itself (the function object created by `MakeFunction`).

## 4. Parser changes

`convert_class_expr` walks `c.body.body` (`ClassElement` in oxc) in source order and emits one `ClassElement` per supported member:

- `MethodDefinition(md)`:
  - Determine `is_static = md.r#static`.
  - Determine `kind`:
    - `md.kind == Constructor` → `MethodKind::Constructor` (must be instance; static constructor is a syntax error).
    - else → `MethodKind::Ordinary`.
  - `key`:
    - if `md.computed`: `PropertyKey::Computed(convert_expr(md.key))`
    - else if key is identifier: `PropertyKey::Static(name)`
    - else if private name (`#x`): `PropertyKey::Private(name)` (reserved).
  - `function`: convert `md.value` (oxc Function) via existing `convert_function` → `Expr::Function`. For constructor, params/body come from this function.
- `PropertyDefinition(pd)` (class fields): **out of scope** (§12). Parser may either skip with a warning or error. Recommendation: error `unsupported class element: field` to avoid silent drops.
- `StaticBlock(sb)`: **out of scope**. Collect into `static_blocks` is already represented; for 6C, error or skip. Recommendation: skip (no-op) with TODO, since static blocks are Phase 6E.
- `TSIndexSignature` / TS members: skip in JS mode (consistent with existing handling).

Computed keys: `convert_expr` on the key expression (already supported for computed object keys).

Name inference: class expressions receive names from binding context exactly like function expressions; extend `infer_function_name` with `Expr::Class` arm (§9).

Declaration (`Statement::ClassDeclaration`): remain unsupported in 6C (keep `unsupported_syntax_is_error` test). Class expressions only.

## 5. Compiler lowering

Lower `Expr::Class` in `compile_expr`:

```
// 1. Evaluate heritage (if any) -> push super constructor (or Undefined)
if heritage Some(h): compile h
else: push Undefined

// 2. Create constructor function
//    - If an element with MethodKind::Constructor exists, use its function params/body.
//    - Else synthesize constructor: params=(), body=[] (default constructor).
//    For derived classes, default constructor calls super(...args) — out of scope for 6C? 
//    Note: super() is Phase 6D. For 6C, derived default constructor is empty (limitation documented).
compile constructor as Expr::Function  -> MakeFunction -> C on stack

// 3. Set name (already in FuncData from parser; name inference handles anonymous)
// 4. Heritage wiring (reuse Phase 6B):
//    if super present:
//       set C.__proto__ = super   (func property storage or side table)
//       (prototype proto wiring done in step 5)
//
// 5. Create prototype object:
//    proto = NewObject(0)  (or reuse C.prototype from MakeFunction)
//    Actually MakeFunction already allocates fn_protos[C] = prototype object with constructor back-pointer.
//    So C.prototype exists. Use it.
//
// 6. Heritage prototype chain:
//    if super present:
//       super_proto = get_member(super, "prototype", super)   // or super.prototype
//       set proto.__proto__ = super_proto   (SetProp on proto object)
//
// 7. For each element in source order:
//    a. Evaluate computed key if PropertyKey::Computed(expr) -> push key value
//       (static keys push their string literal)
//    b. Evaluate the method function expression -> push fn value
//       (MakeFunction; name already set)
//    c. Store [[HomeObject]]:
//       - For instance elements: home = proto (the prototype object)
//       - For static elements: home = C (the constructor)
//       set on fn metadata (§10)
//    d. Placement:
//       - MethodKind::Constructor: skip (already C)
//       - Ordinary method (instance): SetProp(proto, key, fn)   [data property]
//       - Ordinary method (static): set func property on C (§5.1)
//       - Accessor Get (instance): DefineAccessor(proto, key, Get, fn)
//       - Accessor Set (instance): DefineAccessor(proto, key, Set, fn)
//       - Accessor Get/Set (static): DefineAccessor(C, key, kind, fn) on func property storage
//
// 8. Return C
```

Notes:
- Computed key evaluation order: key expression is evaluated **before** the method function value expression? Per spec, class element evaluation evaluates the key first, then the value (function). Also heritage is evaluated before the class body. Within the body, elements are evaluated in source order, each: key → value. Document and implement in that order (§7).
- `DefineAccessor` op: reuse from getter/setter design (Op::ObjDefAccessor / dedicated VM helper). For func-target (static on C), need accessor storage on func objects (§5.1) OR desugar to `Object.defineProperty(C, key, {get/set})`. Recommendation: desugar static accessors to `Object.defineProperty` calls using the built-in, avoiding new func-property storage for accessors. Static methods, however, need storage on C (§5.1).

### 5.1 Static method storage on constructor function

Current limitation: `set_member` on `Value::Func` throws `TypeError` (class-expr-analysis §4). For static methods/accessors on `C`, we need either:
- (A) Add property storage to function objects (parallel map `HashMap<u32, BTreeMap<String, Property>>` keyed by heap index), handling `get_member`/`set_member`/`define_accessor` for `Value::Func`. This mirrors object property storage and keeps GC sound (mark traverses).
- (B) Store statics in a side table on the prototype? No — statics live on C.
- (C) Create a wrapper object? Breaks `C.foo()` / `instanceof`.

Recommendation: **(A) add property storage to function objects**, reusing the `Property` model. This is the same machinery as objects and is needed anyway for static fields (Phase 6E). GC: mark traverses func property map like obj map.

Alternative simpler for 6C only: desugar static methods to assignments on a hidden object? Rejected — `C.method()` must work and `C` is a Func value.

So: extend `Cell::Func`? No — `Cell::Func(Rc<FuncData>)` is immutable Rc. Use a parallel map `func_props: HashMap<u32, BTreeMap<String, Property>>` on `Heap` (or inside a mutex). Or add `props` to `FuncData` behind `RefCell`. Given `Rc<FuncData>` shared, `RefCell<BTreeMap>` field is simplest and GC-friendly (mark traverses `func.props`).

Recommendation: add to `FuncData`:
```rust
pub props: RefCell<BTreeMap<String, Property>>,
```
and update `MakeFunction` allocation to init empty. GC mark traverses `props`. This is a source change deferred to implementation; design documents it.

For static accessors, use the same `DefineAccessor` path but targeting the func's property map (via `heap.cell_mut_func_props(idx)` helper).

## 6. Property model integration (accessors)

Reuse existing Accessor machinery:
- `Property::Accessor { get, set, enumerable, configurable }`.
- `define_accessor(obj, key, kind, fn, literal=true)` from getter/setter design §4.
- For class methods (data): store as `Property::Data { value: fn, writable: false? , enumerable: false? , configurable: true }`? 

Spec defaults for class methods:
- Class methods (ordinary): `{ writable: true, enumerable: false, configurable: true }` (spec: method definitions are writable+configurable, non-enumerable).
- Class accessors: `{ enumerable: false, configurable: true }`.
- Static equivalents same.

But current object-literal defaults are all true. To avoid surprises and match existing tests, and since engine has no strict mode, recommendation for 6C: **non-enumerable, writable:true, configurable:true for methods** (spec-ish) but document deviation. Actually to minimize regression risk with Test262 class tests, follow spec: methods non-enumerable. However many existing tests may expect enumerability? Test262 class tests check `Object.keys` etc. Recommend spec-compliant: methods non-enumerable; accessors non-enumerable. Configurable true, writable true (methods only).

Document as deviation point: implementer may flip to all-true if tests fail; but spec compliance preferred.

## 7. Computed key evaluation order

Per ECMA spec (ClassDefinitionEvaluation / MethodDefinitionEvaluation):
1. Evaluate class heritage first (if extends).
2. For each class element in source order:
   a. If computed key: evaluate the key expression → `propName`.
   b. Evaluate the value (function expression) → `method`.
   c. Install property on target (prototype or constructor).
3. For accessor pairs (get+set same key): each is a separate element; order preserved; second defines/updates the accessor property.

Implementation order in compiler (§5 step 7): key expr first, then function expr. Ensure no reordering by optimizer. Computed key side effects observable before method function creation.

Also: if key evaluates to a value that collides with an existing property, later definition overrides (§8).

## 8. Duplicate handling

- Duplicate method names: later definition **overrides** earlier (replaces the property). For data methods, `SetProp`/assignment overwrites.
- Duplicate accessor (get then set same key): first creates accessor with one side; second updates the other side (get or set) — **merge**, not replace, so that `get foo(){}` followed by `set foo(v){}` yields a single accessor with both. Implementation: `DefineAccessor` with `kind` updates only that side, preserving the other side and flags (getter/setter design §4 `define_accessor` get-or-create).
- Duplicate method then accessor (or vice versa): kind change. Spec allows redefinition if configurable. Minimal: replace property entirely with new kind. Document limitation (configurability enforcement deferred).
- Duplicate constructor: syntax error? Spec: multiple constructors is SyntaxError. Parser/validator should reject. Recommendation: parser detects second `constructor` and errors. (Or compiler; parser preferred for early error.)

## 9. Name inference

Extend `infer_function_name` (compiler.rs ~693) to handle `Expr::Class`:

```rust
Expr::Class { name, .. } if name == "<anonymous>" => {
    // assign binding name, same as Expr::Function
}
```

Call sites already invoke `infer_function_name` in `compile_pattern_binding` (Default arm) and `compile_assign` (AssignTarget::Var), so extending the match covers variable/property/destructuring bindings.

Also set the function's `name` property for methods? Method functions have `name` = method key (spec). MakeFunction should receive the key as name for method functions. Parser can set `Expr::Function.name = key` when converting a method. Or compiler sets after creation. Recommendation: parser sets name from key (string) for all method/accessor functions; constructor uses class name.

## 10. HomeObject

### 10.1 Purpose

`[[HomeObject]]` is the object that a method's `super` resolution is based on (ES spec). For Phase 6D (`super.foo`, `super()`), methods need to know their home object to walk `[[HomeObject]].[[Prototype]]`. Storing it now prepares the ground.

### 10.2 Storage approach — decision

**Approach: add a field to `FuncData`.**

```rust
pub struct FuncData {
    // existing fields...
    pub home_object: Option<u32>,   // heap index of home object (None for non-methods)
}
```

Rationale:
- Co-located with function metadata; no parallel map synchronization.
- GC: `home_object` is a heap index; if the home object must stay alive, mark it as a root via `FuncData` (add to mark_value traversal of `Value::Func`).
- MakeFunction sites initialize `home_object = None`; class lowering sets it after MakeFunction via a new op or by mutating FuncData before it escapes. Since FuncData is behind `Rc`, mutation requires `RefCell<Option<u32>>` OR setting at MakeFunction time via an extra operand.

Alternative (parallel map `HashMap<u32 /*func heap idx*/, u32 /*home heap idx*/`) avoids changing `FuncData`/MakeFunction sites but introduces a second source of truth and GC complexity. Documented as fallback.

Chosen: **field in FuncData, wrapped in `Cell`-style interior mutability?** Since `Rc<FuncData>` is shared and `FuncData` is constructed once at MakeFunction, recommend passing `home_object` as an operand to MakeFunction at class-lowering time (not mutating later). But MakeFunction is also used for ordinary functions/arrow (home = None). So:

- Add `home_object: Option<u32>` to `FuncData`.
- Add an optional operand to `Op::MakeFunction`: `home_object: Option<u32>` (or a separate `Op::SetHomeObject` that pops a func value and sets it). Simpler and less invasive: a separate op `Op::SetHomeObject` with stack `[func, home] -> [func]` (peek func) that mutates `Rc<FuncData>.home_object` via `RefCell`. But FuncData is not behind RefCell currently.

Given design-only scope, recommend: **add `home_object: RefCell<Option<u32>>` to FuncData**, initialized `None`, and a helper `heap.set_func_home(func_idx, home_idx)`. Class lowering emits `MakeFunction` then `SetHomeObject` (pop home, peek func) — or push home then func then op. Final opcode shape is implementer's choice; document intent.

GC: mark_value for `Value::Func` marks `home_object` if Some (as a heap index → mark that cell). Add to traversal.

### 10.3 Values stored
- Instance method/accessor: home_object = heap index of `C.prototype` (the prototype object).
- Static method/accessor: home_object = heap index of `C`? But `C` is a Func value, not an object cell. Home object for static methods is the constructor function object itself (spec: `[[HomeObject]]` is the object containing the method; for statics, the constructor). Since Func values are heap cells too, store its heap index. GC mark: if home_object points to a func cell, mark that cell. mark_value already handles Value::Func via its index? Need ensure home_object index is marked as a heap root. Document: mark the cell at home_object index generically (heap.mark_index(idx)).

### 10.4 Future super resolution (Phase 6D+)
- `super.foo` inside a method: resolve via `method.[[HomeObject]].[[Prototype]]` → get property.
- `super()` in constructor: call superclass constructor with `this`.
- HomeObject is set at class definition time and never changes (even if method is extracted/copied, home stays). This matches spec.

## 11. VM changes needed (summary)

- `get_member`/`set_member`: already accessor-aware (getter/setter design). No new op semantics beyond `DefineAccessor`.
- `Op::DefineAccessor` / `ObjDefAccessor` (from getter/setter design) reused for both object and class targets.
- Func property storage + helpers (`get_func_props`, `cell_mut_func_props`) for statics.
- `MakeFunction` accepts/initializes `home_object = None`; optional `SetHomeObject` op.
- GC mark traversal updated for func props and home_object.
- No new control flow.

## 12. What's NOT in scope

- `super()` and `super.foo` / `super[x]` (Phase 6D).
- Class fields (public/private) and field initializers (Phase 6E).
- Static blocks execution (parsed; not lowered in 6C).
- Private methods/fields (`#x`) (Phase 6F).
- Class declarations (`class Foo {}` statement) — remain parse error (keep `unsupported_syntax_is_error`).
- Method shorthand in object literals (separate; getter/setter design covers accessors only; method shorthand already works via function values).
- Strict mode enforcement (engine has none; sloppy defaults).
- Configurability enforcement on redefinition (deferred).
- `Object.freeze`/`seal` interaction.

## 13. Open questions

1. HomeObject storage: FuncData field (chosen) vs parallel map — implementer confirms RefCell vs MakeFunction operand.
2. Static method storage: FuncData.props RefCell (chosen) vs parallel map.
3. Computed key evaluation order: key then value (chosen); confirm no compiler reordering.
4. Method descriptor flags: spec (non-enumerable) vs all-true (deviation point).
5. Default constructor for derived classes calling super(...args): deferred to Phase 6D; 6C derived default constructor is empty (limitation).
6. Duplicate constructor detection at parse vs compile time.
7. Whether `SetHomeObject` should be an op or set during MakeFunction via an extra operand.

## 14. Agent log / commits

Design-only change set: this document plus test plan plus agent registration. No engine source touched.
```

Now write to file.<|end|><|start|>start to=write<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="content">
# Phase 6C — Class Methods & Accessors: Detailed Design

Agent: [yomogi](v1)
Worktree: `analysis/class-6c-design` (branch `analysis/class-6c-design`)
Base commit: `9e1660c` (Phase 6B heritage merged; 1107 pass / 128 fail / 485 skip, cargo 186 green)
Scope: **design only**. No engine source modified.
Dependencies: `agents/docs/class-expr-analysis.md`, `agents/docs/getter-setter-analysis.md`, `agents/docs/getter-setter-design.md`.

## 0. Goals and constraints

- Support class **methods** (ordinary + constructor) and **accessors** (get/set) on class expressions, with correct placement (instance → `C.prototype`, static → `C`), `this` binding, prototype-chain lookup, and override.
- Reuse the existing Getter/Setter property model (Option A `Property::Data`/`Property::Accessor`) and accessor machinery (`define_accessor`/`sync_call_value`).
- Prepare `[[HomeObject]]` on method functions for future `super` resolution (Phase 6D+).
- Preserve existing test baselines; no regressions.
- No engine source changes in this phase (design + test plan only).

## 1. Current state (Phase 6B)

`Expr::Class` already exists (see `class-expr-analysis.md` §1):

```rust
Expr::Class {
    name: String,
    heritage: Option<Box<Expr>>,
    constructor_params: Vec<String>,
    constructor_body: Vec<Stmt>,
    methods: Vec<ClassMethod>,
    static_blocks: Vec<Vec<Stmt>>,
}
```

with

```rust
pub struct ClassMethod {
    pub key: String,
    pub computed: bool,
    pub static_: bool,
    pub kind: ClassMethodKind,   // Constructor / Method / Get / Set (existing)
    pub function: Box<Expr>,      // Expr::Function
}
```

Compiler lowers `Expr::Class`: `MakeFunction` for constructor; instance methods assigned to prototype via `SetProp`; heritage sets `Derived.prototype.__proto__ = Base.prototype` and `Derived.__proto__ = Base`.

Phase 6C refines this into a **common `ClassElement` representation**, distinguishes `MethodKind::Constructor` from ordinary methods, adds accessor integration, computed-key evaluation order, duplicate handling, and HomeObject storage.

## 2. AST changes

### 2.1 Common ClassElement representation

Replace `ClassMethod` with a unified `ClassElement`:

```rust
// ast.rs
pub enum ClassElement {
    Method {
        kind: MethodKind,        // Ordinary | Constructor
        is_static: bool,
        key: PropertyKey,
        function: Box<Expr>,      // Expr::Function
    },
    Accessor {
        kind: AccessorKind,      // Get | Set
        is_static: bool,
        key: PropertyKey,
        function: Box<Expr>,      // Expr::Function (getter/setter)
    },
}

pub enum MethodKind {
    Ordinary,
    Constructor,
}

pub enum AccessorKind {
    Get,
    Set,
}

pub enum PropertyKey {
    Static(String),              // identifier / string / numeric literal key
    Computed(Box<Expr>),         // [expr]
    Private(String),             // #name  (parsed but not lowered in 6C; reserved)
}
```

`Expr::Class` becomes:

```rust
Expr::Class {
    name: String,
    heritage: Option<Box<Expr>>,
    elements: Vec<ClassElement>,   // replaces methods/static_blocks split
}
```

Rationale for unifying:
- Single ordered list preserves **source definition order**, which is required for duplicate handling (§8) and computed-key evaluation (§7).
- `MethodKind::Constructor` distinguishes the constructor from ordinary methods without a separate field.
- Accessors share the same placement rules as methods (§3), differing only in the define path (accessor vs data).

Migration note: existing `methods: Vec<ClassMethod>` + `static_blocks` are folded into `elements`. `static_blocks` (ES2022) remain out of scope for 6C (§12) but the variant shape leaves room.

### 2.2 PropertyKey vs existing PropKey

Reuse the `PropKey { Static(String), Computed(Expr) }` introduced by getter/setter design (§3 of that doc) for object literals, but extend with `Private`. For 6C, only `Static` and `Computed` are lowered; `Private` is parsed-and-rejected at compile time (or skipped) until private fields land.

## 3. Placement rules

| Element | Target object |
|---|---|
| Instance method (Ordinary) | `C.prototype` via `SetProp` (data property) |
| Constructor | `C` itself (the function object created by `MakeFunction`) |
| Instance accessor (Get/Set) | `C.prototype` via `DefineAccessor` (accessor property) |
| Static method (Ordinary) | `C` (constructor function) via func property storage (§5.1) |
| Static accessor (Get/Set) | `C` via `DefineAccessor` on func property storage |

## 4. Parser changes

`convert_class_expr` walks `c.body.body` (oxc `ClassElement`) in source order and emits one `ClassElement` per supported member:

- `MethodDefinition(md)`:
  - Determine `is_static = md.r#static`.
  - Determine `kind`:
    - `md.kind == Constructor` → `MethodKind::Constructor` (must be instance; static constructor is a syntax error).
    - else → `MethodKind::Ordinary`.
  - `key`:
    - if `md.computed`: `PropertyKey::Computed(convert_expr(md.key))`
    - else if key is identifier: `PropertyKey::Static(name)`
    - else if private name (`#x`): `PropertyKey::Private(name)` (reserved).
  - `function`: convert `md.value` (oxc Function) via existing `convert_function` → `Expr::Function`. For constructor, params/body come from this function.
- `PropertyDefinition(pd)` (class fields): **out of scope** (§12). Parser may either skip with a warning or error. Recommendation: error `unsupported class element: field` to avoid silent drops.
- `StaticBlock(sb)`: **out of scope**. For 6C, skip (no-op) with TODO, since static blocks are Phase 6E.
- `TSIndexSignature` / TS members: skip in JS mode (consistent with existing handling).

Computed keys: `convert_expr` on the key expression (already supported for computed object keys).

Name inference: class expressions receive names from binding context exactly like function expressions; extend `infer_function_name` with `Expr::Class` arm (§9).

Declaration (`Statement::ClassDeclaration`): remain unsupported in 6C (keep `unsupported_syntax_is_error` test). Class expressions only.

## 5. Compiler lowering

Lower `Expr::Class` in `compile_expr`:

```
// 1. Evaluate heritage (if any) -> push super constructor (or Undefined)
if heritage Some(h): compile h
else: push Undefined

// 2. Create constructor function
//    - If an element with MethodKind::Constructor exists, use its function params/body.
//    - Else synthesize constructor: params=(), body=[] (default constructor).
//    For derived classes, default constructor calls super(...args) — deferred to Phase 6D.
compile constructor as Expr::Function  -> MakeFunction -> C on stack

// 3. Name already in FuncData from parser; name inference handles anonymous (§9)

// 4. Heritage wiring (reuse Phase 6B):
//    if super present:
//       set C.__proto__ = super
//
// 5. Prototype object already allocated by MakeFunction as C.prototype (fn_protos).
//    Heritage prototype chain:
//    if super present:
//       super_proto = get_member(super, "prototype", super)
//       set C.prototype.__proto__ = super_proto   (SetProp on prototype object)

// 6. For each element in source order:
//    a. Evaluate computed key if PropertyKey::Computed(expr) -> push key value
//       (static keys push their string literal)
//    b. Evaluate the method function expression -> push fn value (MakeFunction)
//    c. Store [[HomeObject]] (§10): home = prototype (instance) or C (static)
//    d. Placement:
//       - MethodKind::Constructor: skip (already C)
//       - Ordinary method (instance): SetProp(proto, key, fn)   [data property]
//       - Ordinary method (static): set func property on C (§5.1)
//       - Accessor Get (instance): DefineAccessor(proto, key, Get, fn)
//       - Accessor Set (instance): DefineAccessor(proto, key, Set, fn)
//       - Accessor Get/Set (static): DefineAccessor on C's func property storage

// 7. Return C
```

Notes:
- Computed key evaluation order: key expression is evaluated **before** the method function value expression (§7).
- `DefineAccessor` op: reuse from getter/setter design (`Op::ObjDefAccessor` / dedicated VM helper). For func-target (static on C), accessor storage on func objects (§5.1) OR desugar to `Object.defineProperty(C, key, {get/set})`. Recommendation: desugar static accessors to `Object.defineProperty` calls using the built-in, avoiding new func-property storage for accessors. Static methods, however, need storage on C (§5.1).

### 5.1 Static method storage on constructor function

Current limitation: `set_member` on `Value::Func` throws `TypeError` (class-expr-analysis §4). For static methods/accessors on `C`, we need either:
- (A) Add property storage to function objects (parallel map or field on `FuncData`), handling `get_member`/`set_member`/`define_accessor` for `Value::Func`. This mirrors object property storage and keeps GC sound.
- (B) Store statics in a side table on the prototype — rejected (statics live on C).
- (C) Create a wrapper object — rejected (`C.foo()` and `instanceof` break).

Recommendation: **(A) add property storage to function objects**, reusing the `Property` model. Extend `FuncData` with:

```rust
pub props: RefCell<BTreeMap<String, Property>>,
```

and update `MakeFunction` allocation to init empty. GC mark traverses `props`. This is a source change deferred to implementation; design documents it.

For static accessors, use the same `DefineAccessor` path but targeting the func's property map (via `heap.cell_mut_func_props(idx)` helper), OR desugar to `Object.defineProperty`. Implementer's choice; dedicated storage is cleaner.

## 6. Property model integration (accessors)

Reuse existing Accessor machinery:
- `Property::Accessor { get, set, enumerable, configurable }`.
- `define_accessor(obj, key, kind, fn, literal=true)` from getter/setter design §4.
- For class methods (data): store as `Property::Data { value: fn, writable: true, enumerable: false, configurable: true }`.

Spec defaults for class methods:
- Class methods (ordinary): `{ writable: true, enumerable: false, configurable: true }`.
- Class accessors: `{ enumerable: false, configurable: true }`.
- Static equivalents same.

Recommendation for 6C: spec-compliant (methods non-enumerable). Document deviation point: implementer may flip to all-true if Test262 class tests require, but spec compliance preferred.

## 7. Computed key evaluation order

Per ECMA spec (ClassDefinitionEvaluation / MethodDefinitionEvaluation):
1. Evaluate class heritage first (if extends).
2. For each class element in source order:
   a. If computed key: evaluate the key expression → `propName`.
   b. Evaluate the value (function expression) → `method`.
   c. Install property on target (prototype or constructor).
3. For accessor pairs (get+set same key): each is a separate element; order preserved; second defines/updates the accessor property.

Implementation order in compiler (§5 step 6): key expr first, then function expr. Ensure no reordering by optimizer. Computed key side effects observable before method function creation.

Also: if key evaluates to a value that collides with an existing property, later definition overrides (§8).

## 8. Duplicate handling

- Duplicate method names: later definition **overrides** earlier (replaces the property). For data methods, `SetProp`/assignment overwrites.
- Duplicate accessor (get then set same key): first creates accessor with one side; second updates the other side (get or set) — **merge**, not replace, so that `get foo(){}` followed by `set foo(v){}` yields a single accessor with both. Implementation: `DefineAccessor` with `kind` updates only that side, preserving the other side and flags (getter/setter design §4 `define_accessor` get-or-create).
- Duplicate method then accessor (or vice versa): kind change. Minimal: replace property entirely with new kind. Document limitation (configurability enforcement deferred).
- Duplicate constructor: syntax error. Parser should detect second `constructor` and error. (Or compiler; parser preferred for early error.)

## 9. Name inference

Extend `infer_function_name` (compiler.rs ~693) to handle `Expr::Class`:

```rust
Expr::Class { name, .. } if name == "<anonymous>" => {
    // assign binding name, same as Expr::Function
}
```

Call sites already invoke `infer_function_name` in `compile_pattern_binding` (Default arm) and `compile_assign` (AssignTarget::Var), so extending the match covers variable/property/destructuring bindings.

Also set the function's `name` property for methods: method functions have `name` = method key (spec). Parser can set `Expr::Function.name = key` when converting a method. Or compiler sets after creation. Recommendation: parser sets name from key (string) for all method/accessor functions; constructor uses class name.

## 10. HomeObject

### 10.1 Purpose

`[[HomeObject]]` is the object that a method's `super` resolution is based on (ES spec). For Phase 6D (`super.foo`, `super()`), methods need to know their home object to walk `[[HomeObject]].[[Prototype]]`. Storing it now prepares the ground.

### 10.2 Storage approach — decision

**Approach: add a field to `FuncData`.**

```rust
pub struct FuncData {
    // existing fields...
    pub home_object: Option<u32>,   // heap index of home object (None for non-methods)
}
```

Rationale:
- Co-located with function metadata; no parallel map synchronization.
- GC: `home_object` is a heap index; if the home object must stay alive, mark it as a root via `FuncData` (add to mark_value traversal of `Value::Func`).
- MakeFunction sites initialize `home_object = None`; class lowering sets it after MakeFunction.

Alternative (parallel map `HashMap<u32 /*func heap idx*/, u32 /*home heap idx*/`) avoids changing `FuncData`/MakeFunction sites but introduces a second source of truth and GC complexity. Documented as fallback.

Chosen: **field in `FuncData`**, wrapped in interior mutability for post-MakeFunction setting:

Since `Rc<FuncData>` is shared and `FuncData` is constructed once at MakeFunction, recommend passing `home_object` as an operand to MakeFunction at class-lowering time (not mutating later). But MakeFunction is also used for ordinary functions/arrow (home = None). So:

- Add `home_object: Option<u32>` to `FuncData`.
- Add an optional operand to `Op::MakeFunction`: `home_object: Option<u32>` (or a separate `Op::SetHomeObject` that pops a func value and sets it). Simpler and less invasive: a separate op `Op::SetHomeObject` with stack `[func, home] -> [func]` (peek func) that mutates `Rc<FuncData>.home_object` via `RefCell`. But `FuncData` is not behind `RefCell` currently.

Given design-only scope, recommend: **add `home_object: RefCell<Option<u32>>` to `FuncData`**, initialized `None`, and a helper `heap.set_func_home(func_idx, home_idx)`. Class lowering emits `MakeFunction` then `SetHomeObject` (pop home, peek func) — or push home then func then op. Final opcode shape is implementer's choice; document intent.

GC: mark_value for `Value::Func` marks `home_object` if Some (as a heap index → mark that cell). Add to traversal.

### 10.3 Values stored
- Instance method/accessor: home_object = heap index of `C.prototype` (the prototype object).
- Static method/accessor: home_object = heap index of `C`? But `C` is a Func value, not an object cell. Home object for static methods is the constructor function object itself (spec: `[[HomeObject]]` is the object containing the method; for statics, the constructor). Since Func values are heap cells too, store its heap index. GC mark: if home_object points to a func cell, mark that cell. mark_value already handles `Value::Func` via its index? Need ensure home_object index is marked as a heap root. Document: mark the cell at home_object index generically (heap.mark_index(idx)).

### 10.4 Future super resolution (Phase 6D+)
- `super.foo` inside a method: resolve via `method.[[HomeObject]].[[Prototype]]` → get property.
- `super()` in constructor: call superclass constructor with `this`.
- HomeObject is set at class definition time and never changes (even if method is extracted/copied, home stays). This matches spec.

## 11. VM changes needed (summary)

- `get_member`/`set_member`: already accessor-aware (getter/setter design). No new op semantics beyond `DefineAccessor`.
- `Op::DefineAccessor` / `ObjDefAccessor` (from getter/setter design) reused for both object and class targets.
- Func property storage + helpers (`get_func_props`, `cell_mut_func_props`) for statics.
- `MakeFunction` accepts/initializes `home_object = None`; optional `SetHomeObject` op.
- GC mark traversal updated for func props and home_object.
- No new control flow.

## 12. What's NOT in scope

- `super()` and `super.foo` / `super[x]` (Phase 6D).
- Class fields (public/private) and field initializers (Phase 6E).
- Static blocks execution (parsed; not lowered in 6C).
- Private methods/fields (`#x`) (Phase 6F).
- Class declarations (`class Foo {}` statement) — remain parse error (keep `unsupported_syntax_is_error`).
- Method shorthand in object literals (separate; getter/setter design covers accessors only; method shorthand already works via function values).
- Strict mode enforcement (engine has none; sloppy defaults).
- Configurability enforcement on redefinition (deferred).
- `Object.freeze`/`seal` interaction.

## 13. Open questions

1. HomeObject storage: FuncData field (chosen) vs parallel map — implementer confirms RefCell vs MakeFunction operand.
2. Static method storage: FuncData.props RefCell (chosen) vs parallel map.
3. Computed key evaluation order: key then value (chosen); confirm no compiler reordering.
4. Method descriptor flags: spec (non-enumerable) vs all-true (deviation point).
5. Default constructor for derived classes calling super(...args): deferred to Phase 6D; 6C derived default constructor is empty (limitation).
6. Duplicate constructor detection at parse vs compile time.
7. Whether `SetHomeObject` should be an op or set during MakeFunction via an extra operand.

## 14. Agent log / commits

Design-only change set: this document plus test plan plus agent registration. No engine source touched.
