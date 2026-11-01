# GC-R3 Audit — Rc Ownership Cycles & Generator Cleanup

Scope: read-only audit of `dev/bang-runtime/crates/bang-engine/src/{gc.rs,vm.rs}`.
No source changes made.

## 1. Rc ownership cycle (closure → env → binding → closure)

- `EnvRef = Rc<RefCell<Environment>>` (`vm.rs:12-13`).
- `FuncData.env: Vec<Env>` captures the lexical chain at `MakeFunction` time
  (`vm.rs` MakeFunction pushes `frame.env` and `frame.parents`).
- `Cell::Func(Rc<FuncData>)` is heap-managed; an environment binding holds only
  `Value::Func(idx)` (an index, not an `Rc`), so the `Rc` cycle is indirect:
  `Heap cell (Cell::Func)` → `Rc<FuncData>` → `Rc<Env>` (captured) →
  `BindingState::Initialized(Value::Func(idx))` → back to the heap cell via `idx`.
- Rust `Rc` cannot collect this cycle on its own. It is broken by GC:
  - `Heap::mark_value` for `Value::Func` captures `f.env` and calls `mark_env`
    for each captured env (`gc.rs`, `mark_value` Func arm + `mark_env`).
  - `mark_env` walks `Environment.parent` and marks every `Initialized` binding,
    including nested `Value::Func`, so reachable closures keep their envs.
  - On sweep, an unreachable `Cell::Func` is set to `None`, dropping
    `Rc<FuncData>`, which drops the captured `Rc<Env>` refs. The environment then
    drops when its strong count reaches 0.
- Reachable closures legitimately keep the cycle alive; unreachable ones are
  collected at the next `VM::gc`. No manual `Weak` is used, and none is required
  as long as sweep runs.

## 2. mark_env / mark_value coverage

- `VM::gc` (`vm.rs:5910`) marks, for every frame: `f.env` and all `f.parents`;
  for every generator with a suspended frame: `fr.env` and `fr.parents`;
  plus `globals`. Each is passed through `crate::gc::mark_env`, which follows the
  parent chain. This closes the per-iteration / block-env parent-chain gap noted
  in `agents/docs/10b-agent-d-closure-gc.md` §3.
- `Heap::mark_value` for `Func` calls `mark_env` for captured envs, so a live
  closure marks its captured env and all ancestors.
- Object/Array/Str marking follows fields/items as expected; cycles between
  objects are handled by the `cell.marked` early-return.

## 3. Generator completion cleanup (finding)

- `self.generators: HashMap<u32, GeneratorState>` is append-only: there is no
  `generators.remove` / `generators.clear` anywhere in `vm.rs`.
- Most completion paths set `st.done = true`, `st.frame = None`,
  `st.stack_seg.clear()` (e.g. `vm.rs:2425-2432`, `4274-4277`, `4312-4314`,
  `4395-4397`). These release the suspended frame and stack values.
- However, `GenBody::Func(Rc<FuncData>)` is retained in the state even after
  completion. Because GC only marks generator frames when `st.frame` is `Some`,
  the completed generator's captured function/env is *not* marked by GC, but it is
  also *not* released: the `HashMap` entry keeps `Rc<FuncData>` alive forever.
- The already-done path in `generator_return` (`vm.rs:4229-4234`) only sets
  `done = true` and does not clear `frame`/`stack_seg`; this is harmless when the
  state was already cleaned, but it does not reclaim anything.
- Impact: long-running programs that create many generators (even completed ones)
  accumulate `GeneratorState` entries and their `Rc<FuncData>`/envs, a memory
  leak independent of GC. Also `VM::gc` iterates the ever-growing map each
  collection.

## 4. Does Rc strong_count reach 0 for unreachable closures?

- For a closure that becomes unreachable (no GC root and not captured by any
  live env/frame): yes, at the next `VM::gc` the heap cell is swept, dropping
  `Rc<FuncData>` and the captured envs, provided no other strong ref exists.
- Residual strong refs that can keep an unreachable closure alive:
  1. `self.generators` entries (see §3) — completed generators retain
     `GenBody::Func(Rc<FuncData>)`.
  2. `FuncData` values stored in `private_elements` / `func_private_fields` /
     `func_private_methods` are cleaned up in `VM::gc` for dead funcs
     (`vm.rs:5978-5997`), so these do not leak beyond a collection.
  3. Frames on the call stack of suspended generators are marked only while
     `st.frame` is `Some`; cleared on completion.
- Recommendation: add completed-generator eviction to `VM::gc` (remove entries
  whose `done == true` and whose generator object is no longer reachable), or at
  least drop `body` to `GenBody::Items { items: vec![], next: 0 }` and clear
  `args`/`sent` on completion. Also consider keying generator state lifetime to
  the generator object's heap liveness.

## 5. Test coverage

- `tests/gc_stress.rs` covers cycle, nested closure, generator lifecycle,
  closure escape, and long-running loops. These pass at audit time (no changes).
- Missing: an explicit assertion that `Rc::strong_count` of a captured env
  drops to 1/0 after GC for an unreachable closure; and a test creating many
  completed generators to catch the leak in §3.

## 6. Conclusion

- The Rc cycle itself is handled correctly by the existing mark-sweep GC:
  unreachable closures are swept and their captured envs released.
- The remaining risk is not the cycle but *retention*: completed generators are
  never evicted from `self.generators`, so their `FuncData`/envs (and the map)
  grow without bound. This is the primary actionable item for GC-R4.
