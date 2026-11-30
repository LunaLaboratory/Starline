# Collection Test262 対応 (crash31-08)

担当: [crash31-08](../../../agents/list/crash31-08.md)(v1)
起点: `crash30/13-collection-prototype` @ `2de1c633`
対象: Test262 `test/built-ins/{Map,Set,WeakMap,WeakSet,WeakRef,FinalizationRegistry}`

## 計測

ランナー: `scripts/test262-collection.sh` (共通ポリシー、`T262_NO_BUILD=1` でビルド済み `run_file` を使用)。
test262 checkout: `/mnt/d/test262` (version 5.0.0)。対象は **889 ファイル**。

| 段階 | pass | fail | skip |
|------|------|------|------|
| baseline (2de1c633) | 244 | 533 | 112 |
| collection semantics fixes | 460 | 317 | 112 |
| runner include fix + isConstructor harness | 513 | 376 | 0 |
| final (descriptor + ctor set/add + iterable validation) | **517** | **372** | **0** |

差: **pass +273 / fail -161 / skip -112**。

## 残存失敗 (final 372) の内訳

- **ES2024/2025 機能 (212)**: `Set.prototype.{difference,intersection,union,isSubsetOf,...}`、`Map.groupBy`、`Map/WeakMap.prototype.getOrInsert*`、ES2023 の symbol-key 対応。ES2022 外のため対象外。
- **harness/仮想プロパティ制約 (~60)**: `verifyProperty` の `__t262_isConfigurable` が `delete method.name/length` で判定するが、組込み関数は `Value::Builtin` の仮想プロパティなので削除できない (``configurability mismatch``)。意味論ではなくランナー側の限界。
- **runner 側ギャップ (~15)**: `proto-from-ctor-realm` (`$262.createRealm` の intrinsic 不足)、WeakRef/FinalizationRegistry の `$262.gc` / `Function` 依存、newTarget の prototype 解決。
- **残余 in-scope (~85)**: iterator close (`return()` on abrupt)、WeakMap の symbol key、constructor species、一部の TypeError 伝播。以降の turn で対応可能。

baseline の skip 112 は `includes: [isConstructor.js]` 未対応に加え、ランナーの greedy `sed` が `features: [...]` を include  list に飲み込んでいたため。両方を修正し skip は 0 になった。
新たに実行された 112 件のうち 53 件が pass、59 件は ES2024/2025 の存在しないメソッド (`getOrInsert` / `difference`) の `not-a-constructor` テストで、対象外。

## 失敗分類 (baseline 533)

| 分類 | 件数 (概数) | 対応 |
|------|------------|------|
| ES2024/2025 機能 (`Map.groupBy`, `getOrInsert*`, Set 集合演算, `Symbol.species` の一部) | 165 | ES2022 外として対象外 |
| `Value::Method` からの `.call` / `.apply` プロパティアクセス不可 | 107 | `get_member_recv` に Method 枝を追加、`do_call_with_this` で明示 this を優先 |
| 組込み関数の own `name` / `length` が無い / length が常に 0 | ~60 | `Builtin::arity()` を追加し `builtin_own_data` と仮想プロパティを統一 |
| WeakMap/WeakSet の receiver 検証・iterable 初期化欠落 | ~80 | `require_weakmap/weakset` と constructor の iterable 読込を実装 |
| prototype / constructor / toStringTag / size の descriptor | ~30 | ctor/proto メタデータと size accessor を追加 |
| iterator の live 性・iterator prototype | ~20 | 生成元 id を保持し `next()` ごとに最新ストアを走査、`%Map/SetIterator.prototype%` を導入 |
| forEach のコールバック検証・live 性・例外伝播 | ~6 | インデックス走査と callable 検証を追加 |
| `$262.gc` / realm / `Function` intrinsic 依存 | ~15 | runner 側ギャップ (意味論変更外、別途 classified) |

## 実装内容

- `gc.rs`: `Builtin::MapSize` / `SetSize` 追加、`Builtin::arity()` (ES2022 の `Function.length`)、`is_proto_method` と `operation()` に size getter を登録。
- `vm.rs`:
  - `Value::Builtin` / `Value::Method` の own `name` / `length` を `builtin_own_data` で合成 (flags = `false,false,true`)。
  - `get_member_recv` に `Value::Method` 枝 (`.call/.apply/.bind/name/length/constructor`) を追加。
  - `do_call_with_this` で束縛済みメソッドに対して明示的 `this` を優先。
  - 6 コンストラクタの `name` / `length` / `prototype` descriptor、各 prototype の `constructor` / `@@toStringTag` / `size` descriptor を ES2022 に揃える。
  - `Map.prototype[Symbol.iterator] === entries`、`Set.prototype[Symbol.iterator] === values`。
  - `%MapIterator.prototype%` / `%SetIterator.prototype%` を導入 (`next`, `@@iterator`, `@@toStringTag`)。
  - Map/Set iterator は生成元 id を覚え、`next()` ごとに最新の `map_store` / `set_store` を読み直す (live iteration)。
  - `Map/Set.prototype.forEach` は生のストアをインデックス走査し、コールバック callable を検証。
  - WeakMap/WeakSet/WeakRef/FinalizationRegistry のメソッドは receiver の内部スロットを検証し、不適合なら TypeError。
  - WeakMap/WeakSet コンストラクタは iterable 引数を `set` / `add` 経由で読み込む。
  - FinalizationRegistry.register は holdings === target を TypeError に。

## 回帰テスト

`crates/starail-engine/tests/collection_es2022_conformance.rs` (10 tests):
constructor metadata/descriptors、method name/length/bound-call、size accessor、
symbol iterator/toStringTag、live iterator + iterator prototype、live forEach、
weak receiver validation、weak iterable + registration validation、Method プロパティアクセス。
