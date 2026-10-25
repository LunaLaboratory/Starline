# 16-dependency-update-compare

- カテゴリ: C
- 対象: renovate / dependabot / custom
- 実施日: 2026/10/11
- 実行者: subagent-C-16 (Supervisor[kagerou] 配下 / 再投入3回目・レポート未作成からの復帰)

> 前提: `projects/software/oss4/reports/08-renovate-analysis.md` (44.149.2・AGPL-3.0-only・manager 117) を読み済み。
> 本レポートは **重複を避け**、08 が扱わなかった「Dependabot」「自前スクリプト」との**比較軸**を一次資料で埋める。

## 要約 (3行以内)

- LunaLabs (Rust+TS 中心・GitHub Actions・Docker を併用) には **Dependabot (GitHub 内蔵・無料・管理対象エコシステム4種すべてをカバー) が第一推奨**。Renovate は AGPL-3.0-only の network use 条項 (§13) と大きな必要権限のため、**実行のみ**の利用に限定される。
- 自前スクリプト (npm outdated / cargo outdated + PR 自動作成) は npm のみ `--json` で機械可読な出力を得られる一方、**Cargo には公式の `cargo outdated` が存在しない** (公式コマンド一覧に無く、ドキュメントページは 404。非公式サードパーツ製のため追加クレートが必要) ため、Rust 側の網羅が自前の弱点になる。
- 30 リポジトリ/30 インスタンス運用では「Renovate の token スコープ + config 注入」の運用負荷が支配的になるため、**Dependabot を既定とし、Renovate は権限分離した自己ホスト で「実行のみ」利用する**二段構えを提案する。

---

## 詳細 (比較表)

### 1. 対応エコシステム (LunaLabs が使う4種に限定)

| 観点 | Renovate | Dependabot | 自前スクリプト |
|---|---|---|---|
| npm (package.json / lock) | [事実] 117 managers のうち `npm` を実装 (`lib/modules/manager/npm/`)、versioning も `npm`/`node` として登録。lock 更新は `updateLockedDependency` 系 | [事実] YAML value `npm`。**version updates / security updates いずれも可**。private dependency repos は組織オーナー許可で可 | [事実] `npm outdated` は `--json` を提供。**package.json の範囲 (`^1.2.3`) を尊重した一覧** (wanted = 範囲充足最大版)。ただし `--all` 指定まで direct deps のみ |
| pnpm / yarn | [事実] manager として `npm` 系 (pnpm-workspace 対応) と `yarn` 系を別 manager として実装 | [事実] pnpm は YAML value **`npm`** として登録 (v7〜v10)。yarn v1〜v4 も同様に `npm` 扱い | ✗ 自前で `pnpm outdated` / `yarn outdated` を別途呼び分けが必要 |
| Cargo (Cargo.toml / Cargo.lock) | [事実] manager `cargo`、versioning `cargo`、datasource `crate` / `crate-registry-api`。`allowCustomCrateGitRegistries` (既定 false) あり | [事実] YAML value `cargo` (v1)。version / security updates **いずれも可**、private repos 可、private registries 可。vendoring は非対応 | **✗ 決定的** ([事実] The Cargo Book の General Commands に `outdated` は存在せず、`cargo-outdated.html` は **404**。`cargo outdated` は非公式サードパーツ製) |
| GitHub Actions (`.github/workflows/*.yml` の `uses:`) | [事実] versioning `github-actions` を実装。workflow ファイルの action 参照を更新 | [事実] YAML value `github-actions`。version / security updates **いずれも可**。ただし reusable workflow の Git ref 更新にも対応と明記 | △ `uses:` 行のパース自体は容易だが、action の「latest release 解決」+ コミット SHA 参照との混在解決は自前実装が必要 |
| Docker (Dockerfile / compose) | [事実] versioning `docker` + datasource `docker-tags` / `docker-digest` / `docker-hub-cache` | [事実] YAML value `docker` (v1)。**version updates は可・security updates は不可**。`docker-compose` (v2/v3) も version updates 可。private registries 可 | △ digest pin からの自動更新は自分で digest 取得 API を叩く必要がある |
| Bazel / Helm / devcontainers / Bun | [事実] Bazel (v7-v9)、Helm、devcontainers、Bun (>=v1.1.39) 相当を実装 | [事実] Bazel / Helm / devcontainers / Bun はいずれも **version updates のみ、security updates は不可** | ✗ 網羅性で劣る |

[事実] 網羅性の総数比較 (08 レポートより引用・重複回避のため参照のみ): Renovate は manager 117 / datasource 82 / versioning 55 / platform 11。Dependabot は上表 4 エコシステムすべてをカバーするがエコシステム数は Renovate に遠く及ばない (08 の §11 bot-comparison 表で Renovate 公式も「GitHub が対応する範囲 (限定)」と表現)。

### 2. 運用モデル

| 観点 | Renovate | Dependabot | 自前スクリプト |
|---|---|---|---|
| 実行主体 | [事実] **自己ホストが基本**。公式ドキュメントの distributions は npm CLI (`renovate` package) / Docker (`renovate/renovate`, linux/amd64+arm64、`-full` 版あり) / GitHub Action (`renovatebot/github-action`) / GitLab Runner | [事実] **GitHub 側でホスト**。`.github/dependabot.yml` を既定ブランチに置くだけでスケジュール実行 | 自前で cron / GitHub Actions を用意 |
| 必要なインフラ | [事実] VM またはコンテナ + cron 的スケジューラ。公式は **1時間ごとの実行を推奨**。config.js (JS/TS/JSON/YAML) を env `RENOVATE_CONFIG_FILE` で指定 | [事実] インフラ不要 (GitHub サービスの一部) | GitHub Actions 無料枠 or 実機 cron |
| 必須ランタイム | [事実] npm 版は **Node ^24.11.0 / pnpm ^11.0.0** (`package.json`)。実機 Raspberry Pi 4 (arm64) では Node 24 を別途調達するか Docker イメージ (arm64 提供) が必要 | 不要 | 既存 CI |
| 組織横断スキャン | [事実] `autodiscover` (既定 false) + `autodiscoverFilter` でアカウント全体をスキャン。recipe 一覧を 1 プロセスで**直列**処理 | [事実] リポジトリごとに独立。org 全体の一括管理設定は `dependabot.yml` の各 repo 配置が必要 (組織既定値の仕組みは本文で未確認) | 自前で repo 一覧を管理 |
| 30 リポジトリ運用 | [事実] 1 プロセスで直列 + HTTP キュー/スロットル制御。実行時間は repo 数に比例して伸びる | [事実] GitHub 側が並列にさばく。利用者側の実行待ちは実質ゼロ | repo 数分の実行を自前で直列/並列化 |

### 3. ライセンスと義務 (LunaLabs = Obsidian 一体・private repo での扱い)

| 観点 | Renovate | Dependabot | 自前スクリプト |
|---|---|---|---|
| ライセンス | [事実] **AGPL-3.0-only** (or-later ではない)。`package.json` の `license` フィールドとルート `license` ファイル (AGPL v3 全文) で確認済み (08 §7) | [事実] コード非提供の SaaS。**「Dependabot and all related features are covered by GitHub's Terms of Service」** (公式ドキュメント原文) | 自前コードのライセンスは自由 |
| network use 条項 (§13) | [事実] 発動条件は「**modified** + ネットワーク越しのユーザーへ提供」。**無改変で動かすだけなら §2 の "unlimited permission to run the unmodified Program" が適用され、伝播しない**。LunaLabs が無改変のまま cron/CI で動かす現状の使い方 (08 §7.2 の A/B パターン) なら AGPL 開示義務は生じない | 該当なし (コードを頒布しない) | 該当なし |
| 派生・組み込み | [事実] §5 は "you must license the entire work, as a whole, under this License"。**製品/サービス本体への組み込みは派生物全体が AGPL 化**。08 §7.2 の D/E/F を参照 | 該当なし | 該当なし |
| TOS 上の注意 | [事実] self-hosted (OSS CLI) は "does not 'phone home', send telemetry"。ただし民間レジストリ照会時の情報送信は "We don't know of any public registries which reverse lookup IP addresses" と明示的に留保されている | [事実] private registry 認証情報・依存メタ情報は GitHub 側が保持。Telemetry は GitHub 社の TOS/プライバシー管轄 | 送信先を完全に自己制御できる |
| 商用例外の有無 | [事実] OSS にはデュアルライセンス記載なし。ただし **`mend/renovate-ce-ee` (Community/Enterprise Edition) は "licensed using an end-user license agreement (EULA) and not the Affero General Public License"** と公式に明記。AGPL を避けたい商用経路は存在する | 該当なし | — |

[解釈] LunaLabs はリポジトリ本体が **private** なので、Dependabot 利用は ToS 違反にならない。Renovate を**無改変 Docker イメージ**として動かす運用 (08 §10 の方式 A) も同様に合法。AGPL が問題になるのは「製品へ組み込む」「改変版をネットワーク提供する」ケースのみであり、いずれも現在の用途の範囲外 (08 と同結論)。

### 4. 権限・PR 自動生成リスク・config 注入

| 観点 | Renovate | Dependabot | 自前スクリプト |
|---|---|---|---|
| GitHub token スコープ | [事実] 自己ホストは **dedicated ユーザー名の Personal Access Token** (公式推奨名 `@renovate-bot`) が必要。Forking Renovate の権限表 (公式): `Dependabot alerts: read`, `Administration: read`, `Metadata: read`, `Code: read and write`, `Commit statuses: read and write`, `Issues: read and write`, `Pull Requests: read and write`。Mend アプリはさらに `Checks` と `Workflows` (read+write) も要求 | [事実] **GitHub 側が管理するため利用者が token を作らない**。`dependabot.yml` を repo に置くだけ。private registry の認証情報は `registries` キーで設定 | [事実] `gh pr create` / REST API は PAT が必要。スコープ設計は自分で行う |
| 内部者リスク | [事実] 公式ドキュメントが自己ホストの節で明記: "Because such insider attack is an inherent and unavoidable risk, the Renovate project will not issue CVEs (or GHSAs) for such attacks" 。`postUpgradeTasks` / wrapper (`gradlew`) / `allowScripts=true` 時に repo 由来コードが実行される | [事実] 公式は "Dependabot signs its own commits by default"。GitHub 側で隔離実行され、repo 側シェルへの code execution はドキュメント上に経路がない | [事実] 実行はすべて自分のランナー内。`npm install` 等の install script 実行リスクは同様に存在 |
| config 注入 | [事実] repo ローカル設定 (`renovate.json` 等) が inputs。**過去に `allowedEnv` / `allowedHeaders` の bypass 3 件と SSRF 1 件** が GHSA 化 (08 §12-2: `GHSA-6873-xr44-22vm` critical / `GHSA-6j6f-fh7w-vvjr` / `GHSA-8rqp-w6vc-pf27`)。コマンドインジェクション 12 件 (08 §12-3) | [事実] config は `.github/dependabot.yml` の**既定ブランチ**のみ。設定構造は閉じており (version/updates/package-ecosystem/directory/schedule 等)、repo 依存ファイルをシェルに流す経路はドキュメント上にない | 自分で書く分は自分の設計責任。ただし自作パーサのバグが同等の注入面になる |
| 緩和策 (自己管理側) | [事実] self-hosted config で `allowedEnv` / `allowedHeaders` (既定 `X-*`) / `allowScripts` / `allowedCommands` / `allowedUnsafeExecutions` / `detectHostRulesFromEnv` を絞れる。"Violations of sensitive configuration options ... will **always** abort the repository" | [事実] branch protection と required review で Dependabot PR を人間レビューに通す構成が可能 (公式は "You check that your tests pass, review the changelog and release notes" と説明) | 同じく branch protection |

### 5. コスト

| 観点 | Renovate | Dependabot | 自前スクリプト |
|---|---|---|---|
| ライセンス料 | [事実] OSS CLI は無償。CE/EE は有償 (EULA) | [事実] Free プランに含まれる。GitHub 料金ページ Free 欄に **"Dependabot security and version updates"** と明記 | 無償 |
| Compute | [事実] GitHub Action 配布を使う場合: public repo は無料、private repo は Actions の無料枠 (Free 2,000 分/月・Team 3,000 分/月) を消費。Docker 自己ホストなら CPU/ネットワークを自腹。実機 RPi 4 arm64 では毎回フルスキャン+レジストリアクセスが律速 (08 §9.2 推測) | [事実] GitHub 側が実行。利用者の compute を消費しない | Actions 無料枠 or 実機 cron |
| API レート制限 | [事実] self-hosted は外部レジストリ (npmjs, crates.io, GH API) へのアクセスが主。GitHub API を使う場合は **PAT 5,000 req/h**。公式は changelog 取得用に github.com PAT (read-only) を推奨 | [事実] GitHub 内部実行。`GITHUB_TOKEN` は 1,000 req/h per repo (Enterprise Cloud は 15,000) | [事実] REST API: PAT **5,000 req/h**、content 生成は **80 件/分・500 件/時** の上限。30 repo × 1日1回なら余裕だが更新が多い repo では衝突し得る |
| 保守 | [事実] `executionTimeout` / `prCommitsPerRunLimit` / `repositoryCache` (Redis) 等の self-hosted オプション群を管理する必要がある。日々のリリース追従は Renovate 自身の犬喰いで自動化される | ほぼゼロ (GitHub 側) | **最大**。`npm outdated` と Cargo 側の差異、PR の冪等性、rebase、ラベル、失敗通知をすべて自前で実装・保守 |

### 6. 自前スクリプトの工数見積 (npm + cargo + PR 自動作成)

[推測/提案] 以下は人日換算の概算。根拠は「08 に Renovate の同等機能が 1〜3 人日で動く (方式 A)」という実測値を基準に、**自前では欠ける機能を埋めるコストを積んだ**もの。

| やること | 見込み工数 | 中身 |
|---|---|---|
| `npm outdated --json` パーサ + package.json 更新 | 0.5 人日 | wanted/latest の 3 値解釈、semver 範囲 (`^1.2.3`) の維持ルール |
| lock ファイル更新 (`npm install --package-lock-only`) | 0.5 人日 | lock 整合性・不要依存の prune |
| Cargo 側: `cargo outdated` 相当 | **2〜4 人日** | 非公式サブコマンドの追加 install が必要。かつ crates.io API で version 一覧を引く処理 (semver 比較は `semver` crate) と `Cargo.toml` の `dep = "1.2"` 書換え (serde ではなく文字列処理になるため脆い) |
| GitHub Actions / Dockerfile 更新 | 1 人日 | `uses:` 行と `FROM` のパース、digest ↔ tag 変換 |
| PR 自動作成 (`gh pr create`) | 0.5 人日 | ブランチ名規則・ラベル・本文テンプレート |
| 冪等性 (既存 PR の検出・rebase・クローズ) | 3〜5 人日 | **ここが消えると同じ PR が量産される** |
| 失敗通知・スケジューリング・排他制御 | 1〜2 人日 | cron or Actions schedule、同時実行のロック |
| **合計** | **約 9〜14 人日** | Renovate 方式 A の 1〜3 人日に対し 4〜5 倍 |

[解釈] さらに「エコシステムを 1 つ増やすたびに +0.5〜3 人日」が後から発生する。Renovate の差別化ポイントはまさにこの**manager 追加が設定ファイル (`customManagers`) で済む**点 (08 §5.2) であり、自前には同等の拡張性がない。

### 7. LunaLabs への推奨

[提案] **推奨: Dependabot を第一選択 (既定) とし、Renovate は権限分離した別ランナーで "実行のみ" 利用する二段構え。**

理由:

1. **[事実] コストがゼロで、必要な 4 エコシステム (npm・Cargo・GitHub Actions・Docker) をすべてカバーする。** Docker だけ security updates が無い点は [事実] だが、Docker はバージョン更新 PR で賄える。
2. **[事実] 初回設定が `.github/dependabot.yml` 1 ファイル** (version/updates/package-ecosystem/directory/schedule が必須キー)。08 で見積もった Renovate 方式 A (1〜3 人日) と比較しても、追加インフラ・Node 24 調達・token スコープ設計・hostRules 設定が不要。
3. **[事実] AGPL-3.0-only の network use 条項が一切絡まない。** 08 §7 の結論「実行のみなら安全」を維持しつつ、将来「製品へ組み込む」欲望が生じたときも Dependabot には帰属問題がない。
4. **[事実] Dependabot は既定で 3 日の cooldown を version updates に適用する** (security updates は除外)。これは 08 §9.1 で Renovate 側に欲しくなった `minimumReleaseAge` (サプライチェーン対策) と同等の効果を、設定なしで得られる。
5. **[推測] 30 リポジトリ運用では、自己ホスト Renovate の「token スコープ + config 注入」管理が 30 倍に増幅する。** Dependabot なら repo ごとの分離が GitHub 側で自動的に成立する。将来 30 体のエージェントがそれぞれ repo を持つ構成になっても、各 repo は `dependabot.yml` を置くだけで足りる。

[提案] Renovate を使うべき条件 (いずれかに当てはまるときだけ):
- `customManagers` (正規表現ベースの manager 追加) が必要な独自フォーマットの依存が repo に出てきた
- Dependency Dashboard (Issue ベースのヘッドレス UI) で横断的に依存を棚卸ししたくなった
- **1 リポジトリ内で大量の依存をまとめて group 化**したい (Dependabot の grouping はセキュリティ更新向けが主)
- Docker の digest 更新や private registry 込みの精密な制御が必要

[提案] 二段構えの具体像:
- **第 1 層 (既定)**: 全 repo に `.github/dependabot.yml`。`schedule.interval: weekly`、`cooldown` を既定 3 日のまま活用、PR は branch protection + required review で人間がマージ。
- **第 2 層 (任意)**: 共有プリセットを配布する中央 repo (`lunalabs-shared/presets`) のみ Renovate を GitHub Action / self-hosted で「無改変実行」。**token は dedicated ユーザー (`@renovate-bot` 相当) に分離**し、`allowedEnv`/`allowedHeaders`/`allowScripts`/`allowedCommands`/`allowedUnsafeExecutions` は空または必要最小限に落とす (08 §12-2 の推奨と同じ)。
- **補助 (任意)**: 週 1 回の `npm audit` と `cargo audit` を GitHub Actions で回す (これは Renovate/Dependabot のいずれでも代替できない脆弱性検査)。

[非推奨] 自前スクリプトは「§6 の 9〜14 人日 + 恒久保守」を払っても npm・Cargo の両方で Renovate/Dependabot の代替にならない。特に Cargo 側は非公式の `cargo outdated` 追加 install が必要なうえ、同等の lock 更新・PR 冪等性を持たせるには差分がさらに膨らむ。**サンプル用途 (単発の棚卸しレポート生成) に限定すべき。**

[提案] ただし一つだけ自前が正当化される場面: **Dependabot が非対応のファイル** (例: LunaLabs 独自の `agents/tools/registry.json` や独自 DSL のバージョン一覧) を更新したい場合。このときは PR 生成部分だけを `gh pr create` で自作し、差分抽出は正規表現で書く (Renovate の `customManagers` と同じ考え方)。

---

## 出典 (URL)

一次資料 12 件 (すべて GitHub/公式ドキュメント/web、未 clone・未 git 操作):

1. https://docs.github.com/en/code-security/dependabot/ecosystems-supported-by-dependabot/supported-ecosystems-and-repositories — Dependabot 対応エコシステム・対応可否の一覧表 (npm・Cargo・github-actions・docker・bazel・helm 等)
2. https://docs.github.com/en/code-security/dependabot/dependabot-version-updates/about-dependabot-version-updates — version updates の前提 (セマンティックバージョニング判定、既定 cooldown 3 日、security updates は除外、TOS 適用)
3. https://docs.github.com/en/code-security/concepts/supply-chain-security/about-the-dependabot-yml-file — `dependabot.yml` の必須キー (version/updates/package-ecosystem/directory or directories/schedule.interval)・YAML 構文・既定ブランチ配置
4. https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-security-updates — security updates の有効条件・commit 自動署名・grouping・compatibility scores
5. https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-alerts — alerts の前提 (GitHub Advisory Database 依存・Actions は semver のみ SHA は対象外・archived repo 非スキャン)
6. https://docs.npmjs.com/cli/v11/commands/npm-outdated — `npm outdated` の `--json`・`--all`・`wanted`/`latest` の意味・`min-release-age` / `before` / `min-release-age-exclude` のフィルタ
7. https://doc.rust-lang.org/cargo/commands/general-commands.html + https://doc.rust-lang.org/cargo/commands/cargo-outdated.html (404) — `cargo outdated` は Cargo Book の General Commands に存在せず、ページも 404。非公式サブコマンドである根拠
8. https://cli.github.com/manual/gh_pr_create — `gh pr create` のオプション (`--base` `--head` `--body` `--fill` `--label` 等) と前提 (ブランチの push が必要)
9. https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api — 主要レート制限 (unauthenticated 60/h、PAT 5,000/h、GitHub App installation 5,000〜12,500/h、`GITHUB_TOKEN` 1,000/h per repo、content 生成 80/分・500/時)
10. https://docs.renovatebot.com/running/ — distributions (npm CLI・Docker linux/amd64+arm64 と `-full`・GitHub Action・GitLab Runner・CE/EE・Forking)・認証 (dedicated PAT)・global config の指定方法・**hourly 実行推奨**・`RENOVATE_GITHUB_COM_TOKEN` 推奨・**CE/EE は "licensed using an end-user license agreement (EULA) and not the Affero General Public License"**
11. https://docs.renovatebot.com/self-hosted-configuration/ — `allowScripts` / `allowPlugins` / `allowedCommands` / `allowedEnv` / `allowedHeaders` / `allowedUnsafeExecutions` / `autodiscover` / `autodiscoverFilter` / `cacheDir` / `repositoryCache` の定義と既定値
12. https://docs.renovatebot.com/security-and-permissions/ — Forking Renovate と Mend アプリの権限表・"insider attack ... will not issue CVEs"・self-hosted は phone home なし

参考 (比較の二次資料):
13. https://github.com/pricing — Free プランに "Dependabot security and version updates" と明記・Actions 無料枠 (Free 2,000 分/月・Team 3,000 分/月)
14. https://github.com/renovatebot/renovate (リポジトリ: 本調査では clone せず、GitHub Releases API・`package.json`・`license` の内容を 08 レポート経由で参照)

---

## 確信度 (high/medium/low) と未検証事項

### 確信度

| 論点 | 確信度 | 根拠 |
|---|---|---|
| Dependabot が必要な 4 エコシステムを version updates として扱える | **high** | 公式表で 4 種すべて ✓ (npm/cargo/github-actions/docker) |
| Dependabot の Docker は security updates 非対応 | **high** | 公式表の Docker 行で security updates 列が ✗ |
| `cargo outdated` は非公式 | **high** | The Cargo Book の General Commands に存在せず、公式ページ 404 |
| Renovate 無改変実行は AGPL 伝播なし | **high** | 08 §7 (LICENSE 実物確認済み) と公式ドキュメントの §2 引用 |
| Ce/EE は AGPL でなく EULA | **high** | 公式ドキュメントの明示文 |
| Dependabot の cooldown 既定 3 日 | **high** | 公式 version updates ページの明示文 |
| 自前スクリプトの工数 9〜14 人日 | **low** | 見積もりであり未実測。03 の Node 24 調達や 08 の方式 A 実測を基準にした類推 |
| Dependabot の組織既定設定 (org 全体への強制) | **low** | 本調査では未確認。「組織設定から既定 `dependabot.yml` を配る仕組みがあるか」を未検証 |
| Dependabot PR に対する GitHub Actions の権限 | **low** | Dependabot が PR を開き actions をトリガできる (公式に記載) ことまでは確認したが、**トークンの権限が自動的に read-only になることの一次資料は未取得** |

### 未検証事項 (次回以降に確認すべき点)

1. **Dependabot の組織単位の一括設定可否** — 「組織の全 repo に既定 `dependabot.yml` を配布する仕組み」があるのか。30 repo 運用の成否に直結するので要確認。
2. **Dependabot PR の `GITHUB_TOKEN` 権限** — Dependabot が作成した PR 上のワークフローが read-only トークンで実行されるか (サプライチェーン防御として重要)。
3. **LunaLabs の実 repo 構成** — `projects/software/bang-runtime`, `projects/software/lang-language`, `projects/software/comet` のどれが GitHub 上に private repo として置かれているか。/Obsidian 一体運用で Rust+TS のモノレポなのか、repo 分割なのかで Dependabot の `directory` 指定が変わる。
4. **Cargo の workspace / private registry** — LunaLabs が crates.io のみを使うか、private ミラーを使うか。後者なら Dependabot 側は private registries 設定 (公式に対応済み) が必要。
5. **`projects/software/comet` は nested git repo** のため、親 repo の Dependabot が中を追跡できない (AGENTS.md 記載)。この repo だけ別途 `dependabot.yml` が必要か。
6. **GitHub Actions の無料枠の実消費** — Renovate を GitHub Action で回す場合、private repo では Free 2,000 分/月を消費する。実測値なし。

---

## 次アクション

1. **[提案] すぐ着手 (5分)**: テスト用 repo に `.github/dependabot.yml` を作成し、`package-ecosystem: "npm"` と `"cargo"` を `directory: "/"` で登録・`schedule.interval: weekly` にして初回 PR を確認する。速度の体感と PR 内容の粒度を評価。
2. **[提案] 並行して検証 (30分)**: Dependabot PR 上の workflows の `GITHUB_TOKEN` 権限 (未検証事項 2) と、組織既定設定 (未検証事項 1) を GitHub docs で確認する。ここが Dependabot の扱いを大きく変える。
3. **[提案] 判断の分岐 (後日)**: 未検証事項 1〜2 が満たせない、または 30 repo 運用で repo ごとの設定分散が辛い場合は、08 §7.3/§7.4 の結論どおり **Renovate 無改変実行 (方式 A: 公式 Docker / GitHub Action)** に切替える。このとき `allowedEnv` / `allowedHeaders` / `allowScripts` / `allowedCommands` / `allowedUnsafeExecutions` を最小化し、token は dedicated ユーザーに分離する。
4. **[提案] 自前を使う条件を明文化**: 独自フォーマットの依存ファイルが出現した時のみ、`gh pr create` + 正規表現の最小スクリプトを作る。それまでは**自前スクリプトは作らない** (工数 9〜14 人日の無駄)。
5. **[提案] Supervisor への申し送り**: 本レポートの推奨は Dependabot 第一・Renovate 第二。この並び順は 08 レポートの「実行のみなら Renovate が最も適合」と**矛盾しない** (両者とも第一になる条件が異なる)。30 repo / 30 インスタンス運用に踏み込むなら、Dependabot 側の org 一括管理 (未検証事項 1) がデシジョンメーカー。

---

- 作成: subagent-C-16 / 2026-10-11 / clone なし・git 操作なし・他ファイル書換なし
- 所要時間: 約 15 分相当

