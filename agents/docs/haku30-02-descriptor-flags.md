# haku30-02 descriptor-flags 修正報告

- agent: [haku30-02](agents/list/haku30-02.md) (v1)
- worktree: `E:/starail/worktrees/haku30-02-descriptor-flags`
- branch: `haku30/02-descriptor-flags`
- base: `1b8a490e` (flash32 全ブランチ統合 + Wave 4 後)
- 種別: 実装 + 回帰テスト (Test262 再評価は未実施、ES2022 claim なし)

## 対象

記述子フラグ (writable / enumerable / configurable) の既定値と、
共通 `prop_flags` 経路 (`stored_flags` → `builtin_own_data` → `DataFlags::DEFAULT`)
上での遷移。既に統合済みの flash32-09 の共通化を前提に、残っていた以下を修正した。

## 変更内容

1. **クラス要素の既定フラグ**
   - `Op::DefineAccessor` に `enumerable: bool` を追加。クラスの getter/setter は
     `enumerable: false`、オブジェクトリテラルの accessor は `enumerable: true` を
     コンパイラが渡す。`define_accessor` が受け取った値を Accessor に反映する
     (computed symbol key の object literal accessor も列挙可能に補正)。
   - `define_method` の文字列キー経路でも
     `DataFlags { writable: true, enumerable: false, configurable: true }` を
     `set_prop_flags` で記録 (従来はシンボル経路のみ記録し、文字列経路が
     `DataFlags::DEFAULT` に落ちていた)。

2. **組み込み own property の値と遷移**
   - `builtin_own_data` の `Value::Func` の `name` / `length` で、
     `defineProperty` により `func_props` に明示記録された値を優先し、
     未記録時だけ函数定義から合成する。これにより部分ディスクリプタ遷移後も
     共通経路が新しい値を返す (旧実装は常に合成値を返し遷移が見えなかった)。

3. **既存テスト期待値の訂正**
   - `tests/symbol.rs::computed_symbol_method_and_accessor_are_real_symbol_keys` が
     object literal の computed symbol accessor に `enumerable: false` を期待していたが、
     ES2022 では `true` が正しいため期待値を 1 行訂正。

4. **回帰テスト** `tests/descriptor_flags_defaults.rs` (5 件)
   - クラス method / getter / setter / static / computed string / computed symbol の
     非列挙・configurable、object literal の accessor/method は列挙可能なまま。
   - 組み込み関数の `name` / `length` / `Math.PI` のフラグ。
   - `Function.length` の writable/enumerable/value 遷移が共通フラグへ記録されること。
   - 通常オブジェクトの非 configurable 遷移拒否 / configurable 遷移許可。

## 検証

- low-memory 設定 (`CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_INCREMENTAL=0`, `-j 1`, 専用 `CARGO_TARGET_DIR`)。
- 新規回帰: 5 passed / 0 failed。
- 既存 descriptor 系: `descriptor_common` 6/6, `descriptor_flags` 13/13。
- 全回帰: `cargo test -j 1 --no-fail-fast` → 74 suites / 1339 passed / 0 failed
  (ログ `agents/temp/haku30-02-full-regression2.log`; PowerShell の終了コード 1 は
  既存 warning の stderr リダイレクトによるもので、テスト結果は全て ok)。
- push なし。他 worktree に干渉なし。

## 未対応 (意図的なスコープ外)

- `Value::Builtin` に対する `define_property` の無条件成功 (`vm.rs` の early-return) は
  残した。builtin 用フラグ/accessor 格納の追加が必要で、Proxy invariant 側
 (RC-7) と分離して扱う。
- 配列 / TypedArray の own-property 特殊経路、完全な VAP の TypeError 境界、
  Proxy invariant の統合は対象外。
