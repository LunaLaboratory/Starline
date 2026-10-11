# L2-06 R Oxc (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/oxc-project/oxc @ `7730e14c8e4dbf029a912b2e582b6d917801140d` (oxc_parser/oxc_allocator 0.153.0, 2026-10-11 sparse clone: crates)
- 方法: ローカル sparse clone の crate 構成調査 + Cargo.toml 実測。ベンチ未実施。
- 結果サマリ: arena allocator 起点の JS/TS ツールチェーン (~45 crates: parser/semantic/transformer/codegen/minifier/linter/formatter)。lang 系ランタイムの設計参考にもなる。

---

## 1. 全体構成 (sparse 内の事実)

```
oxc/
├── apps/oxlint, apps/oxc, apps/oxfmt   (CLI: linter, compiler, formatter)
└── crates/ (~45)
    ├── oxc_allocator        bumpalo 的 bump arena (Copy-on-write なし)
    ├── oxc_span / oxc_str / oxc_syntax   位置・interned文字列・共有token型
    ├── oxc_ast / oxc_ast_macros / oxc_ast_visit   AST (Zig macros) + visit
    ├── oxc_lexer / oxc_parser            字句・構文 (v0.153.0)
    ├── oxc_semantic                      scope/symbol/reference 解決
    ├── oxc_transformer / oxc_transformer_plugins   TS/ES 変換 (plugin chain)
    ├── oxc_codegen / oxc_estree          出力 (JS/ESTree JSON)
    ├── oxc_linter                         lint engine (oxlint の核)
    ├── oxc_minifier / oxc_mangler        最小化・名前圧縮
    ├── oxc_formatter                      prettier 的 formatter (多言語対応: css/json/md/yaml/toml!)
    ├── oxc_compat / oxc_data_structures / oxc_cfg / oxc_traverse  補助
    ├── oxc_napi / oxc_language_server    node 境界・LSP
    └── oxc_regular_expression / oxc_isolated_declarations  正規表現・d.ts
```

データフロー:

```
Source --[lexer]--> tokens (oxc_str interned) --[parser]--> AST in arena
AST --[semantic]--> scope/symbol table --[transformer plugins]--> 変換
変換AST --[codegen]--> JS / [estree]--> JSON
[crates only 利用] 個別の parser/linter/formatter 単独利用が可能
```

## 2. 中核 (RE)

1. **arena 設計** (`oxc_allocator`): bumpalo 由来の bump arena でノードを確保。`Box`/`Vec` ではなく arena 参照でAST。dropping は arena ごと一括 (incremental な drop 不要)。メモリ局所性・速度が目的。
2. **parser** (`oxc_parser`): 手書き + 生成のハイブリッド、estree 互換AST。error diagnostics が整備 (oxc_diagnostics)。
3. **semantic** (`oxc_semantic`): scope tree・symbol・reference 解決。linter/transformer の基盤。
4. **linter** (`oxc_linter`): rule アーキテクチャは rule trait + visitor。oxlint は単独 CLI として超高速を主張。
5. **並列化**: crates 分割と rayon 等で parser/lint をファイル並列 (oxlint の設計思想)。
6. **formatter**: prettier 互換を目指す formatter (oxfmt) — markdown/yaml/toml/json にも展開中の意欲作。

## 3. 公開 API

| 面 | 内容 |
|---|---|
| Rust crates | parser/allocator/linter/semantic 単独利用可 |
| oxlint CLI | 高速 lint。rule 設定 JSON |
| napi | node 境界 |
| oxfmt | formatter (experimental) |

## 4. 評価 (LunaLabs 視点)

| 評価軸 | 所見 | 根拠 |
|---|---|---|
| 適用層 | (a) JS/TS lint (bang-runtime のコード品質検査)、(b) parser (AST調べ)、(c) formatter (repo の JS/TS 整形) | crate 分割 |
| 設計示唆 | **arena allocator + interned str + span** は Lang/bang のランタイム設計参考になる (L2-06-W で教材化) | 構成 |
| ビルド | 中量 (~45 crates, Zig 依存は最小? build は cargo 主体) | 構成 |
| API安定性 | 0.153.0 で活跃に major bump。spec 未確定部分あり | version |
| ライセンス | **MIT** (LICENSE 確認 — SWC より制限が緩い) | LICENSE |
| 代替 | SWC (Apache-2.0, 変換が強い)、babel | L2-05 |
| リスク | 空rate な major bump 追随、一部 crate の experimental | 公開知識 |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 採用候補 (ラッパー) — lint/formatter 層**。変換層は SWC と比較の上で選択 (併用しない)。
- **Layer 推奨**: 
  - lint: oxc_linter / oxlint (最速クラス)
  - 変換 (TS除去): SWC または oxc_transformer — どちらか一方
  - bang-runtime の**中核設計には触れない** (arena 設計は参考のみ)
- 採用義務: MIT は notice のみ。version pin + major bump ウォッチ。

## 6. 一次資料

- clone: agents/temp/oss2/clones/oxc @ 7730e14 (crates, 2026-10-11)
- 各 crate Cargo.toml (version 0.153.0 実測)、repo LICENSE (MIT)

## 7. 既知の制限

- ビルド・ベンチ未実施。構成・version・license が実測。parser/semantic 内部の RE は深掘り時。
