# 06-aider

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: Aider — https://github.com/Aider-AI/aider
- 版・commit: `5dc9490` (shallow clone、最終 commit 日 **2026-05-22**)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析)

## 要約 (3行以内)

Git 連携を前提とした Python 製ターミナル型ペアプログラミングツール。
編集方式が **14 種類の coder クラス**として層化されており、repo map による
コンテキスト圧縮 (`repomap.py` 28KB) が中核技術。
**サンドボックス・権限層が一切存在しない** (パス・ファイル名で 0 件) という重大所見。
Apache-2.0、ただし**最終 commit が 2026-05-22 で約 4.5 か月停滞**。

## アーキテクチャ (層・モジュール・エントリポイント)

`aider/` (フラットな Python モジュール):

| モジュール | 規模 | 役割 |
|---|---|---|
| `commands.py` | 64KB | スラッシュコマンド群 |
| `models.py` | 47KB | モデル/プロバイダ一覧 |
| `main.py` | 45KB | エントリポイント |
| `io.py` | 44KB | 入出力 (確認プロンプト含む) |
| `args.py` | 31KB | CLI 引数 |
| `repomap.py` | 28KB | **repo map (コードベース索引)** |
| `repo.py` | 23KB | git 操作 |
| `gui.py` | 18KB | GUI |
| `watch.py`・`linter.py`・`run_cmd.py`・`diffs.py`・`sendchat.py` | 各 3〜11KB | 補助 |

`aider/coders/` に編集方式の実装:

- `editblock_coder.py` (search/replace ブロック)
- `editblock_fenced_coder.py` / `editblock_func_coder.py`
- `editor_editblock_coder.py` / `editor_diff_fenced_coder.py` / `editor_whole_coder.py`
- `udiff_coder.py` / `udiff_simple_coder.py` (unified diff 系)
- `patch_coder.py` (GNU patch)
- `wholefile_coder.py` / `wholefile_func_coder.py`
- `architect_coder.py` / `ask_coder.py` / `context_coder.py` / `help_coder.py` / `shell.py`

→ **「LLM にどう編集させるか」の戦略が 14 通り層化**されている点が最大の特徴。

## 制御フロー

`main.py` が組み立て、`io.py` がユーザーとの対話 (y/n 確認)、
選択された coder が編集指示を生成 → LLM 応答 → coder がファイルに適用 → `repo.py` が git commit。
`sendchat.py` が送信、`analytics.py` が利用統計。

## 拡張点 (プラグイン・ツール・MCP)

- スラッシュコマンド (`commands.py` 64KB) が主な拡張面
- `linter.py` (リンター連携)・`watch.py` (ファイル監視)・`voice.py`・`scrape.py` (Web 取得)
- **MCP の名を持つファイル/ディレクトリは検出されない** → MCP 非対応と推定
- プラグイン機構 (外部プラグインのロード) は名前からは確認できない

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

Python (+ `requirements/`、`.pre-commit-config.yaml`、`flake8`)。
`models.py` が多数のプロバイダを列挙 (OpenAI/Anthropic/各ゲートウェイ)。
**未検証**: 必要キー・課金。`benchmark/` と `scripts/` (23) あり。

## サンドボックス・権限・ログ・キャンセル

- **sandbox / permission / approval / policy / container に一致するファイルが 0 件**
  (名前ベース全探索、`aider/`・`scripts/` 対象)
- `run_cmd.py` (4.3KB) と `coders/shell.py` → **シェルコマンドを直接実行する**
- 保護手段はユーザー側の注意 (`.gitignore` への追加で `/add` を防ぐ等) と
  `io.py` の y/n 確認に依存すると推定
- ログ: `analytics.py` (利用統計、オプトアウト方式と推定)・`dump.py`
- キャンセルの専門的な仕組みは名前からは検出されない

## ライセンス (種別・表示義務・サブコンポーネントの注意)

Apache License 2.0 (README のバッジ)。派生物可。変更の明示が必要。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- **最終 commit 日 2026-05-22** → clone 時点 (2026-10-10) から **約 4.5 か月更新なし**
- `.github/` は存在、CI ワークフローの有無は未確認 (shallow clone)
- これは 6 候補中で最も保守が弱いシグナル

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- 権限層が存在しない = **任意コマンド実行のリスクを利用者の管理に委ねる設計**
- `run_cmd.py` と `coders/shell.py` がコマンド実行の入口
- `analytics.py` が統計送信する可能性 (内容は未確認)
- SECURITY.md はトップレベルに見当たらない (未確認)
- **既知 CVE/advisory の確認は未実施**
- 攻撃面: Python プロセス単体。依存は Python エコシステム

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | CLI 前提で可能と推定 | main.py |
| コンテナ・サンドボックス隔離 | **なし** (自分の実行環境を直接触る) | 0 件該当 |
| ログ | analytics 程度 | analytics.py |
| キャンセル | 未確認 | — |
| モデル選択 | models.py 47KB (プロバイダ網羅) | models.py |
| GitHub 連携 | git commit/PR 周りが主機能 | repo.py |
| 利用料金 | OSS 無料。プロバイダ料金別 | LICENSE |
| 権限制御 | **皆無** (y/n 確認のみ) | — |

## リスクと前提

- **LunaLabs の「作業エージェントを安全に並列稼働」要件と最も相性が悪い**
  (隔離も権限層もない)
- 保守停滞 (4.5 か月) はサプライチェーンリスク
- ただし repo map と 14 種類の編集戦略は**技術的学習価値が高い**

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**エージェント本体としては不採用**。隔離と権限がなく保守も停滞しているため、
LunaLabs の作業エージェント層にはならない。
一方で `repomap.py` (コードベース索引) と `coders/` の編集戦略 (editblock/udiff/patch/wholefile) は
**Lang や Bang! のための優れた設計資料**なので、**仕様を抽出して独自実装 (クリーンルーム) する**
ことを推奨する。これは OSS の参考資料の再利用であって、コードの流用ではない。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\aider` (commit 5dc9490)
- `README.md`, `LICENSE`, `aider/`, `aider/coders/`, `scripts/`
- `aider/repomap.py`, `aider/coders/editblock_coder.py`,
  `aider/coders/udiff_coder.py`, `aider/models.py`, `aider/repo.py`

## 確信度 (high/medium/low) と未検証事項

- high: Python フラット構成・coders の多さ・repomap の存在・Apache-2.0・停滞・権限層の欠如
- low: ヘッドレス運用・ログ・キャンセル・GitHub 連携の深さ・課金
- 未検証: 依存の重大度、既知 CVE、ビルド・実行、MCP 非対応の確定

## 次アクション

1. `repomap.py` を精読し、**コンテキスト圧縮のアルゴリズムを仕様化**する (最優先)
2. editblock / udiff / patch の 3 方式を比較し、**Lang の編集戦略にどれを採るか決める**
3. `models.py` のプロバイダ抽象を Bang!/Lang のモデル層と比較する
4. 権限層が欠けていることを**比較試験のセキュリティ軸**として他 5 件と対照する
