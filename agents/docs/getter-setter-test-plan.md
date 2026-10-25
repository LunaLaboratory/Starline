# Getter/Setter Test Plan — Bang! Runtime

Agent: [yuzuki](v1)
Scope: design-only; tests to be implemented later by implementer.
Harness: `cargo test` unit tests in `crates/bang-engine/tests/` using `bang_engine::capi::run_source_stdhost` or VM directly. Each case is a JS snippet expected to run without error (or expected error).

Total planned unit tests: **52**.

## A. Object literal getter invocation (5)

1. `const o = { get p() { return 42; } }; console.log(o.p);` → 42
2. `const o = { get p() { return this.x; }, x: 7 }; console.log(o.p);` → 7
3. `const o = { get p() { return "g"; } }; console.log(typeof o.p);` → string (getter returns string)
4. Getter returning computed value: `let n=0; const o={get p(){return ++n;}}; console.log(o.p); console.log(o.p);` → 1, 2
5. Getter with no return: `const o={get p(){}}; console.log(o.p);` → undefined

## B. Setter invocation (5)

6. `const o={set p(v){this.x=v;}}; o.p=5; console.log(o.x);` → 5
7. `let seen; const o={set p(v){seen=v;}}; o.p=9; console.log(seen);` → 9
8. Setter return value ignored: `const o={set p(v){return 100;}, x:0}; console.log(o.p=7);` → 7 (assignment expression yields assigned value)
9. Setter storing value: `const o={set p(v){this._p=v;}, get p(){return this._p;}}; o.p=3; console.log(o.p);` → 3
10. Setter side effects run once: `let c=0; const o={set p(v){c++;}}; o.p=1; o.p=2; console.log(c);` → 2

## C. this binding (4)

11. `const o={x:10, get p(){return this.x;}}; const o2=Object.create(o); o2.x=20; console.log(o2.p);` → 20 (inherited getter this=receiver)
12. `const o={x:10, set p(v){this.x=v;}}; const o2=Object.create(o); o2.p=99; console.log(o2.x); console.log(o.x);` → 99, 10 (own property created on receiver, proto unchanged)
13. Getter on prototype returns receiver property: `const base={get p(){return this.v;}}; const a=Object.create(base); a.v=1; const b=Object.create(base); b.v=2; console.log(a.p, b.p);` → 1 2
14. Nested: `const o={get p(){return this;}}; console.log(o.p===o);` → true

## D. Prototype inheritance (5)

15. Inherited accessor read: `const base={get p(){return "base";}}; const derived=Object.create(base); console.log(derived.p);` → base
16. Inherited setter write creates own data? Actually invokes setter; if setter sets this.x, creates own x on derived. Test: `const base={set p(v){this.x=v*2;}}; const derived=Object.create(base); derived.p=5; console.log(derived.x, base.x);` → 10, undefined
17. `hasOwnProperty`: inherited accessor not own: `const base={get p(){return 1;}}; const d=Object.create(base); console.log(d.hasOwnProperty("p"));` → false
18. `in` operator: `const base={get p(){return 1;}}; const d=Object.create(base); console.log("p" in d);` → true
19. Override own data shadows inherited accessor: `const base={get p(){return "base";}}; const d=Object.create(base); d.p=7; console.log(d.p);` → 7 (own data wins)

## E. Descriptor reporting (6)

20. Data descriptor: `const o={a:1}; const d=Object.getOwnPropertyDescriptor(o,"a"); console.log(d.value, d.writable, d.enumerable, d.configurable);` → 1 true true true
21. Accessor descriptor: `const o={get a(){return 1;}, set a(v){}}; const d=Object.getOwnPropertyDescriptor(o,"a"); console.log(typeof d.get, typeof d.set, d.enumerable, d.configurable);` → function function true true
22. Missing property: `console.log(Object.getOwnPropertyDescriptor({},"x"));` → undefined
23. defineProperty data descriptor flags: `const o={}; Object.defineProperty(o,"a",{value:5}); const d=Object.getOwnPropertyDescriptor(o,"a"); console.log(d.value, d.writable, d.enumerable, d.configurable);` → 5 true true true (per Bang default-true policy)
24. defineProperty accessor descriptor: `const o={}; Object.defineProperty(o,"a",{get(){return 7;}, set(v){}}); const d=Object.getOwnPropertyDescriptor(o,"a"); console.log(d.get!==undefined, d.set!==undefined);` → true true
25. Accessor descriptor has no writable: `const o={get a(){return 1;}}; const d=Object.getOwnPropertyDescriptor(o,"a"); console.log(d.writable);` → undefined

## F. Writable (4)

26. Non-writable data: `const o={}; Object.defineProperty(o,"a",{value:1,writable:false}); o.a=2; console.log(o.a);` → 1 (sloppy no-op)
27. Writable data: `const o={}; Object.defineProperty(o,"a",{value:1,writable:true}); o.a=2; console.log(o.a);` → 2
28. Non-writable inherited data blocks set: `const base={}; Object.defineProperty(base,"a",{value:1,writable:false}); const d=Object.create(base); d.a=2; console.log(d.a, base.a);` → 1 1 (no own created)
29. Accessor without setter assignment no-op: `const o={get a(){return 1;}}; o.a=5; console.log(o.a);` → 1

## G. Data/accessor redefinition (5)

30. Redefine data to accessor: `const o={a:1}; Object.defineProperty(o,"a",{get(){return 2;}}); console.log(o.a);` → 2
31. Redefine accessor to data: `const o={get a(){return 1;}}; Object.defineProperty(o,"a",{value:3}); console.log(o.a);` → 3
32. Mixed descriptor throws: `try { Object.defineProperty({},"a",{get(){return 1;}, value:2}); } catch(e){ console.log("ERR"); }` → ERR
33. defineProperty on existing with value update: `const o={a:1}; Object.defineProperty(o,"a",{value:2}); console.log(o.a);` → 2
34. defineProperty get non-function throws: `try { Object.defineProperty({},"a",{get:1}); } catch(e){ console.log("ERR"); }` → ERR

## H. Delete (4)

35. Delete data property: `const o={a:1}; delete o.a; console.log(o.a);` → undefined
36. Delete accessor property: `const o={get a(){return 1;}}; delete o.a; console.log(o.a);` → undefined
37. Delete inherited property on receiver (should not delete proto): `const base={a:1}; const d=Object.create(base); delete d.a; console.log(base.a);` → 1
38. Delete non-configurable returns true (sloppy): `const o={}; Object.defineProperty(o,"a",{value:1,configurable:false}); console.log(delete o.a); console.log(o.a);` → true, 1

## I. Has (3)

39. `hasOwnProperty` data: `const o={a:1}; console.log(o.hasOwnProperty("a"));` → true
40. `hasOwnProperty` accessor: `const o={get a(){return 1;}}; console.log(o.hasOwnProperty("a"));` → true
41. `in` with inherited accessor: `const base={get a(){return 1;}}; const d=Object.create(base); console.log("a" in d);` → true

## J. Enumeration (5)

42. Object.keys includes accessor keys: `console.log(Object.keys({get a(){return 1;}, b:2}));` → includes a,b (order a,b)
43. for-in includes accessor: `const o={get a(){return 1;}, b:2}; for(const k in o){ console.log(k); }` → a,b
44. Non-enumerable accessor excluded: `const o={}; Object.defineProperty(o,"a",{get(){return 1;}, enumerable:false}); console.log(Object.keys(o).length);` → 0
45. Non-enumerable data excluded: `const o={}; Object.defineProperty(o,"a",{value:1, enumerable:false}); console.log(Object.keys(o).length);` → 0
46. Spread copies via getter: `const o={get a(){return 5;}}; const c={...o}; console.log(c.a);` → 5 (data property on c, not accessor)

## K. Object.assign (4)

47. `const src={get a(){return 3;}}; const dst={}; Object.assign(dst,src); console.log(dst.a);` → 3
48. Assign invokes setter on target: `const dst={set a(v){this.x=v*2;}}; Object.assign(dst,{a:4}); console.log(dst.x);` → 8
49. Assign with multiple sources: `Object.assign({}, {get a(){return 1;}}, {b:2}).a` → 1
50. Assign returns target: `const t={}; console.log(Object.assign(t,{a:1})===t);` → true

## L. Parser / AST (4)

51. Parse getter in object: `bang_engine::parse("{ get p() { return 1; } }")` succeeds (no error).
52. Parse setter with param: `bang_engine::parse("{ set p(v) { this.x = v; } }")` succeeds.
53. Parse computed-key accessor: `bang_engine::parse("{ get [k]() { return 1; } }")` succeeds.
54. Parse accessor in array? N/A; object only. Instead: enum object literal with accessor compiles: runtime test `const E={get v(){return 1;}}; console.log(E.v);` → 1.

## M. GC / reentrancy (2)

55. Getter allocating objects doesn't crash GC: `const o={get p(){ return {a:1}; }}; for(let i=0;i<200;i++){ console.log(o.p.a); }` runs.
56. Setter recursion guard not required; basic nested getter: `const o={get p(){ return this.q; }, q: 7 }; console.log(o.p);` → 7.

Total: 56 (A5+B5+C4+D5+E6+F4+G5+H4+I3+J6+K4+L4+M2 = 57? let's recount: 5+5=10, +4=14, +5=19, +6=25, +4=29, +5=34, +4=38, +3=41, +6=47, +4=51, +4=55, +2=57). Adjust total to 57.

## Notes for implementer

- All tests use sloppy mode (no strict). Expected errors are TypeError where specified.
- Tests 26-28, 38 rely on default-true/false per §8; if implementer chooses spec-default-false, update test 23/26/27 expectations accordingly and document.
- Tests referencing `Object.create`, `hasOwnProperty`, spread must already be supported (they are in current runtime).
- Use `run_source_stdhost` for runtime tests; parse tests call `bang_engine::parse`.
```

Let me fix total count to 57. I wrote 52 then listed 57. Update header.<|end|><|start|>start to=shell<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="command">
cd "D:\Workspace\worktree\fix-getter-setter"; python -c "
import re
p='agents/docs/getter-setter-test-plan.md'
s=open(p,encoding='utf-8').read()
s=s.replace('Total planned unit tests: **52**.','Total planned unit tests: **57**.')
open(p,'w',encoding='utf-8').write(s)
print('ok')
"