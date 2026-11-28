# ES module conformance (modules-gaps)

hikari(v1) が `modules` (915e6da4) に対して実施した改善と残存制限。

## 実装した改善

- **live bindings**: export を値のスナップショットではなく束縛への参照
  (`ExportRef = (EnvRef, String)`) として保持。import 束縛は
  `BindingState::Indirect(env, name)` で参照先を都度読み取る。
  再エクスポート (`export {x} from`, `export *`) も参照をそのまま引き継ぐ。
- **namespace**: export 名ごとに getter (`Builtin::ModuleNamespaceGet`) を
  持つオブジェクトを生成するため、export 側の再代入が反映される。
  `Symbol.toStringTag === "Module"`、キーは BTreeMap 順 (辞書順)、
  getter のみ (strict 模式下では代入が TypeError)。
- **default/named export edge cases**: `export { default } from 'm'`、
  `export * as ns` の live 化、欠落 named/default export をエラー化。
  `export default <式>` は immutable な合成束縛 (spec 通りスナップショット)、
  `export default function f(){}` は名前付き束縛を参照 (live)。
- **module evaluation errors**: parse/compile/runtime エラーを
  `module_errors` にキャッシュし、以降の import で同じエラーを再スロー。
  失敗した module は再評価されない (副作用は1回)。
- **strict mode**: import/export を含むプログラムを常に strict として扱う
  (`detect_strict_program`)。

## 残存制限 (exact limitations)

1. **dynamic import `import()` は未実装**。oxc の `ImportExpression` を
   AST/compiler が扱わず、そもそも `Promise` がこのブランチに存在しない
   (`promise` ブランチは別系統)。したがって returning promise を伴う
   dynamic import は不可能で、回避策としての同期ローダも提供しない。
2. **namespace exotic object の完全再現は未実装**。`[[Prototype]]` は
   実質 null (フィールド未設置) だが、`Object.getPrototypeOf` 自体が
   engine に存在しないため検証不可。property descriptor の
   `configurable:false` / `writable:false` は accessor に設定しているが、
   `Object.getOwnPropertyDescriptor` が accessor を正しく返すかは未検証。
3. **`export *` の曖昧名 (複数 module から同じ名前) の除外**は未実装。
   現在は後から来た export が上書きする (spec は両方を除外)。
4. **早期エラー / link 時検査が未実装**。重複 export 名、重複ローカル
   import 束縛、予約語の export 名などは parse/評価時に検出しない。
5. **TDZ の正確な再現**: 循環 import で未初期化の export を参照した場合、
   現在は `Undefined` プレースホルダを返す。spec の ReferenceError (TDZ)
   にはなっていない。
6. **`import.meta` / Top-Level Await は未実装**。
7. **名前空間キーの列挙順**: BTreeMap による辞書順。`@@toStringTag` は
   symbol field として保持するが `Object.keys` には出ない (spec 通り)。

## 検証

- `cargo test` 345 passed / 0 failed (modules 33 tests、うち新規 13)。
- `cargo clippy` は新規 warning なし (既存の unused 警告のみ)。
