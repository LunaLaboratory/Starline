# 07-independent-review

- 対象: `agents/oss/reports/01`〜`06` + `agents/oss/OSS-REGISTER.md` (参照)
- 確認日: 2026/10/11
- 実行者: [kagami](v1) (独立レビュー担当 / Supervisor [tsukikage](v1) とは別視点)
- レビュー基準: 親方針 §7「OSS 調査」追加条件 (一次資料照合・事実と推測の区別・
  欠落評価軸・採否の妥当性・リスクの見落とし) および
  `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §1 の選び方
  (ヘッドレス実行 / コンテナ・サンドボックス / ログ / キャンセル / モデル選択 /
  GitHub連携 / 利用料金 / 権限制御)

## 検証方法

- clone 済みの一次資料 (`C:\Users\neko-\AppData\Local\Temp\opencode\{opencode,openhands,
  cline,codex,goose,aider}`) の **作業ツリー**を読んだ。git は読み取りのみ
  (`git log -1`, `git remote`)。
- commit ハッシュ・日付・ライセンスは `git log -1` と `LICENSE*` / `NOTICE` の実読で確認。
- ディレクトリ構成・ファイル数・KB は再カウントして照合。
- ログ / キャンセル / GitHub 連携 / サンドボックスの有無は **ファイル名ベースの再検索**
  (`cancel|interrupt|abort`、`log|logging|trace|audit|rollout`、`github|pull.?request`、
  `bwrap|bubblewrap|landlock|seccomp|seatbelt|sandbox`) で独自に実施。
- 本レビューはサブエージェントとして動作。**git 書き込み・他ファイル書込は未実施**
  (後述の「委譲事項」参照)。

### 検証済みで正確だった項目 (否定的指摘だけでなく記録として残す)

| 項目 | 結果 |
|---|---|
| 6 件の commit ハッシュ短縮形 | 全て一致 (`055d95b` `e0a26af` `bf71bf7` `806d973` `3bd8520` `5dc9490`) |
| 6 件の最終 commit 日 | 全て一致 (aider のみ 2026-05-22) |
| opencode ライセンス | MIT / "Copyright (c) 2025 opencode" (1086B) |
| openhands ライセンス | MIT / "Copyright (c) 2025 OpenHands contributors" |
| cline ライセンス | Apache-2.0 (11344B) / NOTICE ファイルは存在しない |
| codex ライセンス | Apache-2.0 + NOTICE 同梱 (Ratatui MIT の帰属明記) |
| goose ライセンス | Apache-2.0 (11542B) / NOTICE ファイルは存在しない |
| aider ライセンス | Apache-2.0 — ただしファイル名は `LICENSE.txt` |
| opencode 総ファイル数 | 6,630 / .ts 2,738 (レポート記載と完全一致) |
| cline 総ファイル数 | 4,207 / .ts 2,509 (レポート記載と完全一致) |
| codex .rs ファイル数 | 5,232 (レポート記載と完全一致) |
| goose crate 数 | 15 (レポート記載と一致) |
| goose AAIF 移行 | **正しい**。README「part of the Agentic AI Foundation (AAIF) at the Linux Foundation」/ `SECURITY.md`「AAIF (Agentic AI Foundation)」/ `Cargo.toml` authors = `AAIF <ai-oss-tools@block.xyz>` / LF health-score バッジ |
| aider 権限層の欠如 | ツリー全体で `sandbox|permission|approval|policy|container|isolat|acl|guard` 一致 **0 件** (レポートの主結論は正しい) |
| aider 保守停滞 | 2026-05-22 → 2026-10-10 で 141 日 (約 4.6 か月)。「約 4.5 か月」は妥当 |

---

## 総合判定

| レポート | 判定 | 要点 |
|---|---|---|
| 01-opencode | **修正必要** | `packages/containers` を「実行隔離手段」と読んだのは一次資料の誤り (high)。GitHub 連携を「未確認」としたが実装は明示 (medium) |
| 02-openhands | **修正必要** | backend サンドボックスの根的証拠 `app-backend-sandbox.spec.ts` は **iframe/origin 隔離の E2E** でありエージェント実行隔離の証拠ではない (high)。repo 内に feature-map F01–F27 が存在し未参照 (medium) |
| 03-cline | **修正必要** | 「ログ・キャンセルは名前から検出されない」は **誤り** (logging 4 ファイル・cancelTask 等が存在) (high)。文字化け 5 箇所 (low) |
| 04-codex-cli | **修正必要** | キャンセルは第一級実装なのに「未確認」 (high)。モデル選択を「OpenAI 系が前提」と断定したが `ollama`/`lmstudio`/`model-provider` が存在 (medium)。`third_party/voice` の **LGPL-2.1** を見落とし (high) |
| 05-goose | **修正必要** | 隔離の根的証拠 `container-use-mcp.md` は**外部 MCP の導入手順書**であり隔離実装ではない (high)。register の URL が `aaif-goose/goose` へ移行済み (medium) |
| 06-aider | **修正必要** (軽微) | 主結論 (権限層 0 件・停滞) は正しいが、探索範囲外の `docker/Dockerfile` と 11 個の CI workflow の存在を見落とし (medium) |
| OSS-REGISTER.md | **修正必要** | 結論 6「ログとキャンセルの専門モジュールが名前から確認できない」は 6 件中 4 件で誤り (high)。Goose URL が旧ガバナンス (medium) |

**全体所見**: 6 レポートは「ディレクトリ構成・ライセンス・権限/隔離モジュールの**存在**」に関しては
高い精度で一致しており、commit・日付・ファイル総数・crate 数は実測と合致した。しかし
**「存在しない / 未確認」と書かれた項目の再検証で、過半数が実際には確認できた**。
つまり本 Wave 1 の誤りは「盛った」側ではなく**「見落とした」側**に偏っており、
LunaLabs が比較試験の必須評価軸にすると決めた「ログ」「キャンセル」で
**事実と逆の結論を register に刻んだ**点が最も重大。

---

## 指摘事項

### R1 [high] `packages/containers` は CI コンテナでありランタイムの隔離手段ではない
- 該当: `01-opencode-analysis.md`
- 引用: 「サンドボックス: `packages/containers` (コンテナ実行) が唯一の隔離手段と推定」
- 一次資料: `packages/containers/README.md` に "Prebuilt images intended to speed up
  GitHub Actions jobs by baking in large, slow-to-install dependencies. These are designed
  for Linux jobs that can use `job.container` in workflows." と明記。中身は
  `base/bun-node/rust/tauri-linux/publish` の Dockerfile 5 枚 + `script/build.ts` のみ
  (全 8 ファイル)。
- 正しい記述: `packages/containers` は **CI 用ビルドイメージの定義群**であり、
  opencode エージェントの実行時サンドボックスではない。ランタイム隔離の手段は
  別に設計する必要がある (OS レベルは `landlock/seccomp/bubblewrap` の名が
  ツリー全体で 0 件だったので、**存在しない**という点は結論として維持してよい)。
- 影響: 02 側も同種の読み間違いを犯しており (後述 R2)、「サンドボックスを持つ」という
  register の根拠全体が脆弱。

### R2 [high] OpenHands の backend サンドボックスは E2E で検証されていない
- 該当: `02-openhands-analysis.md`
- 引用: 「`tests/e2e/canvas-extensions/app-backend-sandbox.spec.ts` → **canvas extensions**
  という拡張機構と、その backend サンドボックスが E2E で検証されている」
- 一次資料: 当該 spec の実体は **HTTP オリジン/iframe 属性の検証**。
  `frame.sandbox.add("allow-forms", ...)` で生成した iframe が
  fetch / WebSocket / Worker を実行した際の `Origin`・`Cookie` ヘッダの値を記録し、
  「認証済みブラウザ API へのアクセスで origin が保持されること」を確認するテスト。
  実行隔離 (プロセス/コンテナ/OS) とは無関係。
- 正しい記述: canvas extensions の app backend は **ブラウザオリジン境界**として
  検証されている。エージェント実行そのものの隔離手段は cloud sandbox
  (`use-cloud-sandbox.ts`, `sandbox-service.api.ts`) および docker/helm 配布物であり、
  その実強度は未検証。
- 影響: register 結論 1「目的が最も近いのは OpenHands」の技術的根拠が
  E2E の読み間違いに依っていた。結論自体は覆らないが、**「隔離が重厚」という
  述べ方は削除すべき**。

### R3 [high] 「ログ・キャンセルの専門モジュールが名前から確認できない」は 6 件中 4 件で誤り
- 該当: `OSS-REGISTER.md` 結論 6、および 01〜05 の該当節
- 引用: register「**6 件共通の弱点**: 「ログ」と「キャンセル」の専門モジュールが
  名前から確認できない」
- 一次資料 (名前ベース再検索の結果):
  - Cline: `apps/vscode/src/core/controller/task/cancelTask.ts` (ほか
    `cancelQueuedPrompt.ts` / `cancelBackgroundCommand.ts` / `taskcancel` hook) が存在。
    ログは `apps/cli/src/logging/{adapter,errors,log-path,process}.ts`、
    `sdk/packages/shared/src/logging/logger.ts`、`hub-event-log.ts`、
    `grpc-recorder/log-file-handler.ts` が存在。
  - Codex CLI: キャンセル/割込は `core/src/agent/control/interrupt.rs`、
    `core/src/context/turn_aborted.rs`、`session/extension_interruption.rs`、
    `hooks/src/events/interrupt.rs`、`tests/suite/abort_lifecycle.rs`、
    `dynamic_tool_cancellation.rs`、`turn_interrupt.rs` (protocol schema) が存在。
    ログは `rollout` crate (`recorder.rs` / `metadata.rs` / `reverse_jsonl_scanner.rs`) と
    `otel` crate が存在。
  - Goose: ログは `crates/goose-cli/src/logging.rs`・
    `crates/goose-provider-types/src/request_log.rs`・
    `documentation/docs/guides/logs.md` が存在。テレメトリは
    `crates/goose/src/agents/gen_ai_telemetry.rs`。
    キャンセルも `agents/state_machine/tests/cancellation.rs` と
    `goose-agent/tests/cancellation.rs` に明示的なテストを持つ。
  - OpenHands: ログは `src/services/telemetry.ts`・`telemetry-context.ts`・
    `src/hooks/use-telemetry*.ts` (PostHog 系) と `scripts/logger.mjs` が存在。
    キャンセル名のファイルは 0 件 (ここだけは report の記載通り)。
- 正しい記述: 6 件中 **Cline / Codex CLI / Goose / OpenHands には名前から確認できる
  ログモジュールが存在**。キャンセルは Cline・Codex CLI・Goose にあり、
  OpenCode と OpenHands と Aider には名前上確認できない。
  共通の弱点として残るのは **Aider のみ**。
- 影響: catalog の選び方で「ログ」「キャンセル」を比較試験の必須軸にすると決めた
  にもかかわらず、その前提事実が 6 件中 4 件で間違っていた。比較試験の必須評価軸と
  いう指示自体は維持してよいが、**候補の枠組み (誰が何を持つか) を作り直す必要がある**。

### R4 [high] Codex CLI のモデル選択は OpenAI 系が前提ではない
- 該当: `04-codex-cli-analysis.md`
- 引用: 「モデル選択 | login/auth + backend-client (OpenAI 系が前提)」
  / 「OpenAI の ChatGPT/backend 連携 (`chatgpt`・`backend-client`・`aws-auth`) が前提」
- 一次資料: `codex-rs/ollama/` (client.rs, pull.rs, parser.rs, line_buffer.rs)、
  `codex-rs/lmstudio/`、`codex-rs/model-provider/`, `model-provider-info/`,
  `models-manager/`、`config/src/model_provider_requirements.rs`
  (`LEGACY_OLLAMA_CHAT_PROVIDER_ID`) が存在。
- 正しい記述: Codex CLI は **マルチプロバイダ実装**であり、既定は ChatGPT/AWS 系だが
  Ollama・LM Studio 等のローカル/代替プロバイダにも `model-provider` 抽象経由で対応する。
  「OpenAI 系が前提」は誤り。
- 影響: register 結論 2「隔離と権限が最も重厚なのは Codex CLI」自体は
  一次資料で支持される (bwrap.rs 122.6KB・permissions.rs 180.5KB・
  approvals.rs 175.8KB・guardian 系はさらに膨大)。ただし
  「OpenAI 前提」という前提で外部依存リスクを議論していたため、
  **ローカル完結の選択肢が実はある**という点が欠けている。

### R5 [high] Codex CLI の `third_party/voice` に LGPL-2.1 コンポーネントが同梱されている
- 該当: `04-codex-cli-analysis.md` (ライセンス節)
- 引用: 「Apache License 2.0 + `NOTICE` 同梱 (Apache の帰属要件を満たす構成)」
- 一次資料: `third_party/voice/licenses/LGPL-2.1.txt` が存在し、
  `third_party/voice/NOTICE.md` に "LGPL-2.1.txt for GStreamer and GLib" と明記。
  ほかに libffi・Opus・PCRE2・zlib のライセンス文も同梱。
  さらに `third_party/` 配下に v8・powershell・wine・wezterm が存在する。
- 正しい記述: Codex CLI を fork / 再配布する場合、`third_party/voice` の
  LGPL-2.1 コンポーネント (GStreamer / GLib) の配布条件が別途必要。
  ルート NOTICE には Ratatui (MIT) の帰属のみが記載されており、
  **LGPL 部分はルート NOTICE に載っていない**。
- 影響: Apache-2.0 と一口で扱える対象ではない。比較試験で fork 案を出すなら
  この時点で潰しておく必要がある。

### R6 [medium] ファイル数カウント基準の未記載、および crate 数の誤り
- 該当: 01〜05 のアーキテクチャ表、および 04 の要約
- 具体例:
  - cline: レポートは「session 17」「auth 17」「tools 19」「mcp 21」だが、
    非再帰 (直下のファイルのみ) で 17/17/19/21 と一致する。一方で再帰カウントでは
    session 44・auth 19・tools 58・mcp 26。「どちらの基準か」が書かれていないため
    読者が再現できない。
  - codex: 同様に `app-server/src` 87 は非再帰、再帰なら 164。
    `external-agent-migration` は非再帰 2 / 再帰 66。
  - cline `connectors` はレポート 23、実測は非再帰 23・再帰 42。
  - opencode `core/src/tool` はレポート 19、実測 20。`opencode/src/tool` は 25、
    実測非再帰 40・再帰 43。
- 正しい記述: 「非再帰 (直下 .ts のみ)」等と基準を明記するか、一律再帰に揃える。
- 影響: カウント基準が不明なため再現不能。加えて 04 の「Rust 118 クレート」は
  `codex-rs/` 直下 119 ディレクトリのうち Cargo.toml を持つ 111 が実数
  (残り 8 は `.cargo/.config/docs/ext/memories/scripts/utils/vendor`)。
  「119 - 8 = 111」で計算できるので、計算過程も明記すべき。

### R7 [medium] OpenCode の GitHub 連携は実装されているのに「未確認」
- 該当: `01-opencode-analysis.md`
- 引用: 「GitHub 連携 | 未確認 (repo 操作エージェントとしての位置づけ) | README」
- 一次資料: `packages/opencode/src/cli/cmd/github.ts` / `github.handler.ts` /
  `github.shared.ts`、`test/cli/github-action.test.ts` / `github-remote.test.ts`、
  `packages/function/src/github.ts`、`packages/console/app/src/lib/github.ts`、
  `packages/llm/src/providers/github-copilot.ts`、
  `packages/core/src/plugin/provider/github-copilot.ts` が存在。
  `.opencode/tool/` 配下にも `github-pr-search.ts`・`github-triage.ts` がある。
- 正しい記述: CLI に `github` サブコマンドと handler が存在し、テスト (action / remote) も
  ある。連携の深さ (PR 作成・レビュー・issue) は未精読だが「未確認」は誤り。

### R8 [medium] OpenCode の `packages/` 一覧が 32 パッケージ中 14 を欠いている
- 該当: `01-opencode-analysis.md`
- 引用: 「`packages/` 配下に 31 パッケージ」
- 一次資料: 実数は **32**。記載漏れは `cli`, `client`, `docs`, `effect-drizzle-sqlite`,
  `effect-sqlite-node`, `enterprise`, `schema`, `sdk`, `sdk-next`, `session-ui`,
  `slack`, `stats`, `storybook`, `ui` の 14 件。
- 影響: `stats` パッケージの欠落は後述 R11 (テレメトリ) の見落としに直結。
  `enterprise` は権限・課金の文脈で重要。

### R9 [medium] OpenCode のドキュメント言語数が実測と合わない
- 該当: `01-opencode-analysis.md`
- 引用: 「日本語を含む 20 言語ドキュメント」「i18n ドキュメント (20 言語)」
- 一次資料: `packages/web/src/content/docs/` 配下のロケールは
  ar, bs, da, de, es, fr, it, ja, ko, nb, pl, pt-br, ru, th, tr, zh-cn, zh-tw の
  **17** (ルート README の翻訳は `README.*.md` が 22 本で別の体系)。
- 正しい記述: docs ロケール 17 言語 / README 翻訳 22 言語 (いずれも 2026-10-09 時点)。

### R10 [medium] OpenHands のバージョンが未記載
- 該当: `02-openhands-analysis.md`
- 一次資料: `.release-please-manifest.json` = `{".": "1.26.0"}`、
  `release-please-config.json` 存在。`docs/` と `specs/` に仕様が豊富にある一方、
  レポートは「版・commit: e0a26af」のみでバージョンに触れていない。
- 正しい記述: release-please で管理されたリリース版 **1.26.0**。
  register の「版」欄も空欄なので、正式なセマンティック版を記録すべき。

### R11 [medium] 全 6 レポートで外部送信テレメトリの有無が評価軸にない
- 該当: 01〜06 共通 (catalog の 8 軸に含まれないため当然だが、LunaLabs の
  秘密情報禁止ポリシーと衝突しうる)
- 一次資料:
  - opencode: `packages/stats/`、`.github/workflows/stats.yml`、
    `notify-discord.yml`
  - openhands: `posthog-js` 依存、`src/services/telemetry.ts`、
    `analytics/telemetry-consent-banner.tsx`、`use-sync-telemetry-consent.ts`
    (同意の仕組みはある)、`scripts/logger.mjs`
  - cline: `apps/cli/src/utils/telemetry.activation-gate.ts` 等
  - codex: `codex-rs/analytics/src/guardian_v2.rs` (guardian 系の分析)、
    `codex-rs/feedback/`
  - goose: `gen_ai_telemetry.rs`、`acp/permissionRequests.test.ts`
  - aider: `analytics.py` (PostHog、`PERCENT = 10` でサンプリング)
- 追加評価: 比較試験で「既定で何が外部に送られるか」「オプトアウト方法」を
  確認する軸を明示的に設けること。AGENTS.md の秘密情報禁止ルールと直結する。

### R12 [low] 一貫性のない citations (パスが実在しない)
- 02: `src/components/features/conversation-tabs/tab-container.tsx` は存在しない
  (実在は `src/components/features/conversation/conversation-tabs/`)。
  ただし `conversation-tabs/conversation-tab-content/` 配下には実ファイルがあるため
  ディレクトリ名の類似で誤記した可能性が高い。
- 05: `crates/goose/src/permission/tests/permission_persistence.rs` は存在しない
  (実在は `crates/goose/tests/permission_persistence.rs`)。
- 04: `sandboxing/tests/seatbelt_tests.rs` 等と読める表記になっているが、
  実在は `sandboxing/src/seatbelt_tests.rs` と `src/policy_transforms_tests.rs`
  (`sandboxing/tests/` というディレクトリ自体が存在しない)。
- 03: `apps/cli/src/utils/approval.ts` は実在 (4.8KB) するので問題なし。
  `safe-command-no-permission.json` 29.1KB も実在。

### R13 [low] cline (03) の中国語系の文字化け
- 該当: `03-cline-analysis.md` L13「SDK 層に桑として」、L67「ログ・キャンセルの专业モジュール」、
  L90「pro𢳀虞」、L78「と多系统」
- 正しい記述: それぞれ「核として」「専門」「プロトコル」「多系統」。
  AGENTS.md の「commit前に対象ファイルを文字化け検査」に抵触するため、
  commit 前に修正が必要 (私は書込禁止のため指摘のみ)。

### R14 [low] 数値の軽微な不一致 (結論に影響しない)
- 02: `package-lock.json` を 794KB と記載、実測 775.6KB。
- 01: `package.json` 6.2KB → 実測 6.1KB。`core/src/permission.ts` 12KB → 11.8KB。
  `footer.permission.tsx` 14.8KB → 14.5KB。
- 05: `Cargo.lock` 376KB → 実測 367.4KB。`config/permission.rs` 22.7KB → 22.2KB。
  `ops_tool_approval.rs` 10KB → 10.2KB (概ね一致)。
- 04: `network_approval.rs` を table では 49KB、本文では 147KB と二重に記載し
  実測 48KB。`approvals.rs` 180KB → 175.8KB、`approval_overlay.rs` 99KB → 96.6KB、
  `bwrap.rs` 125KB → 122.6KB。いずれも丸め誤差の範囲だが 147KB は明らかな誤り。

### R15 [high] Goose の「隔離」は goose 自身の実装ではなく外部 MCP の導入手順書
- 該当: `05-goose-analysis.md`
- 引用: 「隔離: `documentation/docs/mcp/container-use-mcp.md` →
  **コンテナ利用の MCP** として隔離を扱う」
- 一次資料: 当該ファイルの内容は "This tutorial covers how to add the
  Container Use MCP Server as a goose extension enabling goose to work in an
  isolated environment" であり、`container-use.com` (外部プロダクト) を
  goose extension として登録する手順。goose 自身にコンテナ実行・OS サンドボックスの
  実装はなく、`crates/goose/src/security/` もペイロード検査系
  (`security_inspector.rs` / `egress_inspector.rs` / `scanner.rs` /
  `classification_client.rs` / `adversary_inspector.rs`) でありプロセス隔離ではない。
- 正しい記述: goose の隔離手段は **外部 MCP (container-use) の利用を推奨する
  ドキュメント運用**であり、goose 単体の隔離機能ではない。隔離が必要なら
  利用者側 (LunaLabs) が別途用意する必要がある。
- 影響: register が Goose を「権限層設計の参照」と位置づけたのは正しいが、
  「隔離」について Goose を候補に挙げる根拠は存在しない。
  Codex CLI の 3 OS ネイティブ実装 (bwrap 122.6KB / seatbelt / windows-sandbox)
  が唯一の実装保有者であり、**register の相対評価は維持してよい**。

### R16 [medium] Goose の正規 URL が `aaif-goose/goose` に移行済み
- 該当: `OSS-REGISTER.md` §1 および `05-goose-analysis.md`
- 一次資料: ルート `README.md` の CI バッジ・リンク、`CONTRIBUTING.md`、
  `GOVERNANCE.md`、`SECURITY.md`、`BUILDING_DOCKER.md`、`BUILDING_LINUX.md`、
  `.github/pull_request_template.md`、`buzz/README.md`、
  `crates/*/CHANGELOG.md`、`Cargo.toml` (authors = AAIF) が
  すべて `github.com/aaif-goose/goose` を指す。
  clone の `git remote -v` は旧来どおり `block/goose` (フォーク元の URL が残る)。
- 正しい記述: 正規リポジトリは `https://github.com/aaif-goose/goose`。
  register の「URL」欄を更新し、注記に「旧 `block/goose` から AAIF 移行」を残す。
- 影響: 上流追従方針を決める前に URL を修正しないと、フォーク設定が旧 URL を向く。

### R17 [medium] Aider の CI workflow は存在する
- 該当: `06-aider-analysis.md`
- 引用: 「`.github/` は存在、CI ワークフローの有無は未確認 (shallow clone)」
- 一次資料: `.github/workflows/` に 11 ファイル。
  `ubuntu-tests.yml`, `windows-tests.yml`, `pre-commit.yml`, `release.yml`,
  `docker-release.yml`, `docker-build-test.yml`, `pages.yml`, `issues.yml`,
  `check_pypi_version.yml`, `windows_check_pypi_version.yml`。
- 正しい記述: CI は ubuntu / windows のテスト、pre-commit、PyPI バージョンチェック、
  docker リリースまで整備されている。shallow clone でも workflow ファイルは取得できる。
- 影響: 停滞の根拠を「commit が 141 日ない」ことだけに限定できるので、
  むしろ「CI は生きているが開発が止まっている」という正確な描写になる。

---

## 事実と推測の区別 (推測が事実として書かれている箇所)

| 該当 | 引用 | 判定 |
|---|---|---|
| 01 | 「`anomalyco/opencode` は本家 `sst/opencode` 系譜の fork と推定されるが、関係性は未確認」 | **適切**。未確認と明記されている。一次資料では `git remote -v` = `anomalyco/opencode` のみ |
| 01 | 「`packages/containers` (コンテナ実行) が唯一の隔離手段と**推定**」 | 推定とは書かれているが推定の根拠が README を読めば覆る。**実質的な誤り** (R1) |
| 01 | 「サンドボックス: ... OS レベルサンドボックスの専門モジュールは名前からは検出されない」 | **正**。`bwrap|landlock|seccomp|seatbelt` でツリー全体 0 件 |
| 02 | 「ソースは `src/` 直下 (packages/apps ではない)」 | **正**。`packages/`・`apps/` は存在しない |
| 02 | 「旧来の Python エージェントから TypeScript モノレポ "Agent Canvas" へ移行した」 | 構成事実として正 (残存 `.py` は `.github/scripts` と mock サーバのみ 10 ファイル)。ただし「旧 Python 実装の資料が多数流通している」は**推測**で一次資料では検証不能 |
| 02 | 「その backend サンドボックスが E2E で検証されている」 | **誤** (R2) |
| 02 | 「Python → TypeScript の大移行**直後**」 | 推測。release-please 1.26.0・21 workflow・`stryker.config.mjs` が整備されており「直後」と呼べるかは判断不能 |
| 02 | 「remote/cloud backend を使う場合、LunaLabs の「1台に見せる」要件と衝突しうる」 | 妥当な推測だが、`cloud-organization-boundary.tsx`・`device-flow-auth.tsx`・`shared-conversation` の実在は確認できる (未評価) |
| 03 | 「SDK 層に桑(核)として実装されている」 | `sdk/packages/core/src/` 配下に実在するため**正** (文字化けのみ) |
| 03 | 「ログ・キャンセルの专业(専門)モジュールは名前からは検出されない」 | **誤** (R3) |
| 03 | 「SDK の桑(核) と IDE 依存が強く、headless 用途には過剰な可能性」 | 推測として妥当。ただし `apps/cli` に `runtime/`・`acp/`・`connectors/` が存在し headless 経路は実在するため評価が偏っている |
| 04 | 「OpenAI の ChatGPT/backend 連携が前提」 | **誤** (R4) |
| 04 | 「guardian (監督) の役割を確認する」／「guardian 系だけで 300KB 超」 | 300KB 超は正しいが、`guardian_v2.rs` 119.5KB を筆端に **30 ファイル以上・複数クレート** (analytics, config, core, protocol, prompts, state, tui, ext/guardian-v2, feedback, history, otel) にまたがる。**過小評価**:
  LunaLabs の Supervisor 概念の参照として 04 の「次アクション 3」はむしろ最優先に値する |
| 04 | 「Rust 118 クレート」 | `codex-rs/` 直下のディレクトリは 119、うち Cargo.toml を持つのは **111**。残り 8 は `.cargo/.config/docs/ext/memories/scripts/utils/vendor`。「118」は誤り |
| 05 | 「Apache-2.0 ... `deny.toml` で依存ライセンスを機械管理」 | **正** (`deny.toml` 実在、CI に `cargo-deny.yml`) |
| 05 | 「OS ネイティブ隔離 (bwrap/seccomp) の専門クレートは名前からは検出されない」 | **正** (0 件) |
| 05 | 「隔離: `container-use-mcp.md` → コンテナ利用の MCP として隔離を扱う」 | **誤**。当該 md は「Container Use MCP Server を goose extension として追加する」チュートリアルであり、goose 自身の隔離実装ではない (R15 参照) |
| 05 | 「AAIF (Linux Foundation) への移行は利害構造の変化を意味し、追従先の注視が必要」 | **正**かつ重要。ただし register の URL が未更新 (R16) |
| 06 | 「サンドボックス・権限層が一切存在しない (パス・ファイル名で 0 件)」 | **正** (ツリー全体再検索で 0 件を確認) |
| 06 | 「CI ワークフローの有無は未確認 (shallow clone)」 | shallow clone でも `.github/workflows` は取得できる。**誤** (R17) |
| 06 | 「保護手段はユーザー側の注意と `io.py` の y/n 確認に依存すると推定」 | 妥当な推定。`args.py` に拒否系フラグがある可能性は未精読 |

---

## 一次資料で確認できなかった項目 (正当な未検証)

以下は clone 済みツリーと読み取り git の範囲では原理的に確認できず、
レポートが「未検証」としていた点は**正当**。

1. 既知 CVE / advisory の有無 (6 件すべて)。静的解析の範囲外。
2. 依存の重大度監査 (npm audit / cargo audit の実行結果)。codex・goose は
   CI に `cargo-deny.yml` があるので**設定の存在**は確認できるが、実行結果は未取得。
3. ビルド・実行の成否 (6 件すべて)。本レビューでも未実施。
4. 権限の**既定値**・実際の判定強度 (コード未精読)。ファイル存在の確認のみ。
5. 実際のサンドボックス強度 (bwrap の seccomp プロファイル、seatbelt ポリシー内容など)。
6. OpenCode と `sst/opencode` の系譜関係 (git remote は `anomalyco/opencode` のみ)。
7. Aider の MCP 非対応の確定 (名前ベース 0 件は確認済み、仕様書レベルでは未確認)。
8. cline の VS Code 版 (`apps/vscode`) と CLI 版の差異。
9. 各 OSS の contributor 数・issue 対応時間 (shallow clone のため計測不可)。
10. 課金体系 (プロバイダ料金・クラウド backend の従量課金)。
11. OpenHands の `specs/`・`docs/` 配下の仕様内容 (F01–F27 の feature-map が
    `.agents/skills/verify-openhands/references/feature-map/` に **同梱されている**ことに
    気づけば、モデル選択・GitHub 連携・権限の多くは確認できた。
    これは「未確認」ではなく**見落とし**)。

---

## 追加すべき評価

### A. 比較試験 (catalog の勧めどおり 2〜3 件) の設計見直し

register の「推奨: OpenHands + Codex CLI + OpenCode」は、
R1/R2/R3/R4 を踏まえると**根拠の一部が崩れている**。結論 (据え置き) は維持できるが、
同一タスク比較試験の前に以下を確定させること。

1. **ログとキャンセルは「候補から選ぶ軸」ではなく「候補の能力差」**。
   実測: Cline・Codex CLI・Goose は名前レベルでログとキャンセルを保有。
   OpenCode はキャンセルが名前上ない (ただし `session/queue`・`runtime.queue.ts` 等に
   中断相当の仕組みが潜在する可能性は未精読)。
   OpenHands はキャンセル名が 0 件。
2. **モデル選択**: Codex CLI は `model-provider` 抽象でローカル/代替プロバイダにも
   対応でき、OpenHands は ACP 互換エージェント (OpenCode・Claude Code・Codex・
   Gemini CLI・Pi) を切り替える構造。OpenCode は `packages/llm` + models スナップショット。
   この 3 件は**いずれもモデル選択で互角**であり、比較での差別化にならない。
   差別化するなら「Supervisor が 10〜30 体をどう束ねるか」に軸を移すべき。
3. **Codex CLI の guardian を Supervisor 概念の参照として格上げ**。
   現状の register は guardian を「概念あり」と軽く扱っているが、
   実装は 30 ファイル超・複数クレート (analytics/config/core/protocol/prompts/state/tui/
   ext/guardian-v2/feedback/history/otel) に及び、LunaLabs の
   「Supervisor が作業エージェントを監督する」設計に最も近い。04 の次アクション 3 を
   最優先に繰り上げる。
4. **Goose の MCP 依存の隔離実体を確認する**。`container-use-mcp.md` は導入手順書なので、
   goose 自身の隔離は `documentation/docs/guides/managing-tools/tool-permissions.md` と
   `goose-permissions.md` の permission 層 (inspector/judge/store) が実体。
   権限設計の参照としては register の記載で正しい。

### B. ライセンス・配布条件の追跡

1. **Codex CLI は fork / 再配布するなら `third_party/voice` の LGPL-2.1
   (GStreamer / GLib) を扱う必要がある** (R5)。ルート NOTICE には未記載。
   `third_party/{v8,powershell,wine,wezterm}` も棚卸しが必要。
2. **Cline は NOTICE を持たない** Apache-2.0。fork 時は NOTICE 新設が必要かの判断。
3. **Aider のライセンスファイルは `LICENSE.txt`** (大文字小文字の確認)。
4. `cargo-deny` (codex / goose)・`oxlint`+`prettier` (opencode)・`biome` (cline) は
   **機械検査の存在**として妥当。加えて SBOM 生成 (catalog §5 の Syft/Grype) を
   fork 候補には必須とする。

### C. LunaLabs 要件との対照で埋めるべき空白

1. **テレメトリ/外部送信の既定動作** (R11)。AGENTS.md の秘密情報禁止と衝突しうる。
2. **ガバナンス追従性**: goose は `aaif-goose/goose` へ移行済み (R16)。
   opencode は `anomalyco/opencode` (本家系譜との関係が未確認)。
3. **aarch64 (Raspberry Pi 4) での実行可否**:
   - codex: Bazel + Cargo。bazel は aarch64 で追加検討が必要。
   - goose: `build-cli-linux.yml`・`CUSTOM_DISTROS.md`・`RISCV_SETUP.md` が存在し
     異アーキテクチャ配布の実績がある。**aarch64 適合の見込みが最も高い**。
   - openhands: `desktop-linux.yml` と helm があるがアーキテクチャ限定は未確認。
   - opencode: `tauri-linux`・`nix-eval` はあるが aarch64 は未確認。
4. **Aider の docker/Dockerfile** (`appuser` uid 1000 を作る非 root 化) は
   権限層が 0 件という評価と矛盾しないが、register の「サンドボックス 0 件」を
   「docker 公式イメージあり」と補足すべき。

---

## 採否の妥当性 (OSS-REGISTER.md の判断が根拠に見合うか)

register の各結論を一次資料と突き合わせた結果は以下のとおり。

| register の結論 | 根拠の裏付け | 判定 |
|---|---|---|
| 1. 最優先は OpenHands (統制代表) | README に "Run OpenHands, Claude Code, Codex, Gemini, Pi, OpenCode, or any ACP-compatible agent across local, remote, and cloud backends" と明記。`src/components/features/backends/`・`src/api/cloud/`・`playwright.bind-policy.config.ts`・`helm/agent-canvas/templates/rbac.yaml` が実在 | **方向性は妥当**。ただし「隔離が多層」という根拠は E2E の読み間違い (R2)。beta ステータスも README バッジで確認済み |
| 2. 最も重厚なのは Codex CLI (隔離代表) | `linux-sandbox/src/bwrap.rs` 122.6KB・`sandboxing/src/seatbelt*.rs` (seatbelt_tests.rs 116.4KB 含む)・`windows-sandbox-rs/src` 73 ファイル・`protocol/src/permissions.rs` 180.5KB・`core/tests/suite/approvals.rs` 175.8KB・`core/src/tools/network_approval.rs` 48KB・`.github/workflows/cargo-deny.yml` | **妥当**。6 件中唯一 OS ネイティブ 3 階層を実装保有。118 クレート表記のみ誤り |
| 3. Cline・Goose は権限設計の参照 | Cline: `plugin-sandbox.ts` 23.9KB・`command-guard.ts` 13.5KB・`subprocess-sandbox.ts` 12.8KB・`command-guard.test.ts` 13.9KB・`plugin-sandbox.test.ts` 33.3KB が実在。Goose: `permission_inspector.rs` 16.2KB・`permission_judge.rs` 10.6KB・`permission_store.rs` 4.7KB・`config/permission.rs` 22.2KB が実在 | **妥当** |
| 4. Aider は本体不適用 | ツリー全体で権限・隔離関連ファイル名 0 件 (再検証でも同じ)、最終 commit 2026-05-22 で 141 日前 | **妥当**。ただし CI 11 workflow は生きている点を補足 (R17) |
| 5. 比較試験 3 件 = OpenHands + Codex CLI + OpenCode | 上記 1・2 が成立しているため、OpenHands を「統制代表」に据える根拠は README で十分。OpenCode を「軽量代表」に据える根拠も `cli/cmd/run` 37 ファイル・`core/src/tool` 20・`packages/llm` 152 ファイルで成立 | **据え置き可**。ただし評価軸の組み替えを推奨 (下記) |
| 6. 6 件共通の弱点はログとキャンセル | 誤り | **要修正** (R3) |

**総合**: 採否の**方向性** (OpenHands 統制 / Codex CLI 隔離 / Cline・Goose 権限参照 /
Aider 不適用) は一次資料と整合しており、結論として採用できる。しかし
register が根拠として挙げた技術的事実のうち 2 件 (OpenHands backend sandbox E2E、
OpenCode containers) が読み間違いであり、1 件 (共通弱点) が完全に誤り。
**結論は維持・根拠は差し替え**が正しい対処。

---

## 結論と推奨

### 判定

- **01-opencode-analysis.md: 修正必要** — 構成・ライセンス・権限モジュールの
  存在記述は高い精度。しかし `packages/containers` の誤読 (R1)、GitHub 連携の
  「未確認」 (R7)、`packages/` 14 件の脱落 (R8)、言語数 (R9) を修正すること。
  隔離に関しては「OS レベル隔離は存在しない」という結論は維持してよい。
- **02-openhands-analysis.md: 修正必要** — 最大の根拠 (backend sandbox E2E) が
  読み間違い (R2)。「multi-agent 統制センターとして設計思想が一致」という
  方向性の判断自体は README の記述 (OpenHands/Claude Code/Codex/Gemini/Pi/OpenCode を
  local/remote/cloud 横断で実行) で支持されるので、**結論は維持**してよいが
  「隔離が多層で重厚」という表現は削除。バージョン 1.26.0 を追記 (R10)。
- **03-cline-analysis.md: 修正必要** — 権限・防御モジュールの列挙は正確で
  参考実装としての価値は本物。ただしログとキャンセルの「未確認」が誤り (R3)、
  ファイル数基準の未記載 (R6)、文字化け 5 箇所 (R13) を修正。
- **04-codex-cli-analysis.md: 修正必要** — 3 OS ネイティブサンドボックス・
  permissions・approvals・cargo-deny の記載は正確で 6 件中最も情報密度が高い。
  ただし「OpenAI 前提」の誤り (R4)、`third_party/voice` LGPL-2.1 の見落とし (R5)、
  118 クレートの誤り (R6)、network_approval.rs の二重記載 (R14) を修正。
  guardian の記述を拡張 (本レビュー所見: 30 ファイル超・複数クレートに及ぶ
  実装であり、LunaLabs の Supervisor 概念の最有力な参照)。
- **05-goose-analysis.md: 修正必要** — 権限層 (inspector/judge/store) と
  AAIF 移行の記述は正確。隔離の根的証拠が導入手順書だった点 (R15)、
  permission_persistence のパス誤り (R12)、ログ/キャンセルの見落とし (R3) を修正。
  テレメトリ (gen_ai_telemetry.rs) と `goose/src/logging/` に言及すべき。
- **06-aider-analysis.md: 修正必要 (軽微)** — 主結論 (権限層 0 件・14 編集戦略・
  141 日停滞) はすべて一次資料で検証できた。ただし CI workflow の存在 (R17) と
  `docker/Dockerfile` の非 root 化、`controllers` としての `coders/__init__.py` が
  公開する 14 クラスの正確な内訳を追記。
- **OSS-REGISTER.md: 修正必要** — 結論 6 を全面的に書き換え (R3)。
  Goose URL を `aaif-goose/goose` に更新 (R16)。Codex を「118 クレート」
  から「111 crates (codex-rs)」に修正。版の欄を埋める
  (OpenHands 1.26.0 など)。

### 推奨する次の一手

1. **R1/R2/R3/R4/R5/R16 の 6 点を 01〜06 と register に反映** (私には書込権限がないため
   [tsukikage](v1) または後続セッションが実施)。
2. 比較試験の候補は **OpenHands + Codex CLI + OpenCode の据え置きでもよい**が、
   評価軸を「モデル選択」から **「Supervisor が複数エージェントをどう監視・割込・
   記録するか」** に組み替える。具体的には
   - Codex CLI: guardian (30+ ファイル) / interrupt (interrupt.rs, turn_aborted.rs,
     extension_interruption.rs) / rollout (JSONL 記録) / network_approval
   - Cline: cancelTask / cancelQueuedPrompt / grpc-recorder / logging
   - Goose: state_machine/tests/cancellation.rs / permission inspector-judge-store /
     gen_ai_telemetry
   の 3 件を権限・監視・割込の**実装比較**の対象にする。
3. **Aider は本体不適用の判断を維持**。権限層 0 件は再検証でも揺るがなかった。
   ただし `repomap.py` 28KB・`coders/` 14 クラスは Lang の設計資料として
   クリーンルーム参照の価値が高い (レポートの推薦は妥当)。
4. **次 Wave の check-list**: 「未確認」と書く前に、最低でも
   (a) ファイル名グロブ再検索 (b) 対応 `README`/`docs` の grep (c) 対応 workflow 名の列挙
   の 3 ステップを踏む。今回の誤りはすべてこの 3 ステップで防げた。
   再帰/非再帰のカウント基準も併記する。

---

## 付録: 検証に用いたコマンド (読み取りのみ)

```
git -C <clone> log -1 --format="%h %ci %s"      # 6 件すべて
git -C <clone> remote -v
Get-Content <clone>/LICENSE -TotalCount 5       # 6 件すべて
Get-ChildItem <clone> -Recurse -File |
  Where-Object { $_.Name -match '<pattern>' }   # 名前ベース再検索
```

- 検証パターン: `cancel|interrupt|abort` / `log|logging|trace|telemetry|audit|rollout` /
  `github|pull.?request` / `bwrap|bubblewrap|landlock|seccomp|seatbelt|sandbox` /
  `sandbox|permission|approval|policy|container|isolat|acl|guard`

## 委譲事項 (本サブエージェントでは実施不可)

1. 本ファイルの commit と `CHANGELOG.md` への追記 (git 書込禁止のため未実施)。
2. `agents/docs/agentslist.md` への [kagami](v1) 追記、`agents/list/kagami.md` の作成、
   `agents/docs/cmdlog.md` への記録。
3. 上記 R1〜R17 の 01〜06 および `OSS-REGISTER.md` への反映。
