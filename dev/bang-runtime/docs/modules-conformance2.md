# ES module conformance2 (hayate, branch `modules-conformance2`, base `392f7f30`)

Starail runtime (`dev/bang-runtime/crates/starail-engine`) の ES modules 準拠改善。
既存の最小 module 実装 (kagura) / live binding・namespace・早期エラー (nagisa / hoshino)
の上に、以下を追加した。

## 実装

- **評価順序**: `compiler::compile_inner` が、`import` / `export ... from` /
  `export * from` に対応する命令を宣言プレフィックスの後・本文の前に移動する。
  モジュール本文のソース位置に関わらず依存が先に評価される (ModuleEvaluation)。
  関数宣言などの instantiate 段階はそのまま残すため循環参照でも壊れない。
- **namespace exotic object**: module ごとに namespace を 1 つだけキャッシュし、
  `ns === ns2` を保証。`[[Prototype]]` は null、`[[PreventExtensions]]` /
  `[[DefineOwnProperty]]` / `[[Delete]]` / `[[SetPrototypeOf]]` は常に false
  (Object.* は TypeError、Reflect.* は false)。export は getter のみの
  non-configurable accessor で live binding を維持。循環後に増えた export は
  評価完了時に `refresh_namespace` で反映。
- **dynamic import**: 呼出しごとに新しい Promise を返すが、解決値の namespace は
  静的 import と同一 object。rejection reason は文字列ではなく `TypeError` の
  Error オブジェクト。評価失敗はこれまでどおりキャッシュされる。
- **import.meta**: module 評価開始時に meta object を生成して module 環境へ
  キャッシュ。`import.meta.url` はレジストリ名、`import.meta === import.meta`
  は真 (定義元 module の関数から参照しても同一)。
- **top-level await**: `Op::Await` を含む module は async generator として評価し、
  呼出元 (import 文で停止している frame) を残したまま停止/再開する。
  `drain_microtasks` の `step_all` 下限を module 評価中だけ呼出元の深さに固定し、
  import の完了前に本文が走り出さないようにした。
- **早期エラー / cyclic TDZ**: 重複 default export・import ローカル別名の衝突を
  既存の検査で検出。循環参照の TDZ は `typeof` でも ReferenceError。

## テスト

`crates/starail-engine/tests/modules.rs` に 15 件追加 (合計 60 件 green)。
既存 2 件は spec 準拠の評価順序に合わせて期待値/内容を更新:

- `cyclic_import_can_read_binding_initialized_before_use` は、本文位置に依存せず
  依存を先に評価する spec に合わせ、呼出時に初期化済みの live binding を読む
  `cyclic_import_can_read_live_binding_after_initialization` に変更。
- `tests/dynamic_import.rs` の rejection テストは、reason が Error になったため
  `e.name` / `e.message` を検証するように変更。

検証: `cargo test` 全 green (lib 381 + integration 群、modules 60)。
