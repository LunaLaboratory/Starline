# Phase 6C — Class Methods & Accessors: Test Plan

Agent: [yomogi](v1)
Worktree: `analysis/class-6c-design`
Base commit: `9e1660c`

Scope: test cases for Phase 6C (class methods/accessors). Design-only; no engine changes. At least 20 cases.

## Test harness notes

- Tests are JS snippets evaluated by Bang! runtime (cargo integration / Test262-style).
- Expected values stated as `=>` result of evaluating the snippet (or assertion).
- `C` denotes a class expression bound to variable `C` unless noted.
- Cases assume Phase 6A/6B heritage and getter/setter machinery landed.

## A. Instance methods

### TC-01: Basic instance method
```js
let C = class { m() { return 42; } };
let o = new C();
o.m();
```
Expected: `42`.

### TC-02: Instance method uses this
```js
let C = class { constructor(x){ this.x = x; } m(){ return this.x + 1; } };
new C(5).m();
```
Expected: `6`.

### TC-03: Method on prototype (shared)
```js
let C = class { m(){ return 1; } };
let a = new C(), b = new C();
a.m === b.m;
```
Expected: `true`.

### TC-04: Override instance method
```js
let C = class { m(){ return "base"; } };
let D = class extends C { m(){ return "derived"; } };
new D().m();
```
Expected: `"derived"`.

### TC-05: Inherited method lookup
```js
let C = class { m(){ return "inherited"; } };
let D = class extends C {};
new D().m();
```
Expected: `"inherited"`.

### TC-06: Method override calls do not auto-super (manual)
```js
let C = class { m(){ return 1; } };
let D = class extends C { m(){ return 2; } };
let o = new D();
[o.m(), Object.getPrototypeOf(o).m === C.prototype.m];
```
Expected: `[2, false]`? Actually D.prototype.m !== C.prototype.m. Expected `[2, false]`.

## B. Static methods

### TC-07: Static method on constructor
```js
let C = class { static m(){ return 7; } };
C.m();
```
Expected: `7`.

### TC-08: Static method this binding
```js
let C = class { static m(){ return this === C; } };
C.m();
```
Expected: `true`.

### TC-09: Static inheritance
```js
let C = class { static m(){ return "base"; } };
let D = class extends C {};
D.m();
```
Expected: `"base"`.

### TC-10: Static override
```js
let C = class { static m(){ return "base"; } };
let D = class extends C { static m(){ return "derived"; } };
D.m();
```
Expected: `"derived"`.

## C. Accessors (get/set)

### TC-11: Getter on prototype
```js
let C = class { get x(){ return this._x; } };
let o = new C(); o._x = 9; o.x;
```
Expected: `9`.

### TC-12: Setter on prototype
```js
let C = class { set x(v){ this._x = v * 2; } get x(){ return this._x; } };
let o = new C(); o.x = 5; o.x;
```
Expected: `10`.

### TC-13: Getter this binding (receiver)
```js
let C = class { get x(){ return this; } };
let o = new C();
o.x === o;
```
Expected: `true`.

### TC-14: Inherited getter
```js
let C = class { get x(){ return 123; } };
let D = class extends C {};
new D().x;
```
Expected: `123`.

### TC-15: Static getter/setter
```js
let C = class { static get x(){ return this._x; } static set x(v){ this._x = v; } };
C.x = 4; C.x;
```
Expected: `4`.

### TC-16: Accessor merge (get then set)
```js
let C = class { get foo(){ return 1; } set foo(v){ this._f = v; } };
let o = new C(); o.foo = 5; [o.foo, o._f];
```
Expected: `[1, 5]` (get returns 1, setter stores 5).

### TC-17: getOwnPropertyDescriptor accessor
```js
let C = class { get x(){ return 1; } };
let d = Object.getOwnPropertyDescriptor(C.prototype, "x");
[d.get !== undefined, d.set === undefined, d.enumerable === false, d.configurable === true];
```
Expected: `[true, true, true, true]` (depending on deviation; document).

## D. Computed keys

### TC-18: Computed method key
```js
let k = "m";
let C = class { [k](){ return 1; } };
new C().m();
```
Expected: `1`.

### TC-19: Computed key evaluation order (side effect before function)
```js
let order = [];
let C = class { [order.push("key"), "m"](){ order.push("fn"); return order.slice(); } };
new C().m();
order;
```
Expected: order evaluation key side effect occurs before fn; final `order` reflects `["key","fn"]` (plus call). Document exact: key pushed during class definition, fn pushed when method invoked? Actually function body runs on call. Let's simplify:
```js
let seen = [];
let C = class { [seen.push("K"), "m"](){ return seen.slice(); } };
// after definition, seen should contain "K"
seen;
```
Expected: `["K"]`.

### TC-20: Computed accessor key
```js
let k = "x";
let C = class { get [k](){ return 5; } };
new C().x;
```
Expected: `5`.

### TC-21: Computed static key
```js
let k = "m";
let C = class { static [k](){ return 9; } };
C.m();
```
Expected: `9`.

## E. Constructor

### TC-22: Constructor params/body
```js
let C = class { constructor(a,b){ this.s = a+b; } };
new C(2,3).s;
```
Expected: `5`.

### TC-23: Default constructor (no explicit)
```js
let C = class {};
let o = new C();
o instanceof C;
```
Expected: `true`.

### TC-24: Derived default constructor limitation (documented)
```js
let C = class { constructor(x){ this.x = x; } };
let D = class extends C {};
// 6C limitation: D() does not call super; new D(1) leaves x undefined
new D(1).x;
```
Expected (6C): `undefined` (limitation; Phase 6D fixes).

## F. Duplicate handling

### TC-25: Duplicate method override
```js
let C = class { m(){ return 1; } m(){ return 2; } };
new C().m();
```
Expected: `2`.

### TC-26: Duplicate constructor is syntax error
```js
// should throw parse error
let C = class { constructor(){} constructor(){} };
```
Expected: parse error / SyntaxError.

## G. Name inference

### TC-27: Anonymous class name from binding
```js
let Foo = class {};
Foo.name;
```
Expected: `"Foo"`.

### TC-28: Method name
```js
let C = class { m(){} };
C.prototype.m.name;
```
Expected: `"m"`.

## H. HomeObject (observable indirectly via future super; 6C only stores)

### TC-29: Method function has home object set (internal; not directly observable)
Document: no direct JS observable in 6C. Verified by Phase 6D tests. Listed for completeness.

## I. Not-in-scope (should remain errors / unimplemented)

### TC-30: Class field errors
```js
let C = class { x = 1; };
```
Expected: error (unsupported class element: field) in 6C.

### TC-31: Static block skipped/no-op
```js
let C = class { static {} };
```
Expected: no error, no effect (skip) OR error; document choice. Recommend skip.

### TC-32: Class declaration still error
```js
class A {}
```
Expected: parse error (unchanged).

## Summary count

24+ cases across methods, statics, accessors, computed keys, constructor, duplicates, name inference, and not-in-scope. Implementer should add to test suite (cargo integration tests + Test262 subset) accordingly.
