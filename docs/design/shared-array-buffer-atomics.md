# SharedArrayBuffer / Atomics Foundation Design

Branch: `atomics` (from `fix/function-hoisting` @ 18ce317d)
Engine: `dev/bang-runtime/crates/starail-engine`

## 1. Current VM state (why this is a foundation, not full ES2022)

The VM has no `ArrayBuffer`, no `TypedArray`, no `DataView`, no agent/worker model:

- `Value` has `Obj/Arr/Func/Proxy/Builtin/Method/...` but no buffer/view variant.
- Object state lives in `Heap::Cell::Obj { fields: BTreeMap<String, Value>, accessors, ... }`.
- There is no way to index raw bytes, and no shared-memory/threading concept.

Therefore a literal ES2022 `Atomics.load(int32Array, 0)` cannot be exercised yet.
This branch implements the *storage and dispatch layer* that typed arrays will plug
into, plus a working non-standard fallback so Atomics is testable today.

## 2. Storage model

`src/shared_memory.rs`:

```rust
pub type SharedBytes = Rc<RefCell<Vec<u8>>>;   // clones alias the same bytes

pub enum ElementKind { Int8, Uint8, Uint8Clamped, Int16, Uint16, Int32, Uint32 }

pub struct SharedView {
    pub buffer: u32,          // shared buffer id
    pub byte_offset: usize,
    pub elements: usize,
    pub kind: ElementKind,
}
```

`Vm` gains:

- `shared_buffers: HashMap<u32, SharedBytes>` — buffer id -> bytes (id monotonic, never reused).
- `shared_views: HashMap<u32, SharedView>` — view id -> descriptor.
- `next_shared_buffer_id`, `next_shared_view_id`.

An `SAB` is still a normal `Value::Obj(u32)` with a hidden field:

- `"\0SharedArrayBuffer" -> Value::Number(buffer_id)` (filtered from `Object.keys` and
  `structuredClone` field walking, so it is not observable as a JS property).
- `"\0SharedView" -> Value::Number(view_id)` on a typed-array object (future).

Rationale for hidden fields over a new `Value` variant: no changes to the ~15 exhaustive
`match` sites in `vm.rs`/`gc.rs`, and existing GC marking/cloning of objects just works.
`Rc<RefCell<Vec<u8>>>` gives sharing between an SAB and every view over it.

## 3. API shape for the future typed-array work (coordination point)

`Vm::define_shared_view(&view_obj, &sab_obj, byte_offset, elements, ElementKind::Int32)`
is the registration hook. When typed arrays land, their constructor/prototype code calls
it once per view object. **Atomics needs no changes** after that:

```
Atomics.load(target, index)
  -> Vm::atomics_target(target)
       1. if target has "\0SharedView": resolve SharedView -> (bytes, offset, count, kind)
       2. else if target has "\0SharedArrayBuffer": whole buffer as Uint8 (fallback)
       3. else TypeError
```

`ElementKind::from_name("Int32")` is provided so a typed-array constructor can derive the
descriptor from its constructor name. `read_bits` / `write_bits` / `decode` / `mask` are
little-endian and width-aware; adding `BigInt64`/`BigUint64` means extending those four
functions plus `ElementKind`, not changing Atomics dispatch.

## 4. Exposed global API today

- `SharedArrayBuffer(length)` / `new SharedArrayBuffer(length)` — zero-filled bytes;
  `RangeError` for negative, fractional, NaN or > 2^31.
- `SharedArrayBuffer.prototype.byteLength` getter (accessor, receiver-aware).
- `SharedArrayBuffer.prototype.slice(start, end)` — returns a **new** SAB with copied
  bytes (spec behaviour; negative indices counted from the end).
- `SharedArrayBuffer.isView(x)` — always `false` (no TypedArray/DataView exists yet).
- `String(sab)` -> `[object SharedArrayBuffer]`; `sab instanceof SharedArrayBuffer` works.
- `Atomics.load/store/add/sub/and/or/xor/exchange/compareExchange/isLockFree`.
  Target is a typed-array-like view registered via `define_shared_view`, or an SAB
  directly (treated as `Uint8` elements — **non-standard extension**, explicitly a
  stopgap until typed arrays exist).

## 5. Exact limits

1. **No typed arrays / DataView / ArrayBuffer.** `Atomics` cannot be called with a spec
   `Int32Array` because none exists. Direct SAB means Uint8 element width.
2. **No 64-bit element kinds.** `BigInt64Array` / `BigUint64Array` are not representable;
   `Atomics.isLockFree(8)` returns `false`. `Atomics` with a BigInt value throws `TypeError`.
3. **No `Atomics.wait` / `Atomics.notify` / `waitAsync`.** There is no agent/worker
   model and no blocking primitive, so these methods are not installed at all (accessing
   them yields `undefined`).
4. **No real memory ordering / atomicity.** Operations are sequentially consistent only
   because the VM is single-threaded and synchronous. `Rc<RefCell<Vec<u8>>>` is *not*
   thread-safe; cross-agent sharing requires a different backing store.
5. **Side-table lifetime.** `shared_buffers` / `shared_views` entries are never reclaimed
   when their JS objects are GC'd (ids are monotonic so no aliasing bug). A future GC hook
   should prune entries whose owning object is unreachable.
6. **Length cap.** Allocation is capped at 2^31 bytes to avoid OOM. Spec `ToIndex`
   allows up to 2^53-1.
7. **`SharedArrayBuffer.prototype[Symbol.toStringTag]`** is not installed (symbol
   support in this VM is partial); `String(sab)` uses the special case in `to_js_string`.
8. **`Object.prototype.toString.call(sab)`** still yields `[object Object]`; only
   `String()`/`to_js_string` has the SAB tag.
9. `structuredClone(sab)` is rejected as a built-in-prototype instance (already existing
   behaviour), not with a spec `DataCloneError` message.

## 6. Verification

`cargo test` in `dev/bang-runtime/crates/starail-engine`:

- 308 lib tests pass (was 298 before this branch; +7 integration/behaviour tests
  in `vm.rs` and +3 unit tests in `shared_memory.rs`).
- All integration test binaries pass (9 / 3 / 1 / 5 / 33 / 18 / 30 / 10 / 0).
- Note: because the D: volume was nearly full, builds used
  `CARGO_TARGET_DIR=C:\Users\neko-\AppData\Local\Temp\opencode\starail-target`.

Focused tests: `shared_array_buffer_basics`, `shared_array_buffer_length_validation`,
`shared_array_buffer_slice_copies_bytes`, `atomics_rmw_via_shared_buffer`,
`atomics_errors_and_lock_free`, `atomics_with_registered_typed_array_view`,
`shared_memory::tests::*`.
