# vm.rs / gc.rs モジュール分割計画

- 作成: 2026/11/30 [amane](agents/list/amane.md)(v1)
- 目的: ES2022 実装の並列性と locality を高め、30体並列時の競合を減らす。
- 判定: **分割する価値がある。ただし機械的なファイル分割ではなく、domain 別の深い module に分ける。**

## 1. 現状

| file | 行数 | 主な競合源 |
|---|---:|---|
| `src/vm.rs` | 27,709 | `step_all` 2,203行、`call_method` 2,220行、`get_member_recv` 790行、全 builtin 実装、GC roots、module、JSON、TypedArray、test module |
| `src/gc.rs` | 1,870 | `Builtin` enum、`needs_receiver` / `is_proto_method` / `module` / `operation` の4表、`Heap` / `Cell` / mark-sweep |

`gc.rs` は既に3つの concern が同居している。

1. JS value / property / function 型
2. builtin 識別子とメタデータ
3. heap allocation / GC

`vm.rs` は10以上の domain が1つの `impl Vm<H>` に同居している。

## 2. 設計原則

- 公開 interface は `starail_engine::vm::{Vm, Host, Op}` と `starail_engine::gc::{Value, Builtin, Heap}` を維持する。
- domain module は小さな interface と深い implementation を持つ。単なる「行を移動した薄い module」を作らない。
- 例:
  - object model module の interface は `get / set / define / own_keys / prototype`。descriptor side table や Proxy invariant は隠蔽する。
  - heap module の interface は `alloc / mark / sweep / live_count`。`Cell` / `GcCell` / mark bit は隠蔽する。
- domain 間の共通 helper は `pub(super)` に限定し、crate 全体へ公開しない。
- `Vm` の domain state は可能な限り `ObjectState` / `ArrayState` / `PromiseState` などにまとめ、`Vm` struct 自体の競合を減らす。

## 3. 推奨 module 構成

### `vm.rs` → `vm/`

```text
vm/
  mod.rs              public Vm/Host/Op、core state、run/step_all の骨格
  coercion.rs         ToNumber/ToString/ToPrimitive/ToPropertyKey/比較
  property.rs         get/set/define/descriptor/prototype/Proxy
  object.rs           Object/Reflect builtin
  array.rs            Array/species/iterator/callback
  string_regexp.rs    String/RegExp/normalize
  numeric.rs          Number/Math/BigInt
  collections.rs      Map/Set/WeakMap/WeakSet/WeakRef
  promise_async.rs    Promise/microtask/thenable/async function
  generator.rs        generator/yield*/for-of/iterator close
  typed_array.rs      TypedArray/ArrayBuffer/DataView/Atomics
  date_intl.rs        Date/Intl
  modules.rs          import/export/namespace/dynamic import/TLA
  json.rs             JSON parser/stringify/reviver
  test262.rs          $262/assert/harness dispatch
  gc_roots.rs         Vm 側の GC root 収集
  unicode.rs          Unicode normalization helper
  tests.rs            既存 vm unit tests
```

`step_all` と `call_method` は最初から全部分解しない。まず domain method を別 file の `impl Vm<H>` に移し、central dispatch だけを `mod.rs` に残す。新しい Op を追加する lane だけが central dispatch を編集する。

### `gc.rs` → `gc/`

```text
gc/
  mod.rs              public re-export
  value.rs            Value/FuncData/Accessor/DataFlags/ObjKey/PropertyKey
  builtin/
    mod.rs            Builtin enum と domain dispatcher
    object.rs         Object/Reflect/Proxy の metadata
    array.rs          Array/Iterator の metadata
    string_regexp.rs  String/RegExp の metadata
    numeric.rs        Number/Math/BigInt の metadata
    collections.rs    Map/Set/Weak* の metadata
    promise_async.rs  Promise/async/generator の metadata
    typed_array.rs    TypedArray/ArrayBuffer/DataView/Atomics の metadata
    date_intl.rs      Date/Intl の metadata
    modules_json.rs   Module/JSON/Test262 の metadata
  heap.rs             Cell/GcCell/Heap allocation/mark/sweep
  mark.rs             mark_value/mark_env
```

`Builtin` enum 自体は1か所に残すが、4つの巨大 match を domain helper へ分岐する。これにより、新しい builtin の追加は「enum + 担当 domain file」で完結し、4表を全 agent が同時編集する競合を減らす。

## 4. 移行手順

各 phase は behavior-preserving とし、直後に full cargo と対象テストを実行する。

1. **基盤 snapshot**: canonical baseline を保存し、module skeleton と re-export を追加。
2. **低リスク移動**: Unicode normalization、JSON parser、numeric coercion、pure helper を移動。
3. **builtin install 分離**: `install_*` を domain file へ移動。
4. **property/object 分離**: descriptor/prototype/Proxy を `property.rs` / `object.rs` へ。
5. **async/generator/typedarray/module 分離**: 各 lane が所有する file を独立化。
6. **Builtin metadata 分離**: 4 match を domain dispatcher 化。
7. **test 分離**: `vm.rs` 内の unit test を `vm/tests.rs` または integration test へ。
8. **state grouping**: `Vm` struct の domain 別 side table を state struct に集約。

## 5. 並列性への効果

| 構成 | 効果 |
|---|---|
| 6体・分割なし | 現行 plan の35–60営業日。vm.rs/gc.rs の統合競合は残る |
| 6体・分割あり | 保守性は向上するが、分割10–20営業日が先行し、ES2022 達成はむしろ遅い |
| 30体・分割なし | 30–50営業日、高競合時60日超。非推奨 |
| 30体・分割あり | 分割10–20営業日 + 実装25–40営業日 = 35–60営業日。競合は減るが verification は直列のため劇的には短縮しない |

**結論: 30体を活かすなら分割は前提。6体で進めるなら全面分割は ES2022 達成の critical path を延ばすため非推奨。**

## 6. リスク

- Rust の module privacy により、多数の helper を `pub(super)` にする必要がある。
- `Vm` struct と `Builtin` enum は引き続き共有 file なので、完全な競合解消ではない。
- `step_all` / `call_method` の central dispatch は残る。
- 移動中の import 漏れ・可視性変更・GC root 漏れが回帰を招く。
- module 分割と ES2022 意味実装を同時に行うと、失敗原因の切り分けが困難。

## 7. 推奨

- ES2022 を6体で進める場合は、**今は分割せず、`gc.rs` の Builtin metadata 分離だけを後続の保守改善として実施**。
- 30体を強制する場合は、**既存10 branch を統合した後、behavior-preserving な module 分割を10–20営業日で実施し、その後 domain lane を並列化**する。
- 分割の完了条件は「公開 interface 不変 + full cargo 0 failed + 既存 Test262 の回帰なし」。
