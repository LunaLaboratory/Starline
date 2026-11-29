# dynamic import / import.meta の実装範囲と制限

担当: [rinne](agents/list/rinne.md)。ブランチ `dynamic-import` (起点 `fix/function-hoisting` @ `18ce317d`)。

## 実装したこと

- `import(specifier)` を oxc の `ImportExpression` としてパースし、内部 AST `Expr::ImportDynamic` → `Op::DynamicImport` に落とす。
- `Op::DynamicImport` はスタックの指定子を `ToString` し、既存の module レジストリを評価して、**Promise** を返す。
  - 成功: module namespace オブジェクトで fulfill (静的 `import * as ns` と同じ getter 付きオブジェクト、live binding を維持)。
  - 失敗: 文字列の理由で reject (例 `Module not found: missing`)。module 実行中の throw は rejection に変換し、呼出元フレームを復元する。
- Promise 反応は既存のマイクロタスクキューに載るため `.then` / `.catch` / `await` が機能する。
- `import.meta` を `Expr::ImportMeta` → `Op::ImportMetaValue` に落とし、現module名を `url` に持つオブジェクトを返す。
- `tests/dynamic_import.rs` に 13 test を追加。`cargo test` 全 green (299 unit + integration、計 421 passed / 0 failed)。
- `import.meta` は module 評価開始時にその module の環境へ1度だけ生成・キャッシュする。module 内で作った関数を外から呼んでも定義元の `url` と同一オブジェクトが見える。

## 正確な制限 (未対応 / 仕様と異なる点)

### dynamic `import()`

1. **解決先は `Vm::register_module` に登録済みの名前のみ**。ファイル I/O・Node 形式の bare specifier 解決・相対 URL 解決・fetch は無い。未登録名は reject。
2. **第2引数 (options / import attributes: `with { type: "json" }` 等) はパースするが無視する**。属性による分岐は未実装。
3. **読み込み・評価は同期**。`import()` 命令を実行した時点で module本文 (side effect を含む) が走る。非同期なのは Promise の reaction (`.then` / `await`) だけ。仕様では fetch/評価も非同期で最低1 microtask 後に observable になるため、順序が異なる。
4. **reject 理由は文字列**。`Error` オブジェクトや `TypeError` ではない (`new Error` を投げた module でもメッセージ文字列になる)。
5. **評価エラーは既存 module システムのキャッシュに従う**。失敗した module は `register_module` で再登録するまで再評価されない (副作用は1回のみ)。
6. **循環 / 自身を動的 import する場合**は「評価済み」扱いの部分 export を返す (デッドロックしないが、仕様のキュー化とは異なる)。
7. namespace オブジェクトは静的 import と共通。**完全な Module Namespace Exotic Object ではない** (`[[Prototype]]` 不変性・define/delete 等の完全な exotic 挙動は従来から未対応)。
8. 動的 import した module 内の **Top-Level Await は従来どおり未対応**。await で中断した module は「評価済み」として扱われる。
9. `import.meta` と同様に、パーサは常に module モード (`SourceType::mjs()`) で解析するため、**script としての厳密な構文判定 (早期エラー) は行わない**。

### `import.meta`

1. 公開プロパティは **`url` のみ**。`resolve()` / `main` / host から渡す任意メタデータは無い。
2. `url` の値は **登録 specifier そのもの** (例 `"m"`)。`run_source` の entry では `"<entry>"`。実ファイル URL (`file:///...`) ではない。
3. module / entry の環境に 1 つだけキャッシュするため `import.meta === import.meta` は真 (同一性は仕様どおり)。ただしキャッシュは隠し束縛 `\0starail_import_meta` で実装しており、環境を共有しない別フレーム (例: 動的 `eval` で作った独立スコープ) からは異なるオブジェクトが見える可能性がある。
4. script / entry でも `import.meta` が使えてしまう (仕様では SyntaxError)。
5. `import.meta` を直接 `console.log` した場合の表示は通常オブジェクト (`[object Object]` 系) で、仕様の host 依存表示とは異なる。

### 検証

- `cargo test --test dynamic_import`: 13 passed / 0 failed。
- `cargo test`: 全 suite green (計 421 passed / 0 failed / 0 ignored)。
- 今 turn では **Test262 は未実行** (cargo test のみ)。Cargo の成果物は D: の空き枯渇を避け C: の temp (`CARGO_TARGET_DIR`) に出力した。
