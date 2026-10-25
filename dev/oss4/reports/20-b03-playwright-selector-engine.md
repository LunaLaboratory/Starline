# 20-b03-playwright-selector-engine

- カテゴリ: B (クリーンルームリライト)
- 対象: Playwright selector エンジンのサブセット (`luna-selector` v0.1.0)
- 実施日: 2026/10/11 (JST)
- 実行者: subagent-B-oss20 (Supervisor [kagerou] 配下・カテゴリ B、仕様来自立実装)
- 仕様の正本: `projects/software/oss4/reports/01-playwright-analysis.md` のみ (§6 selector エンジン意味論 / §15.1 selector 解決のデータフロー)
- 成果物: `projects/software/oss4/luna-selector/`
- テスト: `cargo test` を WSL Ubuntu-24.04 で実行し、**全 53 件パス** (単体 8 / 統合 42 / ドキュメント 3)

## 要約 (3行以内)

1. Playwright の selector エンジン (parse → query → match パイプライン、`css`/`text` エンジン、空白正規化、文書順結果、最内包の text 一致) を Rust 標準ライブラリのみで独立実装し、`projects/software/oss4/luna-selector` として完結させた。外部 crate 依存ゼロ、DOM は自前の最小 arena 構造体。
2. 対応構文はタグ名/`*`/`#id`/`.class`/`[attr]` 系 (presence・`=`・`^=`・`$=`・`*=`・`~=`、引用符ありなし)/子孫結合/直接子 `>`/`,` リスト/複合セレクタ、および `css=` と `text=` (部分一致・完全一致)。不正構文は型付き `SelectorError` で Err、未一致は空リスト。
3. 統合テストは正常系 25 件 (css_selectors 18 + text_selector 7) と異常系・境界 17 件、単体 8 件の計 50 件が全パス。さらに doc-test 3 件を加えた 53 件が全て `ok`。実行ログは下記に転記した。

## クリーンルーム条件の遵守

- Playwright のソースコードは**読み・clone・参照していない**。本任務で読んだのは仕様の正本 `01-playwright-analysis.md` のみ。調査用の clone の有無確認すら行っていない (`C:\Users\neko-\AppData\Local\Temp\opencode\playwright` は検索していない)。
- 依存は標準ライブラリのみ。`Cargo.toml` の `[dependencies]` は空、外部 crate を 1 つも使用していない。
- DOM は `Rc<RefCell<..>>` も外部ライブラリも使わない自前の arena (`Vec<Node>` + `NodeId`) で実装した。
- 破壊的操作・sudo・実機接続は行っていない。git コマンドは一度も実行していない (commit は Supervisor 側)。
- 本タスクで書いたのは成果物 4 ファイル (src 4 枚・tests 4 枚・README・CHANGELOG・Cargo.toml・Cargo.lock) と本レポートのみ。他のファイルは編集していない。スクラッチ用 Python を誤って `agents/temp/` に置いたが即座に削除し、以後は承認済みの一時ディレクトリを使用した。

## 実装内容

### ファイル構成 (指定レイアウト準拠)

| ファイル | 役割 | 行数目安 |
|---|---|---|
| `Cargo.toml` | `name = "luna-selector"`, `license = "MIT OR Apache-2.0"`, `[dependencies]` 空 | 12 |
| `README.md` | 目的・用法・仕様の出典・非目標・既知制限 | 約 160 |
| `CHANGELOG.md` | 0.1.0 初期 | 約 25 |
| `src/lib.rs` | 公開 API とモジュール構成、クレート概要 doc | 約 60 |
| `src/dom.rs` | 最小 DOM (tag/attrs/children/text)、`document_order`、`text_of`、`normalize_whitespace` | 約 330 |
| `src/parser.rs` | selector 文法 → AST (`ParsedSelector` / `ComplexSelector` / `Compound` / `Condition`)、`SelectorError` | 約 700 |
| `src/engine.rs` | query / match 実装 (右から左マッチング) | 約 310 |
| `tests/common/mod.rs` | 統合テスト共通フィクスチャ (html > body > h1/div/ul/section) | 約 115 |
| `tests/css_selectors.rs` | 正常系 18 テスト | 約 230 |
| `tests/text_selector.rs` | `text=` 正常系 7 テスト | 約 100 |
| `tests/errors_and_edges.rs` | 異常系・境界 17 テスト | 約 240 |

`Cargo.lock` は再現性のために同梱 (依存ゼロなので 3 行のみ)。

### データフロー (仕様 §15.1 の写像)

```
selector String
   |
   | parse_selector()            src/parser.rs
   v
ParsedSelector { parts: Vec<SelectorPart> }        (Css(ComplexSelector) | Text{exact, value})
   |
   | query() / query_parsed()    src/engine.rs
   v
for id in doc.elements_in_document_order()   <-- 外側を文書順で巡回
    for part in parsed.parts                 <-- 内側で部分ごとに照合
        matches_complex() / text_matches() + has_matching_descendant()
   |
   v
Vec<NodeId>  (重複排除・文書順) -> Node の複製は query_nodes()
```

### 対応構文

| 分類 | 構文 | 備考 |
|---|---|---|
| タグ | `div`, `P` | タグ名は大文字小文字無視 (`eq_ignore_ascii_case`) |
| ワイルドカード | `*` | 全要素 |
| ID | `#title` | `id` 属性の完全一致 |
| クラス | `.first` | `class` の空白区切り単語一致 (`[class~=]` 相当) |
| 属性 | `[title]` | 存在判定 (値が空でも存在すればヒット) |
| 属性値 | `[data-count=2]`, `[data-count="2"]`, `[data-count='2']` | 引用符あり/なし両対応 |
| 属性値 (空) | `[data-empty=""]` | 空文字値は CSS として合法 |
| 属性演算 | `[href^=https]`, `[href$=x]`, `[href*=example]`, `[class~=list]` | 前方/後方/部分/単語一致 |
| 結合子 | `a b` (子孫)、`a > b` (直接子) | 判定は右から左、`>` は親 1 つのみ |
| 複合 | `div#box.list[data-count=2] > p.first` | 条件は AND |
| リスト | `a, b` | 和集合・重複排除・文書順で返す |
| エンジン接頭辞 | `css=...` | 素の CSS リストと等価 |
| text | `text=Hello` | 部分一致・大文字小文字無視 |
| text | `text="Hello"` | 完全一致・大文字小文字区別 |

`text=` の値は trim + 空白圧縮で正規化し、要素テキストも同正規化後に比較する (仕様 §6 の `normalizeWhiteSpace` 相当)。祖先まで巻き込んで一致する場合、**子孫側が一致する祖先は除外**して最小 (最内包) 要素だけを返す。

## テスト結果 (コンソール転記)

実行コマンド (WSL Ubuntu-24.04、日本語パスは quote で囲い wslpath は未使用):

```
wsl -d Ubuntu-24.04 -- bash -lc "cd /mnt/c/<repo>/projects/software/oss4/luna-selector && cargo test 2>&1"
```

転記 (先頭行の Compiling に含まれる絶対パスは ASCII 化のため `<repo>/projects/software/oss4/luna-selector` に置換):

```
    Finished `test` profile [unoptimized] target(s) in 3.60s
     Running unittests src/lib.rs (target/debug/deps/luna_selector-c45d234a90c88371)

running 8 tests
test parser::tests::parses_text_engine_bare_and_quoted ... ok
test parser::tests::parses_tag_id_class_and_compound ... ok
test parser::tests::parses_css_engine_prefix_and_list ... ok
test engine::tests::matches_tag_id_and_class ... ok
test parser::tests::parses_quoted_attribute_values ... ok
test engine::tests::keeps_only_innermost_text_matches ... ok
test parser::tests::rejects_broken_input ... ok
test parser::tests::parses_child_and_descendant_combinators ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/css_selectors.rs (target/debug/deps/css_selectors-b4a8a9ad837b95b3)

running 18 tests
test empty_document_yields_no_results ... ok
test matches_node_reports_scope_correctly ... ok
test child_and_descendant_can_be_chained ... ok
test compound_selectors_combine_conditions ... ok
test child_combinator_requires_direct_parent ... ok
test css_engine_prefix_is_equivalent_to_plain_css ... ok
test descendant_combinator_skips_intermediate_levels ... ok
test query_nodes_returns_node_clones ... ok
test results_are_in_document_order ... ok
test multiple_roots_are_walked_in_insertion_order ... ok
test selector_lists_union_in_document_order ... ok
test selects_by_attribute_presence_and_equality ... ok
test selects_by_class ... ok
test selects_by_id ... ok
test selects_by_tag_name ... ok
test supports_attribute_operator_subset ... ok
test tag_names_are_case_insensitive ... ok
test universal_selector_matches_every_element ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/errors_and_edges.rs (target/debug/deps/errors_and_edges-6122d168d7d76dd4)

running 17 tests
test dom_builder_reports_invalid_parents ... ok
test nodes_can_be_matched_without_document_wide_context ... ok
test query_nodes_returns_only_known_nodes ... ok
test empty_attribute_values_are_allowed ... ok
test non_matching_selectors_return_an_empty_list ... ok
test attribute_conditions_expose_their_operators ... ok
test empty_or_blank_selector_is_an_error ... ok
test attribute_values_with_whitespace_need_quotes ... ok
test broken_compounds_are_errors ... ok
test text_engine_without_value_is_an_error ... ok
test broken_combinators_are_errors ... ok
test errors_carry_a_position_or_a_reason ... ok
test trailing_garbage_is_an_error ... ok
test text_nodes_are_never_matched ... ok
test unsupported_sibling_combinators_are_errors ... ok
test unterminated_quotes_are_errors ... ok
test unknown_engines_are_errors ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/text_selector.rs (target/debug/deps/text_selector-377a3eb00f16c880)

running 7 tests
test only_innermost_matches_are_returned ... ok
test text_values_may_contain_punctuation ... ok
test bare_text_is_a_case_insensitive_substring_match ... ok
test matching_a_single_node_with_text ... ok
test text_selector_ignores_elements_without_text ... ok
test text_matches_use_normalized_subtree_text ... ok
test quoted_text_is_a_case_sensitive_exact_match ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests luna_selector

running 3 tests
test src/parser.rs - parser::parse_selector (line 317) ... ok
test src/engine.rs - engine::matches (line 75) ... ok
test src/engine.rs - engine::query (line 25) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
```

- 合計: **53 passed / 0 failed / 0 ignored** (単体 8 + css_selectors 18 + errors_and_edges 17 + text_selector 7 + doc-test 3)。終了コード 1 (失敗) は一切出ておらず、最後の実行は全て `ok`。
- 警告: `cargo test` の出力に warning は 0 件 (未使用の補助関数は実装から削除済み。`#![allow(dead_code)]` はテスト共通モジュールのみ)。
## 受け入れ条件の達成表

| # | 受け入れ条件 (Supervisor 指示) | 達成 | 根拠 |
|---|---|---|---|
| 1 | CSS サブセット: タグ名・`#id`・`.class`・`[attr=value]` | 達成 | `selects_by_tag_name` / `selects_by_id` / `selects_by_class` / `selects_by_attribute_presence_and_equality` |
| 2 | 子孫結合 (space)・`>` 直接子 | 達成 | `descendant_combinator_skips_intermediate_levels` / `child_combinator_requires_direct_parent` / `child_and_descendant_can_be_chained` |
| 3 | 複合 (例 `div.foo[data-x=1]`) | 達成 | `compound_selectors_combine_conditions` |
| 4 | `text=Hello` 部分一致・`text="exact"` 完全一致 | 達成 | `bare_text_is_a_case_insensitive_substring_match` / `quoted_text_is_a_case_sensitive_exact_match` |
| 5 | 結果は DOM ノードのリスト (出現順) | 達成 | `results_are_in_document_order` (6 セレクタで単調増加を検証) / `query_nodes_returns_node_clones` で `Vec<Node>` 版も提供 |
| 6 | `css=` 接頭辞との等価性 | 達成 | `css_engine_prefix_is_equivalent_to_plain_css` |
| 7 | 異常系: 不正な selector 構文で Err | 達成 | `broken_combinators_are_errors` / `broken_compounds_are_errors` / `unterminated_quotes_are_errors` / `unknown_engines_are_errors` / `trailing_garbage_is_an_error` ほか |
| 8 | 異常系: 存在しない要素は空リスト | 達成 | `non_matching_selectors_return_an_empty_list` (13 種) / `empty_document_yields_no_results` |
| 9 | 属性値の引用符あり/なし | 達成 | `[a=b]`・`[a="b"]`・`[a='b']` / `attribute_values_with_whitespace_need_quotes` / `empty_attribute_values_are_allowed` |
| 10 | 境界 (複数ルート・空 DOM・text ノード・`*`) | 達成 | `multiple_roots_are_walked_in_insertion_order` / `universal_selector_matches_every_element` / `text_nodes_are_never_matched` / `dom_builder_reports_invalid_parents` |
| 11 | WSL Ubuntu で `cargo test` 全通過・出力転記 | 達成 | 上記転記のとおり 53 passed / 0 failed |
| 12 | 依存は標準ライブラリのみ (外部 crate 禁止) | 達成 | `Cargo.toml` に `[dependencies]` 実体なし。`Cargo.lock` は自パッケージのみ |
| 13 | 配置: Cargo.toml / README.md / CHANGELOG.md / src/{lib,dom,parser,engine}.rs / tests/ | 達成 | 指定どおりの src 4 ファイル + tests 4 ファイル (`common/mod.rs` はフィクスチャ共通化) |
| 14 | README: 目的・用法・仕様の出典・非目標・既知制限 | 達成 | README の "What the specification is based on" で `01-playwright-analysis.md` §6/§15.1 を明記、非目標/既知制限を列挙 |
| 15 | CHANGELOG 0.1.0 初期 | 達成 | `CHANGELOG.md` |
| 16 | git コマンド未実行・playwright ソース未参照・破壊的操作なし | 達成 | git コマンド 0 回。clone 済み temp の存在確認も未実施 |
| 17 | 時間箱 40 分相当 | 達成 | 実装 + テスト + レポートで 1 セッション内に完結 |

## 既知制限 (README の Non-goals と同一)

- 擬似クラス/要素 (`:hover`・`:nth-child()`・`::before`)、`:not()`/`:is()` 非対応。兄弟結合子 `+`/`~` は明示的に `SelectorError::Unsupported` を返す。`[lang|=en]` も非対応。`i`/`s` 大文字小文字フラグ非対応。
- 対応エンジンは `css` と `text` のみ。`xpath`・`id`・`role`・`data-testid`・`nth`・`internal:*`・`_react`・`_vue`・ユーザ登録エンジンは `SelectorError::UnknownEngine` を返す (未知エンジンを黙って無視しない)。
- 1 セレクタ文字列内でエンジンを混在できない (`h1, text="Hi"` は `TrailingGarbage`)。`css=` はリスト可。
- shadow DOM 貫通・可視判定・text の layout スコアリング・7 種のクエリキャッシュ・auto-waiting は未実装。
- `role=` / ARIA 相当が無いので ARIA ベースのロケータは表現できない。
- HTML/XML パーサは持たない。DOM はプログラムから構築する (`Document::element` / `Document::text_node`)。
- text の部分一致は ASCII 大文字小文字無視のみで、Unicode の case folding は未実装。値側も空白正規化するため、空白 2 個を厳密に指定する完全一致には使えない。
- スコープ式文法 (`:scope`) は無く、スコープ要素自身も候補になる (したがって `css=html` はルートにヒットする)。
- 性能は O(候補 x 深さ) の総当たり。インデックスもキャッシュも無いのでブラウザ用途ではなく学習・試験向け。

## 次アクション

1. 【起動元/kagerou】commit をお願いする。対象は `projects/software/oss4/luna-selector/` (Cargo.toml・Cargo.lock・README.md・CHANGELOG.md・src/*・tests/*) と `projects/software/oss4/reports/20-b03-playwright-selector-engine.md` のみ。`target/` は `.gitignore` (`**/target/`) で除外済みなので混入しない。実行者名 `subagent-B-oss20` は `agents/docs/agentslist.md` に未登録 (本任務は他ファイル編集禁止のため自己追記していない)。必要なら Supervisor 側で登録・または改名されたい。
2. 【起動元】他のカテゴリ B サブエージェント (`luna-test-mini` v0.1.0、`luna-bench-stats` v0.1.0) と合わせ、`projects/software/oss4/` 配下の成果物一覧と 0.1.0 到達状況を OSS-REGISTER.md か WAVE2-BRIEFS.md に反映できる。
3. 【将来拡張】優先度高い順に (a) `+`/`~` 兄弟結合子、 (b) `:not()`/`:nth-child()` などの主要擬似クラス、 (c) `id=`・`data-testid=`・`role=` エンジン (spec 上は `data-testid` が既定テスト ID 属性名)、 (d) HTML 文字列から DOM を構築する最小パーサ。いずれも既存の AST に条件バリアントを足すだけで拡張できる形にしてある。
4. 【運用】仕様の正本を `01-playwright-analysis.md` から他レポートに差し替える場合は、README の "What the specification is based on" と CHANGELOG の出典表記を併せて更新すること。

## 実装中の修正 (デバッグ記録)

1. 初回 `cargo test` は 3 件失敗。うち 2 件はテスト側の誤り (`labels` の書式 `tag#id.class` と期待値の不一致、`#box.first` という有り得ない属性組み合わせの指定) でテストを修正。
2. 残る 1 件は**本物のバグ**: selector リスト (`span, h1`) で各部分を巡回するループの外側に置いていたため結果がセレクタ出現順になり文書順が崩れていた。候補を文書順で巡回するループを外側・部分照合を内側に倒すことで解消し、`results_are_in_document_order` / `selector_lists_union_in_document_order` で回帰を固定した。

## 出典

- 仕様の正本: `projects/software/oss4/reports/01-playwright-analysis.md`
  - §6 内蔵エンジン一覧 35 種 (`css`・`css:light`・`text`・`id`・`role`・`_react`・... 、既定テスト ID 属性名 `data-testid`)、`SelectorEngine` = `matches` / `query` 2 メソッド、`QueryContext{scope, pierceShadow}`、キャッシュ 7 種、`elementText` + `normalizeWhiteSpace`、`isElementVisible`、`layoutSelectorScore`
  - §13/§15.1 parse -> query -> match パイプライン、Node 側は意味論評価しない (injected script が評価) という分担
- 本実装で読んだ外部資料: 上記レポート以外に Playwright 関連ソース・ドキュメントは一切参照していない。




