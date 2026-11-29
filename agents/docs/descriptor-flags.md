# descriptor-flags 実装報告 (kasumi v1)

- 作業: worktree `D:/Workspace/worktree/descriptor-flags`、ブランチ `descriptor-flags`、起点 `fix/function-hoisting` @ 18ce317d。
- 変更: `dev/bang-runtime/crates/starail-engine/src/gc.rs`, `src/vm.rs`, `tests/descriptor_flags.rs`。
- 検証: `cargo test` 全 green (unit 299 / descriptor_flags 11 / 既存 integration 109 = 合計 419)。
  - ビルドは D: の空き容量不足 (残 ~72MB) のため `CARGO_TARGET_DIR=C:/Users/neko-/AppData/Local/Temp/opencode/kasumi-target` を使用。

## 実装したこと

- `gc.rs` に `DataFlags { writable, enumerable, configurable }` を追加。既定値は全部 true。
- `vm.rs` に `data_flags: HashMap<(obj heap idx, PropertyKey), DataFlags>` を追加。
  - 既存の `nonconfigurable_props` (string key のみ) と同期。
  - プロパティ削除時にフラグも削除。
- `Object.defineProperty` と `Reflect.defineProperty` を共通の `define_property_raw` に統一。
  - 部分ディスクリプタで未指定の値・フラグは既存値を維持。
  - get/set キーがあればアクセサとして定義 (Symbol キーも対応)。
- `Object.getOwnPropertyDescriptor` / `Reflect.getOwnPropertyDescriptor` が記録済みフラグを返す。
  - RegExp の special case はフラグ未記録時のみ適用 (後方互換)。
- `Object.keys` は `[[Enumerable]]` で Filter、`Object.getOwnPropertyNames` は全文字列 own key を返す。
  - Proxy の ownKeys trap だけが返すキー (descriptor なし) は従来通り残す。
  - アクセサキーも ownKeys / getOwnPropertyNames / getOwnPropertySymbols に含めるよう修正。
- `Object.freeze` / `Object.seal` / `Object.isFrozen` / `Object.isSealed` を実装。
  - 拡張不可化 + 全 own property を非 configurable、freeze はデータプロパティを非 writable。
  - 拡張不可オブジェクトへの新規プロパティ追加を代入・defineProperty 双方で拒否 (strict では TypeError)。
- `writable: false` の既存データプロパティへの代入を拒否 (strict では TypeError、sloppy は no-op)。
- `Reflect.deleteProperty` が `delete` の真偽値を正しく返すよう修正 (旧実装は `is_ok()` のみを見ていた)。

## 正確な制限 (未実装 / 近似)

1. フラグは VM 側の HashMap にのみ存在し、JS オブジェクトのヒープセルには無い。
   JSON / structuredClone / GC スナップショットには引き継がれない。
2. 完全な `ValidateAndApplyPropertyDescriptor` は未実装。
   - 非 configurable プロパティへの別値書き込みや writable false→true 変更を拒否しない。
   - データ⇔アクセサの変換制約、desc の矛盾 (value + get 等) の TypeError も未対応。
3. `enumerable` を参照するのは `Object.keys` と `getOwnPropertyDescriptor` 経由のみ。
   `Object.values` / `Object.entries` / `for...in` / `JSON.stringify` は従来どおり非 enumerable も列挙する。
4. 配列 (`Value::Arr`) の要素・length と、`Value::Arr` への defineProperty は非対応
   (`define_property_raw` は Obj / Func のみ成功)。配列の descriptor フラグは追跡しない。
5. `Object.freeze` / `seal` のプリミティブ引数は ES5 互換の no-op (ES2015+ の TypeError ではない)。
6. Proxy に対する freeze / seal は ownKeys + getOwnPropertyDescriptor + defineProperty trap を使用するが、
   invariant チェックは既存の簡易版 (string key の nonconfigurable のみ、symbol は非追跡)。
7. strict 判定は既存のフレーム単位 (`frames.last().is_strict`)。トランスパイル等で
   strict フラグが付かない経路では TypeError にならず sloppy と同じ no-op になる。
8. `super.x = v` の `define_own_data_prop` 経路は writable / 拡張不可チェックを通らない。
9. Test262 スイートは本セッションでは未実行 (cargo test のみ)。既存スクリプトは
   `crates/bang-engine` を参照しており現ブランチの `starail-engine` と不一致。
