# Test262 Proxy/Reflect ES2022 修正 (crash31-10)

- 担当: [crash31-10](../../../agents/list/crash31-10.md) (v1, subagent)
- worktree / branch: `E:/starail/worktrees/crash31-10-proxy-reflect-t262` / `crash31/10-proxy-reflect-t262`
- 起点: `eb11825f` (crash30/03-proxy-remaining の merge-preview)
- 固有 cargo target: `/mnt/e/starail-target-crash31-10-proxy-reflect-t262`
- 共有スロット: `crash30_cargo_slot.sh` (flock) 経由のみ。push しない。

## Test262 失敗分類 (ES2022)

`reports/reeval-20261130/test262-proxy.md` (pass 80 / fail 47 / skip 184) と
`reports/reeval-20261130/test262-reflect.md` (pass 16 / fail 25 / skip 112) を起点に分類した。
`test262-classification.md` の Proxy 行 (40/47 が Proxy クラス、7 が harness) に加え、
Reflect の 25 件はほぼ以下の 3 群に集約される。

| 群 | 主な失敗 | 原因 | 対応 |
|----|----------|------|------|
| Reflect.set receiver | `set-value-on-data-descriptor`, `symbol-property`, `return-false-if-receiver-is-not-writable`, `different-property-descriptors`, `call-prototype-property-set` | `Reflect.set` が第4引数 receiver を無視し `set_member` に委譲していた | `Vm::reflect_set` を新設し ES2022 9.1.9 [[Set]] (receiver 版) を実装 |
| Reflect.setPrototypeOf 戻り値 | `return-true-if-proto-is-current` (false !== true) | 非拡張オブジェクトを拡張性チェックで先に弾き、SameValue(V, current) の early return が無かった | `set_prototype_of` に step 4 (SameValue → true) を先置き |
| Reflect coercion | `get/return-value`, `has/return-boolean`, `deleteProperty/*`, `getPrototypeOf/*` の `undefined is not a function` 等 | null/undefined  targets の RequireObjectCoercible 欠落 | `Reflect.get` / `has` / `deleteProperty` に coerce チェック追加 |

Proxy 側は trap の呼出可能性 (callability) と revocation を重点対象とした。

## 修正内容 (src/vm.rs)

1. `Vm::reflect_set` / `reflect_create_data_property` を新設。`ReflectSet` ディスパッチを
   第4引数 receiver を渡す新経路へ変更。Proxy では set trap へ receiver を第4引数で渡し、
   non-configurable / non-writable / accessor の不変条件を維持。
2. `Vm::set_prototype_of` に ES2022 9.1.2 step 4 (`SameValue(V, current)` → `true`) を
   拡張性チェックより前に追加。
3. `Vm::proxy_trap` で undefined / null 以外の非 callable trap を明示的な TypeError に変更
   (旧挙動は `"undefined is not a function"`)。
4. `Reflect.get` / `Reflect.has` / `Reflect.deleteProperty` に `require_object_coercible` を追加。

## 回帰テスト

`tests/proxy_reflect_es2022.rs` (新規, 5 tests):

1. `reflect_set_honours_receiver` — receiver へ定義し target 不変 / 非 writable は false
2. `reflect_set_calls_proto_setter_with_receiver` — 継承 setter を receiver を this で呼ぶ
3. `reflect_set_prototype_of_current_returns_true` — 非拡張でも現在 proto なら true / 自己は false
4. `proxy_non_callable_trap_throws_type_error` — 非 callable trap は TypeError / undefined は委譲
5. `revoked_proxy_operations_throw_type_error` — revoke 済み Reflect.get/set/getPrototypeOf

## 検証ステータス

- **ビルド / テスト実行: 共有 cargo スロットのキュー待ち (未完了)**。
  `crash30_cargo_slot.sh` は flock で直列化されており、同時起動した多数のエージェント
  (full cargo test 等) の後方に並んでいる。スロット取得後に
  `cargo test -j 1 --test proxy_reflect_es2022 --test object_reflect_conformance --test proxy_conformance --test proxy_remaining_conformance`
  および Test262 Proxy/Reflect ランナー (`T262_NO_BUILD=1`) を実行する。
- Test262 delta の比較元は `reports/reeval-20261130/` (commit 済み)。ランナーの
  harness 方針 (`assert.throws` 対応) が reeval 時と異なるため、件数の絶対値ではなく
  失敗パターンの変化で評価する。

## 既知の未対応 (スコープ外)

- `Reflect.construct` の newTarget / cross-realm (`$262` 依存) は harness 側の課題。
- `with` 文を使う Proxy/has テストはパーサ未対応 (独立領域)。
- `Function is not defined` / 組み込み関数の property order は他エージェントの担当領域。
