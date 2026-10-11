# 設計資料 (observation notes)

この実装は **クリーンルーム** である。上流 OSS のソースコードはコピーしていない。
以下は公開リポジトリの**観測結果**と、そこから導出した LunaLabs の設計判断。

## 観測元 (catalog §1 の解析)

| 対象 | 観測したこと | 出典 |
|---|---|---|
| Codex CLI (`codex-rs/linux-sandbox/src/bwrap.rs`, commit 806d973) | bubblewrap で「既定読み専益 + 書き込み allowlist + 読み専益サブパスの重ね合わせ」。glob は ripgrep で実パスに展開してから mask。full disk write + full network のときだけ素通し。保護対象・メタデータ mask・daemon socket mask・symlink 対策 | `agents/oss/reports/04`, `08` |
| OpenCode (`packages/core/src/permission.ts`, commit 055d95b) | action/resource の ruleset と effect。`missingAgentPermissions` は `deny */*` (既定全拒否)。merge/evaluate の分離 | `agents/oss/reports/01` |
| Goose (`crates/goose/src/permission/*`, commit 3bd8520) | permission を inspector / judge / store に分割。judge は LLM に「これは読み専用か」を判定させ、**失敗時は空配列 (= 承認必要側に倒す)** | `agents/oss/reports/05`, `08` |
| Cline (`sdk/packages/core/src/extensions/tools/command-guard.ts` 等, commit bf71bf7) | コマンド防御・サブプロセス隔離・プラグイン隔離・approval フロー | `agents/oss/reports/03` |
| Aider (`aider/repomap.py`, commit 5dc9490) | tree-sitter タグ → ランキング → トークン予算内のコード地図 | `agents/oss/reports/06` |

## LunaLabs の設計判断

1. **隔離は自前実装する**。観測した 6 件のうち、実行時隔離を実装していたのは
   Codex CLI だけだった (OpenCode の `packages/containers` は CI 用ビルドイメージ、
   OpenHands の backend-sandbox は origin 隔離の E2E、Goose は外部 MCP の導入手順書)。
2. **権限は二段構け**。第1段 = ruleset (既定 deny)、第2段 = LLM 審判 (失敗時は ask)。
3. **glob は展開してから mask**。bind mount は glob を扱えない。
4. **full write + full network のときだけ素通し**。それ以外は常に包む (fail-closed)。

## 移植時の注意

- 本番は Rust または C++ へ移植する (LunaLabs の技術スタック: 低レイヤー IO = C++/Rust)
- Python 版は**仕様の検証とテスト**を目的とした prototype
