# L2-05 R SWC (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/swc-project/swc @ `b86e5c99f034e33b8bf85b2dd3a790c787fe9481` (swc_ecma_parser 46.0.0, 2026-10-11 sparse clone: crates + packages)
- 方法: ローカル sparse clone の crate 構成調査 (120+ crates) + Cargo.toml の依存確認。ベンチ未実施。
- 結果サマリ: JS/TS の parse→AST→transform→codegen を细粒度 crate に分割した Rust monorepo。型除去 (fast strip)・トランスパイル・minifier まで覆盖。bang-runtime 周辺の「TSを吐ける/検査できる」層に適合。

---

## 1. 全体構成 (sparse 内の事実)

```
swc/ (monorepo, 120+ crates)
├── crates/
│   ├── swc_ecma_lexer      字句解析
│   ├── swc_ecma_parser     TS/TSX/JS パーサ (v46.0.0)
│   ├── swc_ecma_ast        AST (span 重視, derive 生成)
│   ├── swc_ecma_visit      Visit/Fold トレイト (変換フレームワーク)
│   ├── swc_ecma_transforms_*  es20xx/proposal/typescript/react/module/optimization...
│   ├── swc_ecma_codegen    JS 出力 (+ sourcemap)
│   ├── swc_ts_fast_strip   TS 型の高速除去
│   ├── swc_ecma_minifier   最小化
│   ├── swc_common          スパン・ソースマップ・diagnostics 基盤
│   ├── swc_sourcemap       sourcemap 生成
│   ├── swc_allocator/swc_arena/swc_atoms   arena・ interned atom
│   ├── swc_plugin*         WASM プラグイン (wasmer/wasmtime backend)
│   └── swc_css_*/swc_html_*/swc_xml_*    他言語への展開
├── packages/               npm 配布物
└── node bindings          napi 経由 (transformSync API)
```

データフロー:

```
Source (ts/tsx/js) --[lexer]--> tokens --[parser]--> AST (spans付き)
AST --[transform chain (Visit/Fold)]--> 例: TS型除去・ES20xx降格・JSX変換
降格AST --[codegen]--> JS + sourcemap --[napi]--> Node API
```

## 2. 中核 (RE)

1. **AST 設計** (`swc_ecma_ast`): enum ベースのノード + `#[ast_node]` derive (visit/serde 等を自動生成)。全ノードが `Span` を持つ (diagnostics・sourcemap の基盤)。
2. **parser** (`swc_ecma_parser`): 手書き + 生成のハイブリッド。tsx/jsx の両立、lookahead、エラー回復。TS 46.0.0 (2026 現在も活跃)。
3. **Visit/Fold フレームワーク** (`swc_ecma_visit`): `Visit`/`Fold` トレイトで AST を巡回・変換。pass の合成が容易。
4. **transforms**: crate 単位で ES 年別・proposal・TS・react・module・optimization を分割。任意に選択適用。
5. **プラグイン**: WASM (wasmer/wasmtime)。sandbox 境界を持つ拡張。
6. **共通基盤**: `swc_common` (spans, diagnostics, source map 読み書き)、`swc_allocator` (bump arena)。

## 3. 公開 API

| 面 | 内容 |
|---|---|
| Node (napi) | `transformSync(code, {filename, jsc, ...})`, minify, parse |
| Rust crates | swc_ecma_parser 等を単独利用可 (swc_core で再輸出) |
| plugin | WASM plugin runner (sandbox) |
| SWC Explorer | web での即時試行 (評価に便利) |

## 4. 評価 (LunaLabs 視点)

| 評価軸 | 所見 | 根拠 |
|---|---|---|
| 適用層 | **JS/TS 周辺**: (a) TS 型除去 (bang-runtime の .ts 読込に有用)、(b) lint 検査、(c) minify。bang-runtime の中核(AST/VM)とは別物 | crate 分割 |
| 部分利用 | parser + ast + codegen のみで自己完結可能 (transform 不要) | crate 粒度 |
| ビルド | 中〜重い (120 crates, swc_allocator は C 依存)。部分crateビルドで軽減可能 | 構成 |
| API安定性 | semver 46.x。pass 1b 的な破壊的変更の歴史あり (major bump が激しい) | 公開知識 |
| ライセンス | **Apache-2.0** (LICENSE 確認) | LICENSE |
| 代替 | oxc (L2-06)、babel (JS, node 依存)、独自 (L2-05-W の swcmini) | — |
| リスク | crate数の多さ (逆に選択可取)、major bump 追随コスト、Turborepo 等のCI複雑性 | 構成・公開知識 |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 採用候補 (ラッパー)**。Lang/bang-runtime からは `swc_ts_fast_strip` または parser+codegen を薄く包む。フルcompilerは使わない。
- **Layer 推奨**: bang-runtime への TS 対応は「SWC 依存 (型除去)」vs「oxc (検査・lint)」vs「swcmini (教育用)」の使い分け。**bang-runtime の中核は乗っ取らない** (natsune 領域と明確に分離)。
- ionects: 採用時に version pin + major bump ウォッチ。

## 6. 一次資料

- clone: agents/temp/oss2/clones/swc @ b86e5c9 (crates + packages, 2026-10-11)
- 各 crate の Cargo.toml (名前・version 実測)、repo LICENSE (Apache-2.0)
- swc 公式 docs / SWC Explorer (検証用)

## 7. 既知の制限

- ビルド・ベンチ未実施。crate 名・version と構造が主な実測。parser 内部 (字句/構文) の RE は深掘り時に。
