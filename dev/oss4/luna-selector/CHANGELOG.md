# 変更履歴 - luna-selector

## 0.1.0 (2026-10-11)

### 追加
- 初期リリース。Playwright selector エンジンのサブセットを Rust (標準ライブラリのみ) で独立実装。
- 最小 DOM (`src/dom.rs`): tag / attrs / children / text の arena 表現、`document_order`、`text_of`、空白正規化。
- パーサ (`src/parser.rs`): タグ名・`*`・`#id`・`.class`・`[attr]` 系 (presence / `=` / `^=` / `$=` / `*=` / `~=`、引用符ありなし)、子孫結合 (space)、直接子 (`>`)、`,` リスト、複合セレクタ。
- `text=` エンジン: `text=Hello` (部分一致・大小文字無視)、`text="Hello"` (完全一致・大文字小文字区別)。値は空白正規化。
- エンジン (`src/engine.rs`): parse -> query -> match パイプライン、右から左マッチング、文書順結果、重複排除、`text=` の最内包要素のみ返却。
- 公開 API: `query` / `query_nodes` / `query_parsed` / `matches` / `matches_complex` / `matches_compound` / `text_matches` / `parse_selector` ほか。
- テスト: `tests/css_selectors.rs` (正常系)、`tests/text_selector.rs` (text エンジン)、`tests/errors_and_edges.rs` (異常系・境界) と各モジュールの単体テスト。

### 非目標・既知制限
- 擬似クラス/要素、`:not`/`:is`、兄弟結合子 (`+`/`~`)、`[lang|=en]`、`i`/`s` フラグは非対応。
- 対応エンジンは `css` と `text` のみ。`xpath` / `id` / `role` / `data-testid` 等は `SelectorError::UnknownEngine` を返す。
- shadow DOM 貫通、可視判定、layout スコアリング、キャッシュ、auto-waiting は未実装。
- HTML/XML パーサは非搭載 (DOM はプログラムから構築する)。

### 注意
- 本実装は設計メモ `projects/software/oss4/reports/01-playwright-analysis.md` (セクション 6・15.1) のみを仕様として読んで作成した。Playwright のソースコードは読んでいない。
