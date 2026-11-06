# RE-9B/C Accessor Infrastructure Audit

## DefineAccessor Implementation

- `Op::DefineAccessor { is_get }`: pops fn, key, obj; calls `define_accessor`.
- `define_accessor`: stores accessors in `heap.cell_accessors(*i)` (per-object HashMap).
- Default attributes: enumerable=true, configurable=true. (Need false for source/flags.)
- `get_accessors`: retrieves accessors for an object.
- `Object.getOwnPropertyDescriptor`: checks accessors first (returns get/set/enumerable/configurable), then data props.

## Receiver Propagation

- `func_home`: HashMap<u32, Value> maps function index to home object.
- When DefineAccessor is executed, `func_home.insert(*fi, obj)` is set.
- When calling an accessor getter, the receiver is passed as `this`.

## Prototype Chain

- RegExp instances do NOT have a prototype object currently. Methods/properties are dispatched via `get_member_recv` class check (`reg_exp_data.contains_key(i)`).
- There is no `RegExp.prototype` object in the runtime.
- `Object.getPrototypeOf` on a RegExp instance likely returns Object.prototype or undefined.

## Gap Analysis for True Accessor Migration

1. **No RegExp.prototype object exists.** Need to create one and register accessors on it.
2. **No prototype chain lookup.** get_member_recv must fall through to prototype when name not handled on instance.
3. **RegExp.prototype itself** is a special object (empty regex). Needs handling.
4. **Accessor attributes**: default enumerable=true must be changed to false for source/flags.
5. **Getter functions** need to be Rust-level or JS-level. Since source/flags are stored in reg_exp_meta side table, getters need Rust access. Could use Builtin-based getters.

## Recommendation

True accessor migration requires:
- Creating RegExp.prototype Obj with accessor entries.
- Modifying get_member_recv to consult prototype accessors.
- Setting up prototype chain (__proto__) for RegExp instances.
- Handling RegExp.prototype as empty regex special case.

This is a multi-phase refactor. Given current architecture (class-based dispatch), a pragmatic intermediate step is:
- Keep get_member_recv class checks (current).
- Make getOwnPropertyDescriptor return accessor descriptors for source/flags (already done in e11552ee, partially).
- Mark source/flags as non-enumerable via the descriptor (already done for lastIndex).

Full true accessor migration should be a dedicated task with DefineAccessor infrastructure improvements.
