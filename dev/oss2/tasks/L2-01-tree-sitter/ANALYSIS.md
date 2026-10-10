# L2-01 R tree-sitter (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-10 (utc+9) — 再作成 (外部掃去で一度消失、git 未追跡だったため)
- 対象: https://github.com/tree-sitter/tree-sitter — shallow clone @ `88b21461c73a3f9976bf23fa0b0bff9fc979aa2d` (version 0.28.0, depth-1, 2026-10-10 取得)
- 方法: ローカル clone の構造調査 (ディレクトリ・Cargo.toml・主要シンボル grep)。コンパイルは未実施 (W ファセットが tsmini として検証)。公式ドキュメントは公開知識として参照。
- 結果サマリ: C コア (GLR 的増分パーサ) + Rust ラッパ群の二層構成。Rust 側 ~60k LOC / C 側 ~16k LOC。増分は get_changed_ranges + subtree reuse が中核。

---

## 1. 全体構成 (事実)

```
tree-sitter/
├── lib/            C ランタイム (コア。~16k LOC)
│   ├── parser.c        GLR パーサ本体 (ts_parser__*: push/advance/reduce、stack 操作)
│   ├── subtree.c       不変 CST ノード (refcount、比較、静的最大コスト要約)
│   ├── stack.c         パーサスタック
│   ├── lexer.c         外部lexer生成コードを呼ぶ薄い層 (unicode 対応)
│   ├── language.c      TSLanguage 構造体 (テーブル/シンボル/フィールド/lex 関数)
│   ├── node.c / tree.c / tree_cursor.c   公開ノード・ツリー・カーソル API
│   ├── query.c         S式パターン照会 (captures)
│   ├── get_changed_ranges.c  旧ツリーと新入力の差分 (増分の要)
│   ├── error_costs.h   エラー回復のコスト係数
│   └── unicode/        ICU 由来の utf8/utf16 テーブル
├── crates/
│   ├── language    Language 型 (FFI 安全なラッパ)
│   ├── generate     grammar.json/DSL → C コード生成 (テーブル生成器)
│   ├── loader       実行時の grammar 検索・ビルド・動的ロード
│   ├── highlight    シンタックスハイライト (injection 対応)
│   ├── tags         タグ抽出 (シンボル一覧)
│   ├── cli          公式 CLI (build/parse/test/highlight)
│   ├── config       設定ファイル
│   └── xtask        ビルド支援
├── test/, docs/  公式 grammar・corpus とドキュメント
└── Cargo.toml (workspace, edition 2024, default-members=[crates/cli])
```

データフロー:

```
grammar (js/DSL) --[crates/generate]--> parser テーブル (C コード / src/parser.c)
parser テーブル --[language.c]--> TSLanguage (関数テーブル)
ソース文字列 --[lexer.c + parser.c]--> Subtree 木 (node.c)
Subtree 木 --[tree_cursor.c]--> 巡回 / [query.c]--> パターン照会
編集 --[tree_cursor edit]--> get_changed_ranges --> 影響部分のみ再パース (parser.c)
Rust からは unsafe FFI 経由 (crates/language の薄いラッパ)
```

## 2. 中核アルゴリズム (RE)

1. **パーサ (parser.c)**: LR 的 shift/reduce を多分岐で贅沢に探索するスタックベース。`MAX_VERSION_COUNT`(6)・`MAX_SUMMARY_DEPTH`(16) 等のヒューリスティクス定数、エラーコスト (`error_costs.h`) で「最良の解釈」を選ぶ。競合時は ERROR ノードで回復。 (ソースの定数・関数名から確認。推測: 並列 LR 探索の実装詳細)
2. **subtree (subtree.c)**: 不変・refcount・共有。size/bytes/エラー要約のキャッシュ、変更コスト比較が部分再パースの判断材料。
3. **増分 (get_changed_ranges.c)**: 新旧ツリーの同一定位 → 変更レンジ算出。カーソル edit 通知 (tree_cursor edit) で位置補正 → 該当範囲の subtree のみ差し替え。エディタ編集のキーストローク単位を想定。
4. **query (query.c)**: S式パターン (Node 型・フィールド・#predicate) のマッチ。captures ストリーミング。
5. **外部 lexer**: 生成された外部スキャナは WASM/共有ライブラリとしてコンパイル・ロードされる設計 (wasm_store.c)。エディタが grammar を動的ロードする前提の供給網が存在。

## 3. 公開 API 面 (事実・抜粋)

| 面 | 主要 API | 安定性 |
|---|---|---|
| C ABI (lib/include) | ts_parser_new/parse_set_language/ts_parser_parse、ts_tree_root_node、ts_node_child/field、ts_tree_cursor、ts_query_new/matches | バージョン 0.x だが ABI は言語バージョンで管理 (MAX_VERSION_COUNT) |
| Rust (crates/language) | Language::try_from_fn、Parser::new/set_language/parse、Tree/Node/QueryCursor | semver 0.28。生成 crate との組み合わせ |
| 生成物 | 各言語 grammar が生成する `tree-sitter-<lang>` crate (Language 不変関数) | grammar 側ライセンスは各 grammar 依存 |

## 4. 評価 (LunaLabs 視点) — 推測と提案を含む

| 評価軸 | 所見 | 根拠 |
|---|---|---|
| 適用層 | Lang の構文ハイライト・ツリー構造評価・エディタ連携のみ。**Lang の独自パーサ代替ではない** (catalog の注意どおり) | AST 互換は Lang 仕様次第 |
| 導入コスト | 中。C ランタイムのビルド (CMake or cc crate) + 言語 grammar 生成 (generate crate)。Rust binding の安全側は薄い | lib/ が C |
| パフォーマンス | 増分 parse が強み。初回 parse は LR 標準的 | get_changed_ranges/subtree reuse 設計 |
| API 安定性 | 0.28。破壊的変更は minor で起きうるが、ABI は言語バージョンで後方互換運用 | CHANGELOG 運用 (公開知識) |
| 代替 | 独自 LALR (L2-01-W で並行実装中)、comby、antlr。ツリークエリの代替は乏しい | — |
| リスク | grammar 共有ライブラリの動的ロード (サプライチェーン)、C 実装のメモリ安全、grammar ごとのライセンス混在 | loader crate 存在、lib/ が C |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 採用 (依存利用) + ラッパー**。クリーンルーム再実装 (tsmini) は教育・フォールバック目的で併存可。
- **Layer 推奨**: Lang の「構文ハイライト/構造ナビゲーション/クエリ」層のみ採用。Lang のパーサ中核・コンパイラ基盤は非採用。
- 採用時の義務: 使用する grammar のライセンス確認・NOTICE 表記、バージョン固定。

## 6. 一次資料

- 本 clone: agents/temp/oss2/clones/tree-sitter @ 88b2146 (2026-10-10)
- 公式 README・docs (clone 内)、lib/include/tree_sitter/api.h
- 注: clone は temp (未 commit)。SHAs は再取得時に変わりうる。

## 7. 既知の制限 (このレポートの)

- コンパイル・ベンチは未実施。数値主張なし。
- `tree_cursor` の edit API 詳細は公開知識ベース (clone 内シンボル確認済)。
