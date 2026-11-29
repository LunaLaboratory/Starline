# proxy-remaining-conformance 引継ぎメモ

- 担当: [kagetsu](../../../agents/list/kagetsu.md) (v1)
- worktree: `E:/starail/worktrees/proxy-remaining-conformance` / branch `proxy-remaining-conformance`
- 起点: `integration-round2` @ `a3720572`

## 範囲

既存 Proxy 実装 (per-instance prototypes 統合済み) を拡張し、残りの ES2022 Proxy 挙動を補完した。

- **callable target**: Proxy の IsCallable を target に依存させる (`is_callable_value` が target を再帰解決)。`typeof` は callable proxy で `"function"`、非 callable proxy で `"object"`。`Op::Typeof` / `Op::TypeofVar` の重複判定を `type_name` に一本化。call / construct 経路で非 callable target を明示的に TypeError 化 (apply / construct trap が誤って呼ばれないように)。
- **getOwnPropertyDescriptor 不変条件**: trap 結果の ToPropertyDescriptor 検証を追加。`get` / `set` が callable でも undefined でもなければ TypeError。
- **revocation**: `instanceof` が Proxy の `[[GetPrototypeOf]]` / `[[Get]]` を通るようにし、revoke 済み Proxy で catch 可能な TypeError になるようにした (左辺・右辺両方)。
- 既存の defineProperty / deleteProperty / ownKeys / getPrototypeOf / setPrototypeOf / isExtensible / preventExtensions / apply / construct の不変条件は既に動作しており、回帰がないことを確認した。

## テスト

`dev/bang-runtime/crates/starail-engine/tests/proxy_remaining_conformance.rs` を新規追加 (7 tests):

1. callable target の typeof / call / Reflect.apply / Reflect.construct
2. getOwnPropertyDescriptor trap の accessor callable 検証
3. ownKeys trap の順序保持と Symbol 重複の拒否
4. defineProperty trap が false のときの Reflect / Object の挙動
5. 非拡張 target で同一 proto の getPrototypeOf / setPrototypeOf
6. revoke 済み callable proxy の typeof と呼び出し
7. instanceof の Proxy 経由と revocation

検証 (低メモリ設定: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo test -j 1`):

- `cargo test -j 1 --test proxy_conformance --test proxy_remaining_conformance` → 7 + 7 all pass
- `cargo test -j 1 --no-fail-fast` → 既存の失敗 13 件 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) はクリーンな起点 `a3720572` でも同一。新規回帰なし。

## 注意 (ビルド環境)

`CARGO_TARGET_DIR` を複数 worktree で共有すると、先にビルドした別 worktree の rlib が使われ、ソース修正が反映されないことがある (当セッションで発生)。worktree ごとに固有の target dir を使うこと。当セッションの最終検証は `E:/starail-target-prc-green` を使用。
