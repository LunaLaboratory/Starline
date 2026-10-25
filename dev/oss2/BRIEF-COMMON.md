# BRIEF-COMMON (projects/software/oss2 サブエージェント共通規則)

Supervisor: [akatsuki](v1) / 作業領域: `projects/software/oss2/` / 方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md`
対象カタログ: `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §2 (言語処理・コンパイラ)
ユーザー指示: 「解析、分析、リバースエンジニアリング、評価、クリーンルームリライト、セキュリティテストを全OSS分。全権委任。」

## 絶対規則 (違反は重大)

1. **git 操作禁止** (`clone` 以外)。commit/push/fetch/pull/branch/checkout/reset は禁止。clone は `--depth 1` のみ許可。
2. **書込は自分のタスクディレクトリ配下のみ** (`projects/software/oss2/tasks/<自分のTASK-ID>/`)。他タスク・他エージェントのファイルは絶対に触らない。
3. **clone 先は `agents/temp/oss2/clones/<oss名>/` のみ**。リポジトリ内の他場所 (projects/software/ 等) にクローンしない。
4. 破壊的操作禁止 (rm -rf / 大量削除 / 権限変更 / sudo / 実機NW操作)。
5. 秘密情報をファイル・ログ・出力に書かない。
6. 外部サービスへの攻計・負荷・スキャンは禁止。セキュリティテストは**ローカル解析と公開アドバイザリの調査**のみ。

## 環境 (Windows 11 + WSL Ubuntu-24.04)

- シェルは PowerShell (コンソール cp932)。**日本語の標準出力は化ける**。ファイル書込は write ツールまたは Python (`encoding="utf-8"` 明示) を使う。CLI 出力は ASCII 化して報告。
- `git clone` は stderr に進捗を出すため PowerShell が `NativeCommandError` を投げることがある。**例外は無視してよい**。成否は `git -C <clone先> rev-parse HEAD` で確認。
- Rust のビルド・テストは **WSL 内**で行う: `.\tools.cmd wsl -- "cargo test"` (ツールが日本語パスを変換する)。rustc 1.99.0 / cargo 1.99.0 / 空きメモリ約15GB。
- ディスク圧迫注意: 巨大リポジトリ (llvm-project 等) は sparse checkout を検討 (`git clone --depth 1 --filter=blob:none --sparse <url>` → `git sparse-checkout set <dirs>`)。clone 失敗時は GitHub の Web 参照 + 公開資料で代替可 (方法をレポートに明記)。

## ファセット (各OSSに3体を割り当て)

| ファセット | 称号 | 成果物 (タスクDIR配下) |
|---|---|---|
| R | 解析・RE・評価 | `ANALYSIS.md` |
| S | セキュリティ | `SECURITY.md` |
| W | クリーンルームリライト | `rewrite/` (コード+README+SPEC+tests) |

- R/S/W は**互いのファイルを読んでもよいが書いてはいけない**。自分の成果物ファイルのみ書く。
- クリーンルームリライト (W): 上流コードのコピー禁止。設計は公開仕様・公式ドキュメント・独立した観察から導出。作業記録 (何を参考にしたか) を `rewrite/DESIGN-NOTES.md` に残す。類似性の懸念があれば停止してレビュー要求。

## レポート形式 (全ファセット共通の冒頭)

```markdown
# <TASK-ID> <facet> <OSS名>
- 実施日: yyyy/mm/dd (utc+9)
- 対象: URL / commit SHA / バージョン
- 方法: 使用ツール・导入手順・実行コマンド
- 結果サマリ (3行以内)
- 事実 / 推測 / 提案 を明確に区別すること
```

## 受け入れ条件 (Supervisor が検査)

- R: モジュール構成・データフロー・主要アルゴリズム・公开API・評価軸別テーブル・採用分類 (§5.3: 採用/ラッパー/フォーク/クリーンルーム/独自)・Layer推奨・リスク・一次資料URLと確認日が揃っている。事実と推測が分離。
- S: ライセンス検証 (LICENSE原本・SPDX・サブコンポーネント)・既知CVE/アドバイザリ調査 (公式ソース)・SAST実施記録・unsafe/外部入力の脅威モデル・重大度付き所見・緩和案。未確認懸念を確定脆弱性としない。
- W: `rewrite/` に README (目的/使い方/制限)・LICENSE (独自実装の明記・上流参照の来歴)・SPEC.md・src・tests が揃う。テストが WSL で通る (通せない場合は理由と実行結果を明記)。上流コード非コピーの作業記録あり。
- 全: 自分のタスクDIR外への書込ゼロ、git 操作ゼロ、秘密情報ゼロ。

## 完了時

最終メッセージで (1) 書いたファイル一覧 (2) 3行サマリ (3) 受け入れ条件ごとの証拠 (4) 既知の問題・仮定 (5) 後続提案 を報告。ファイルへの上書きよりも最終メッセージの自己申告を过信しないこと — Supervisor が実ファイルを検証する。
