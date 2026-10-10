# L2-01 S tree-sitter セキュリティ監査

- 実施日: 2026-10-10 (utc+9)
- 対象: https://github.com/tree-sitter/tree-sitter @ `88b21461c73a3f9976bf23fa0b0bff9fc979aa2d` (v0.28.0, depth-1)
- 方法: (1) LICENSE 原本確認 (2) ローカル静的検査: `lib/src/*.c` の危険関数 grep・`crates/loader/Cargo.toml` 依存確認・`wasm_store.c` 規模 (3) 公開アドバイザリ検索 (GitHub Security Advisories / CVE 経由の web 検索)。**外部へのスキャン・負荷は一切なし。**

## 1. ライセンス検証 (事実)

- `lib/` と workspace: **MIT License (MIT)** — "Copyright (c) 2018 Max Brunsfeld"
- `lib/src/unicode/`: ICU 由来 (unicode/ICU_SHA, unicode/LICENSE を同梱) — 派生物の帰属表示が必要
- `lib/src/wasm-stdlib/libc/`: 同梱 libc 実装 (LICENSE 同梱)
- 結論: 本体 MIT。**各言語 grammar は別リポジトリ・別ライセンス** (例: Rust grammar は MIT 等、個別確認要)。採用時は使用 grammar のライセンスを台帳に載せること。

## 2. 既知脆弱性 (調査結果・事実)

- GitHub Security Advisories / CVE を2回の web 検索で調査: **本調査範囲で tree-sitter 本体に対する公開済み CVE/GHSA は確認できなかった**。これは「脆弱性がない」証明ではなく「見つからなかった」という事実記録。採用時に再確認すること。

## 3. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | 想定リスク |
|---|---|---|
| **grammar ファイル / 生成物** | エディタ等が `tree-sitter-loader` 経由で grammar を検索・ビルド・**動的ロード** (`libloading` 依存あり: crates/loader/Cargo.toml) | 改ざん grammar = ネイティブコード実行。**最重視のサプライチェーン面** |
| 巨大/深い入力テキスト | `ts_parser_parse` (parser.c) | 深いネスト・巨大トークン列でのメモリ/CPU 増大 (DoS 懸念。`MAX_*` 制約は探索の剪枝であり入力制限ではない) |
| 外部スキャナ (WASM) | `wasm_store.c` (2176行) がスキャナ用 WASM をロード・実行 | WASM サンドボックス境界の実装バグはコード実行に直結しうる |
| 編集列 (edit sequence) | tree_cursor edit → get_changed_ranges | 悪意ある edit 列での不変式違反 (クラッシュ懸念) |

## 4. ローカル静的検査 (事実・限界付き)

危険パターン grep (件数): `wasm_store.c`:19 / `query.c`:12 / `subtree.c`:9 / `alloc.c`:5 / tree.c, tree_cursor.c: 各2 / lexer.c, parser.c: 各1。
代表例 (subtree.c): `memcpy(self->long_data, data, length)` 等 — 呼び出し側での長さ検証なし。**件数の多さ≠脆弱性**。C 実装のため以下は要追跡 (未確認懸念):

| ID | 重大度 | 所見 | 根拠 |
|---|---|---|---|
| TS-01 | Medium | grammar の動的ロード (libloading) — 信頼できない grammar を読み込むとネイティブ実行 | crates/loader/Cargo.toml |
| TS-02 | Medium | wasm_store.c の外部スキャナ実行境界 | 規模・役割 |
| TS-03 | Low-Medium | 深いネスト/巨大入力での DoS 懸念 (上限ヒューリスティクスのみ) | parser.c 定数群 |
| TS-04 | Low | memcpy/alloc 集中箇所の棚卸し不足 (本調査は grep のみ) | 上記件数 |
| TS-05 | Info | 公式 grammar のライセンス混在 | wiki の parsers 一覧 |

## 5. 緩和案 (提案)

- TS-01: 信頼済み grammar のみ許可リスト運用、CI での grammar SHA ピン留め、サンドボックス内ロード。
- TS-02: 外部スキャナ使用を最小化。使用する grammar の pin + 解析隔離プロセス。
- TS-03: 入力長/ネスト深のアプリ側上限、タイムアウト、parse のサンドボックス化。
- TS-04: 採用時に ASan/UBSan ビルド + corpus ファジング (公式 corpus 流用) を検討。

## 6. 受け入れ条件の証拠

- [x] ライセンス検証: `LICENSE` 原本 (MIT)・unicode と wasm-stdlib の同梱 LICENSE を確認
- [x] 既知脆弱性調査: web 検索2回、該当アドバイザリ確認できず (事実として記録)
- [x] SAST 実施記録: grep ベース (件数・代表サイト記載)。clippy は Rust 側対象外のため未実施 (C コアが主対象のため)。semgrep 未インストールにつき代行
- [x] 脅威モデル: 上記表
- [x] 未確認懸念の分離: TS-04 等を「未確認懸念」として明記
