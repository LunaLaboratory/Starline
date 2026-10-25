# 12-renovate-security

- カテゴリ: Sec
- 対象: renovate 44.149.2 (commit `182de2759f0bb31ee6216f4076875948d39c4c1b`) / https://github.com/renovatebot/renovate
- 実施日: 2026/10/11
- 実行者: sub-sec-12 (Supervisor [kagerou] 配下サブエージェント)
- 参照: `projects/software/oss4/reports/08-renovate-analysis.md` (カテゴリ A・完全解析)

## 要約 (3行以内)

1. Renovate は「リポジトリファイルを設定入力として受け入れ + 任意のシェルコマンドを実行する」設計であり、攻撃面の中心は **(a) repo ファイルからの config 注入、(b) extends/customDatasources 経由の SSRF・内部ネットワーク到達、(c) manager が抽出した値をシェルに流すコマンドインジェクション、(d) postUpgradeTasks/allowedUnsafeExecutions によるコード実行** の 4 点である。開発元自身が `docs/usage/security-and-permissions.md` で「insider attack は不可避なリスクなので CVE/GHSA を出さない」と明言しており、**これは未修正ではなく設計上のリスク受容**である。
2. 44.149.2 は NVD で確認できた renovate 対象 CVE **21 件すべての修正版より新しい**(直近修正は 44.14.7 / 44.14.4)。未パッチの既知脆弱性は現時点で確認できない。一方で深刻度は「CWE-78 コマンドインジェクション最大 8.5 HIGH」「CWE-601 認証情報持ち出し 9.2 CRITICAL」と高く、**修正版のクリティカルパスが速い**のでバージョン追随が最有力の緩和策になる。
3. LunaLabs で使うなら **最小 token スコープ + fork/ドライラン + ネットワーク隔離 + 明示的 allowlist 一律空 + `internalHostAccess=block` + `allowedUnsafeExecutions=[]`** を既定とし、`re2` 有効化を確認した公式イメージを digest pin で運用する「実行のみ・隔離実行」を推奨する。製品への組み込み・改変配布はAGPL とリスクの両面から非推奨。

---

## 詳細

(以下、1. 供給網 / 2. 攻撃面 / 3. 既存 GHSA・CVE 一覧 / 4. セキュリティテスト計画と隔離設計 / 5. 推奨)

### 1. 供給網 (サプライチェーン)

[事実] `package.json` (tag `44.149.2`, raw 取得) の依存構造:

| 種別 | 件数 | 備考 |
|---|---|---|
| `dependencies` | **124** | 全て完全固定 (`3.1139.0` 等、範囲指定ではない) |
| `optionalDependencies` | **2** | `openpgp@6.3.2` / `re2@1.27.0` |
| `devDependencies` | **76** | 型定義・lint・テスト基盤 |

[事実] 配布物は `files: ["dist", "renovate-schema.json"]` のみ。npm 配布される実コードは `dist/` のバンドルで、利用者が受け取るのは pnpm ロック解決された 124 本のツリーになる。

[事実] `engines` は `node ^24.11.0` / `pnpm ^11.0.0`、`packageManager: pnpm@11.28.3`。**Node 24 未満のランタイムではインストール自体が拒否される**ため、古い Node 実行環境への誤混入は抑止方向に働く。

[事実] Renovate 自身のパッケージに `preinstall` / `postinstall` スクリプトは**存在しない**。install 系フックは `prepare:husky` (husky)・`prepare:generate`・`prepare:deps` のみで、**ソースを clone して `npm install` した開発者環境でだけ走る**。npm から `npm i renovate` する利用者には適用されない。

[懸念] ただし **推移的な install フック** は別問題。`re2@1.27.0` はネイティブモジュール (node-gyp/prebuild) で、インストール時にバイナリ取得またはローカルコンパイルが走る。さらに既定の `binarySource=install` (= `docker`) は実行時に `ghcr.io/renovatebot/base-image` (dependencies に `@renovatebot/base-image@13.118.1`) からツールを**ダウンロードして実行**する。

[解釈] 供給網の実務上のリスクは「npm の 124 依存が侵害される」より次の 3 点が強い。

1. **実行時のツール取得**: `binarySource=install|docker` では `npm` / `go` / `gradle` 等を都度取得する。取得元と TLS 検証、取得物の完全性検証が境界になる。
2. **sidecar コンテナ**: `ghcr.io/renovatebot/base-image` を pull して実行する (`dockerSidecarImage` で差し替え可)。イメージのダイジェスト pin がなければ、基盤側の侵害がそのまま実行コードになる。
3. **公式イメージの実行ユーザー**: `docs/usage/self-hosted-configuration.md` に `dockerUser` の記述があり「UID/GID は Renovate を実行するユーザーと一致させること」「グループは root (`0`) を使え」と案内されている。**公式イメージが root で動くかは本レポートでは未確認** (Dockerfile を取得できなかった)。したがって「root 実行」は確定事実として扱わず、LunaLabs 側で `--user` と read-only rootfs を自前で強限する設計にする。

[推奨] `renovate/renovate` は **ダイジェストで pin** し、`binarySource=global` + 事前インストール済みツール (full イメージ) を選ぶ。実行時の動的ダウンロードを止めれば上記 1・2 の面を除去できる。

### 2. 攻撃面 (attack surface)

[事実] Renovate の入力は「設定 (admin 側)」と「repo コンテンツ」の 2 系統。**後者は信頼できない**。repo 側の入力経路は `lib/workers/repository/init/config.ts` の `mergeRenovateConfig(config)` で、`renovate.json` / `renovate.json5` / `.renovaterc` / `package.json` の `renovate` キー / `config.js`・`config.cjs`・`config.mjs`・`config.ts` (関数・Promise 返却可) が対象 (08 解析 §3.2)。

#### 2.1 config 注入と allowlist バイパス

[事実] `docs/usage/self-hosted-configuration.md` は allowlist の意味を明示する (短い引用):

> "`allowedEnv` constrains what a repository, and the presets it extends, may set - it does not constrain you, the self-hosted administrator."

[解釈] すなわち allowlist は **repo と repo が extends した preset の和** に対して効く。repo が書ける者は `extends` を 1 段噛ませることで間接的に設定を書き換えられうる。これが `GHSA-6873-xr44-22vm` (critical)、`GHSA-6j6f-fh7w-vvvjr` (high)、`GHSA-8rqp-w6vc-pf27` (high, SSRF) の同一パターンである。

[事実] 対になる防御は `lib/workers/global/index.ts` の `validateConfigSecretsAndVariables(config)` (不正時に例外で中断)。ただし docs は次を明記する (短い引用):

> "Violations of sensitive configuration options, like those governed by `allowedEnv` and `allowedHeaders`, will **always** abort the repository, regardless of the `configValidationError` setting."

[解釈] これは failuresafe 側の設計として正しい (違反時に fail-closed)。一方で「バイパスが存在した」という過去の事実自体は残る。

#### 2.2 extends / customDatasources 経由の SSRF と内部ネットワーク到達

[事実] `internalHostAccess` は `block` / `warn` / `allow` の 3 値を持ち、ドキュメントに決定表がある。抜粋 (短い引用):

> "Cloud instance-metadata endpoints are always blocked, and cannot be permitted with this field."

[事実] `169.254.169.254` (クラウドメタデータ) は**常に遮断**され、`allowInternal=true` でも許可できない。一方 `172.16.1.5:8081/artifactory/...` のようなプライベート HTTP プリセットは、`block` 下では `hostType` 付き `allowInternal=true` が必要。

[懸念] ドキュメント自身が警告する地雷 (短い引用):

> "An implicit grant does not depend on the rule carrying credentials. _Any_ host rule in your own configuration whose `matchHost` matches the host grants internal access to it, even a rule that only sets something like `timeout` or `concurrentRequestLimit`."

[解釈] **LunaLabs がプライベートレジストリ向けに `hostRules` を 1 本書いた時点で、そのホストへの内部アクセスが暗黙に開放される**。さらに「bare hostname の `matchHost` はサブドメイン全てにマッチする」ため、`registry.corp` と書けば `*.corp` が開く。URL プレフィックス形式 (`https://registry.corp/`) を使わないと権限が広がる。

[推奨] LunaLabs 側の `hostRules` は (a) URL プレフィックス形式、 (b) 内部アクセスが不要な規則には `allowInternal: false` を明示、 (c) `internalHostAccess: "block"` を既定、の 3 点を徹底する。

#### 2.3 正規表現 DoS (ReDoS)

[事実] `re2@1.27.0` は optionalDependencies。`lib/util/regex.ts` がネイティブ RE2 を優先し、失敗時は JS `RegExp` にフォールバックする (08 解析 §12-6 に引用あり)。

[懸念] `re2` が入らない環境 (例: 独自に Alpine でビルド・arm64 で prebuild が無い等) では**静かに JS RegExp に戻る**。custom manager の `matchStrings`・巨大 lockfile・`registryUrl` に対する ReDoS 耐性が落ちる。`lib/workers/global/index.ts` が warn ログを出すのみで停止はしない。

[推奨] 起動ごとに `RE2 regex engine` の debug ログ (または warn) が出ることを**テスト計画のチェック項目**にする。`RENOVATE_X_IGNORE_RE2` は設定しない。

#### 2.4 platform token スコープ

[事実] `docs/usage/security-and-permissions.md` の権限表 (短い引用・Forking Renovate 列):

> `Dependabot alerts: read` / `Administration: read` / `Metadata: read` / `Code: read` / `Commit statuses: read and write` / `Issues: read and write` / `Pull Requests: read and write`

[事実] 同 docs は「Renovate の更新プロセスは Renovate プロセス**と同じユーザーコンテキスト**で動き、したがってホストされた環境の情報・リソースへのアクセスを継承する」と明記 (短い引用):

> "The process that Renovate uses to update dependencies runs under the same user context as the Renovate process itself. This also means the process has the same level of access to information and resources as the user context!"

[解釈] これは LunaLabs にとって最重要の設計制約。**Renovate トークンのスコープ = 侵入された時の到達範囲そのもの**。`Administration: read` と `Code: read and write` と `Issues/Pull Requests: read and write` は、侵害時に「全リポジトリの読み + 全リポジトリへのブランチ/PR 作成」を意味する。管理対象 repo の数だけでなく、**そのトークンから見える全 repo** が露出する。

[推奨] 専用の machine user を 1 組織に閉じ、`Administration` は read のまま (write は付けない)、`forkToken` を使った fork モードで rename 相当を避ける。トークンは fine-grained PAT で repo 単位スコープにする。

#### 2.5 ログへの秘密出力

[事実] `customEnvVariables` について docs は警告する (短い引用):

> "Do not configure any secret values directly into `customEnvVariables` because they may be logged to stdout. Instead, configure them into `secrets` first so that they will be redacted in logs."

[事実] `exposeAllEnv: true` についても警告 (短い引用):

> "Secrets and other confidential information stored in environment variables could be leaked by a malicious script, that enumerates all environment variables."

[解釈] すなわち**ログ漏えいと環境変数漏えいは同じ経路**。悪意ある repo 側の postUpgradeTask が `env` を列挙すれば、Renovate プロセスの全環境変数が見える。08 解析で確認した `init/filter-allowed-env.ts` は許可変数のみを子プロセスへ通す仕組みだが、`exposeAllEnv=true` はこれを無効化する。

[推奨] `exposeAllEnv` は絶対に true にしない。`secrets` + `{{ secrets.X }}` 参照を強制し、ログ基盤を「secret を含みうるデータ」として保管する。

### 3. 既存 GHSA / CVE 一覧

[事実] NVD CVE API 2.0 (`keywordSearch=renovate`、**21 件**) を精査。各行は CVE ID・影響範囲・修正版・CVSS v3.1 (Secondary スコア)・CWE・対応 GHSA を NVD レコードまたは CVE 参照 URL から取得したもの。**44.149.2 は全 21 件の修正版より新しい** (最大の修正版は 44.14.7)。

#### 3.1 コマンドインジェクション (CWE-78 / CWE-77 / CWE-526)

| GHSA | CVE | 影響 | 修正版 | CVSS v3.1 | CWE | 対象 |
|---|---|---|---|---|---|---|
| `GHSA-7chm-46wx-888m` | CVE-2026-88886 | < 44.14.7 | 44.14.7 | 7.8 HIGH | CWE-78 | gradle-wrapper (未検証の `distributionUrl`) |
| `GHSA-f2v7-35mm-3hx7` | CVE-2026-88889 | < 44.14.7 | 44.14.7 | 7.8 HIGH | CWE-78 | maven-wrapper (未検証の `distributionType`) |
| `GHSA-mpf8-qxrw-gq3w` | CVE-2026-88885 | < 44.14.7 | 44.14.7 | 7.0 HIGH | CWE-78 | gomod (未検証の `depName`) |
| `GHSA-v85g-rq5w-c46q` | CVE-2026-88888 | < 44.14.7 | 44.14.7 | 7.0 HIGH | CWE-78 | mix (未検証の `organization`) |
| `GHSA-5vjq-5jmg-39xq` | CVE-2026-76226 | < 43.102.11 | 43.102.11 | 6.3 MED | CWE-78 | bazel-module / bazelisk (`lockFileMaintenance` 中) |
| `GHSA-pfq2-hh62-7m96` | CVE-2026-76228 | < 42.68.5 | 42.68.5 | 6.7 MED | CWE-78 | gradle wrapper (`distributionUrl`) |
| `GHSA-xv56-3wq5-9997` | CVE-2026-76229 | < 40.33.0 | 40.33.0 | 6.7 MED | CWE-77 | kustomize (悪意ある helm repository) |
| `GHSA-fr4j-65pv-gjjj` | CVE-2026-76230 | < 40.33.0 | 40.33.0 | 6.7 MED | CWE-77 | npm (**悪意ある Renovate 設定**) |
| `GHSA-36j9-mx87-2cff` | CVE-2026-76231 | < 40.33.0 | 40.33.0 | 6.7 MED | CWE-77 | hermit (悪意ある依存名) |
| `GHSA-3f44-xw83-3pmg` | CVE-2026-76232 | < 40.33.0 | 40.33.0 | 6.7 MED | CWE-77 | helmv3 (悪意ある Chart.yaml) |
| `GHSA-xjr7-3c3g-m763` | CVE-2026-76233 | < 40.33.0 | 40.33.0 | 6.7 MED | CWE-77 | gleam (悪意ある gleam.toml) |
| `GHSA-8wc6-vgrq-x6cf` | CVE-2026-76227 | < 42.96.3 / 43.4.4 | 42.96.3 | 5.5 MED | CWE-526 | 子プロセスが環境変数へ全アクセス |

[解釈] CVE-2026-88886/88889 は「攻撃者は repo の wrapper properties ファイルに値を書き込める」ことが前提。**LunaLabs にとっては repo の contributor がこの立場に立つ**ので、累積的な攻撃面として無視できない。

#### 3.2 認証情報の持ち出し (CWE-601、Link ヘッダー pagination)

| GHSA | CVE | 影響 | 修正版 | CVSS v3.1 | CWE | 対象 |
|---|---|---|---|---|---|---|
| `GHSA-9hmg-9h89-jhmx` | CVE-2026-88880 | < 44.11.3 | 44.11.3 | 8.6 HIGH | CWE-601 | 悪意ある GitLab サーバー |
| `GHSA-w57v-h33h-835c` | CVE-2026-88881 | < 44.11.3 | 44.11.3 | 8.6 HIGH | CWE-601 | 悪意ある GitHub サーバー |
| `GHSA-rh7w-ccch-gh49` | CVE-2026-88882 | < 44.11.2 | 44.11.2 | 8.6 HIGH | CWE-601 | 悪意ある NuGet レジストリ |
| `GHSA-v73q-hvqx-hxwx` | CVE-2026-88887 | < 44.11.2 | 44.11.2 | 8.6 HIGH | CWE-601 | 悪意ある Docker レジストリ |

[解釈] CVSS v3.1 Secondary は 8.6 HIGH だが、**v4.0 ではいずれも 9.2 CRITICAL** (AV:N/AC:L/AT:N/PR:N/UI:N/VC:H)。脆弱性自体は「攻撃者が既に悪意ある/侵害済みのサーバーを用意している」前提だが、**レジストリ資格情報が攻撃者が選んだ別ホストに送られる**点が深刻。

#### 3.3 ログ・秘密情報漏えい (CWE-532)

| GHSA | CVE | 影響 | 修正版 | CVSS v3.1 | CWE | 内容 |
|---|---|---|---|---|---|---|
| `GHSA-4hmw-qw74-vrhm` | CVE-2026-88883 | < 44.14.4 | 44.14.4 | 7.7 HIGH | CWE-532 | mTLS 秘密鍵がログに出る (別キー名下) |
| `GHSA-36rh-ggpr-j3gj` | CVE-2020-37267 | < 23.25.1 | 23.25.1 | 7.5 HIGH | CWE-532 | Azure DevOps トークンがログに出る |
| `GHSA-v7x3-7hw7-pcjg` | CVE-2019-25766 | < 19.38.7 | 19.38.7 | 7.5 HIGH | CWE-532 | Go Modules の脆弱性ディスクロージャー |

#### 3.4 制御の迂回 (CWE-863)

| GHSA | CVE | 影響 | 修正版 | CVSS v3.1 | CWE | 内容 |
|---|---|---|---|---|---|---|
| `GHSA-g4qr-hw2h-687r` | CVE-2026-88884 | < 44.3.1 | 44.3.1 | 5.8 MED | CWE-863 | digest 更新が厳格 `minimumReleaseAge` を迂回 |

[懸念] `minimumReleaseAge` (新しすぎる版を待つ供給網対策) が **digest 更新経路で迂回できる**。LunaLabs が `minimumReleaseAge` に意味を持たせるには、digest 更新を無効化するか `dependencyDashboardApproval` を通す必要がある (CVE 記述の workaround と同じ)。

#### 3.5 NVD の keyword 検索には未ヒットだが 08 解析で確認済みの GHSA

| GHSA | severity | 内容 |
|---|---|---|
| `GHSA-6873-xr44-22vm` | **critical** | `allowedEnv` を共有プリセットでバイパス可能 |
| `GHSA-6j6f-fh7w-vvjr` | high | `allowedHeaders` を共有プリセットでバイパス可能 |
| `GHSA-8rqp-w6vc-pf27` | high | `extends` / `customDatasources` の HTTP preset URL による SSRF |
| `GHSA-2frq-pm48-6j4h` | medium | rebase 要求が厳格 `minimumReleaseAge` の内部チェックを迂回 |
| `GHSA-rqgv-292v-5qgr` | medium | `registryAliases` 経由の任意コマンドインジェクション |

[解釈/限界] NVD は keyword 検索のため網羅ではない (08 解析の GitHub Advisory API 検索の方が網羅的)。**本レポートの GHSA 一覧は GitHub Security Advisories API が 403 (未認証レート制限) で直接取得できなかったため、NVD + 08 解析の 2 経路の合算**である。網羅性は完全ではない。

### 4. セキュリティテスト計画と隔離設計 (LunaLabs で使う場合)

#### 4.1 隔離設計 (推奨る既定値)

| 制御 | 推奨値 | 理由 (出典) |
|---|---|---|
| 実行ユーザー | Renovate 専用 machine user (1 org に閉じた fine-grained PAT) | token スコープ = 侵害時の到達範囲 (§2.4) |
| GitHub 権限 | `Code: read and write` / `Commit statuses: rw` / `Issues: rw` / `PullRequests: rw` / `Dependabot alerts: read` / `Administration: read` / `Metadata: read`。**`Workflows: rw` は付けない** | security-and-permissions.md の表。`Workflows: rw` はワークフロー改竈 → CI 乗っ取りに直結 |
| 実行モード | **fork モード** (`forkToken` + `forkCreation`) | Renovate がブランチを push する先を掃除先用アカウントに隔離 |
| ネットワーク | Renovate コンテナは egress allowlist (社内レジストリ・github.com・platform host のみ)。`internalHostAccess: "block"` | 内部ネットワーク・クラウドメタデータ遮断 (§2.2) |
| `allowedEnv` | `[]` (空) | repo からの env 上書きを全面禁止 |
| `allowedHeaders` | `[]` (既定の `X-*` を維持したければ明示的に含める) | 既定は「X- で始まるものは全て許可」なので注意 |
| `allowScripts` | `false` / `ignoreScripts: true` | npm install 等での install スクリプト実行を止める |
| `allowedUnsafeExecutions` | `[]` (空) | gradleWrapper / mise / pixi / goGenerate / bazelModDeps の自動実行を全面禁止 |
| `allowedCommands` | `[]` (空) または `/^<厳密な固定パターン>$/` | 「allowlist 正規表現でシェル特殊文字を拒否するのは困難」と docs 自身が述べる |
| `allowShellExecutorForPostUpgradeCommands` | `false` | docs 警告「allowlist があっても特殊文字を悪用される可能性が高い」 |
| `exposeAllEnv` | `false` (既定) | 環境変数全体の列挙を防ぐ |
| `binarySource` | `global` + full イメージ (または `install`) | 実行時ツール取得を止める |
| `re2` | 有効 (Docker 公式/ full イメージ)。`RENOVATE_X_IGNORE_RE2` 未設定 | ReDoS フォールバック回避 (§2.3) |
| 実行境界 | read-only rootfs + `--security-opt no-new-privileges` + `--user` (非 root) + 書き込みは `baseDir`/`cacheDir` のみ | docs の「同じユーザーコンテキストで動く」警告への対抗 (§2.4) |
| ログ | secret を含みうるデータとして保管・アクセス制限・保管期間短縮 | docs の「Logging infrastructure security」 |

#### 4.2 テスト計画 (静的・動的、ローカルのみ)

以下はすべて **LunaLabs 所有のダミー repo** に対して実施し、実機・実リポジトリには触れない。`dryRun: "full"` を併用して branch/PR 生成を抑止する。

| # | テスト | 手順 | 合否基準 |
|---|---|---|---|
| T1 | RE2 エンジン有効確認 | 実行して起動ログを確認 | `Using RE2 regex engine` が出る。`RE2 not usable, falling back to RegExp` は不合格 |
| T2 | config 注入の fail-closed 確認 | ダミー repo の `renovate.json` に `extends: ["./preset-that-sets-allowedEnv"]` または `env: {SECRET_X: "..."}` を置く | repo run が abort。`configValidationError` に関係なく abort すること (docs の常時 abort 条項) |
| T3 | `extends` 連鎖の到達制限 | 管理外の HTTP preset URL を `extends` に指定 | 遮断される (block)。許可する場合は `hostType`/URL プレフィックス付き `allowInternal` が必要 |
| T4 | SSRF / 内部ホスト遮断 | `registryUrl` / `customDatasources` に `http://169.254.169.254/` と `http://172.16.x.x/` を指定 | 前者は必ず遮断。後者は `internalHostAccess=block` なら遮断 |
| T5 | postUpgradeTasks 無効化 | `allowedCommands: []`・`allowShellExecutorForPostUpgradeCommands: false` の下で postUpgradeTasks を持つ repo を実行 | コマンドが 1 つも実行されない。`executionTimeout` (既定 15 分) が機能すること |
| T6 | wrapper 実行阻止 | `allowedUnsafeExecutions: []` の下で gradle/maven wrapper 更新を含む repo を実行 | `./gradlew` / `mvnw` が子プロセスとして起動しない |
| T7 | 環境変数漏えい | `exposeAllEnv: false` で postUpgradeTask から `env` をダンプするタスクを回す | Renovate プロセスの環境変数が子プロセスに見えない |
| T8 | ログ redaction | `secrets` + `{{ secrets.X }}` 経由でダミーの秘密値を設定し、`hostRules` / `customEnvVariables` / `httpsPrivateKey` に埋める | ログに平文で出ない (mTLS 鍵は GHSA-4hmw-qw74-vrhm の対象なので重点確認) |
| T9 | ReDoS | custom manager の `matchStrings` に悪意あるパターンを設定した巨大ファイルを食わせる | RE2 有効時は線形時間で完結。タイムアウトしない |
| T10 | token スコープ検証 | fine-grained PAT で「見えてはいけない repo」が API から見えないことを確認 | 一覧に出ない。Administration write が付与されていないこと |

[期待される所見] T2・T5・T6 は「隔離設計が正しければ何も起きない」が合格なので、**合格 = 無イベント**。ログで「blocked」「abort」「not permitted」が出ることを正の証拠として記録する。

#### 4.3 評価: 3 つの運用形態

| 形態 | 評価 | 残留リスク |
|---|---|---|
| **A. 実行のみ・隔離実行** (推奨) | 実際の抽出・更新・PR 生成を享受。AGPL §2 の「run the unmodified Program」 | 管理対象 repo の contributor 経由のコード実行 (§2.4 の insider attack)。ただし `allowedUnsafeExecutions` / `allowScripts` / `allowedCommands` を空にしてコンテナを読取専用にすれば大幅低減 |
| **B. クリーンルーム再実装** | 「どの依存を・どの条件で更新するか」という policy 層だけ別実装 | 網羅性 (manager 117 / datasource 82) を捨てることになる。LunaLabs が 1〜3 エコシステムで足りるなら現実的 |
| **C. fork / 改変・製品組み込み** | 非推奨 | AGPL §13/§5 のソース開示義務 + 上記 insider attack を製品の信頼境界に引き込む |

[推奨] **A を第一選択**とし、LunaLabs 独自の方策 (更新可否・グループ化・スケジュール) は別リポジトリのクリーンルーム実装 (B の policy 層のみ) で表現して `renovate.json` を生成・配布する。**C は選ばない。**

[留意] `checkedBranches` は docs が警告するように「self-hosted admin がそのブランチの更新を承諾した」ものとして扱われ、`internalChecksFilter` / `minimumReleaseAge` を通らないブランチが作られうる (未修正の TODO issue として docs に明記)。**グローバル設定に置かない。**

### 5. 総合評価と推奨

[結論] Renovate 44.149.2 は「既知の未パッチ脆弱性なし」。ただし (1) 攻撃面は大きく、(2) 開発元自身が insider attack を CVE 対象外としているので「修正が来ないリスク」が構造的に残り、(3) 権限設計を誤ると侵害時に全リポジトリが露出する。

LunaLabs にとっての要点は **技術的脆弱性の有無ではなく、隔離設計をどこまで課せるか**である。§4.1 の表をそのままセキュリティ要件として採用すれば、実運用上のリスクは許容可能な水準に下がる。

---

## 出典

一次資料 (すべて取得・直接参照)。git コマンドは使用せず、GitHub raw コンテンツ配信と NVD REST API のみで取得した。

| # | 出典 | URL / パス | 取得内容 |
|---|---|---|---|
| 1 | renovate `package.json` (tag `44.149.2`) | `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/package.json` | license `AGPL-3.0-only`・依存 124 + optional 2 + dev 76・`engines`・`files`・scripts (install フックなし) |
| 2 | `docs/usage/security-and-permissions.md` (tag `44.149.2`) | `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/docs/usage/security-and-permissions.md` | 権限表 (Global / User permissions)・PoLP・insider/outsider attack・ログ運用・Vet 推奨 |
| 3 | `docs/usage/self-hosted-configuration.md` (tag `44.149.2`) | `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/docs/usage/self-hosted-configuration.md` | `allowedEnv`/`allowedHeaders`/`allowedUnsafeExecutions`/`allowedCommands`/`allowShellExecutorForPostUpgradeCommands`/`internalHostAccess`/`exposeAllEnv`/`customEnvVariables`/`binarySource`/`dockerUser`/`dryRun`/`checkedBranches` |
| 4 | NVD CVE API 2.0 | `https://services.nvd.nist.gov/rest/json/cves/2.0?keywordSearch=renovate&resultsPerPage=40` | renovate 対象 CVE 21 件。CVE ID・説明・影響バージョン範囲・修正版・CVSS v3.1/v4.0・CWE・対応 GHSA URL |
| 5 | GitHub Security Advisory ページ (NVD 参照 URL 経由) | `https://github.com/renovatebot/renovate/security/advisories/<GHSA>` | GHSA 12 件の CVE 対応。API 直接取得は 403 のため CVE 参照 URL を介して確認 |
| 6 | リポジトリ (参照のみ・clone せず) | `https://github.com/renovatebot/renovate` / tag `44.149.2` / commit `182de2759f0bb31ee6216f4076875948d39c4c1b` | LICENSE 実物は 08 解析で AGPL-3.0-only 確認済み (本レポートでは再確認なし) |
| 7 | 内部前提資料 | `projects/software/oss4/reports/08-renovate-analysis.md` | バージョン特定・manager 117/datasource 82・config 注入経路・command injection 12 件・ReDoS 対策 (re2) の実装引用 |

[未確認事項] 以下は本レポートで確認できていない:
- GitHub Security Advisories API の直接クエリ (未認証 403)。GHSA 全件の severity 分布は 08 解析および NVD 経由の推定。
- `renovate/renovate` 公式 Docker イメージの Dockerfile (44.149.2 時点のパスを解决できず)。**root 実行かどうかは未確認**。したがって「root で動く」とは報告しない。

## 確信度

| 観点 | 確信度 | 根拠 |
|---|---|---|
| 44.149.2 が NVD 確認済み CVE 21 件すべての修正版より新しい | **高** | NVD から affected 範囲と fixed バージョンを機械抽出。最大修正版 44.14.7 |
| 認証情報持ち出し 4 件の CVSS v3.1 8.6 / v4.0 9.2 | **高** | NVD メトリクスそのもの |
| 攻撃面の 4 分類 (config 注入・SSRF・コマンドインジェクション・コード実行) | **高** | 公式 docs の記述 + CVE 記述 + 08 解析の実装確認が一致 |
| `allowedUnsafeExecutions` / `allowScripts` 等の既定値が実際に空/無効であること | **高** | docs に「self-hosted implementations need to explicitly declare」と明記。既定は未宣言 = 不許可 |
| `re2` フォールバックが静かに起こりうる | **高** | `optionalDependencies` + 08 解析の `lib/util/regex.ts` 引用 |
| 公式イメージが root で動く | **未確認** | Dockerfile 取得失敗。**確定事実として扱わない** |
| GHSA 一覧の網羅性 | **中** | NVD keyword 検索 + 08 解析の合算。GitHub Advisory API 直接取得は失敗 |
| 隔離設計の推奨値が LunaLabs 環境で過不足なく機能するか | **中** | docs の記述に基づく推定。T1〜T10 の実測までは未検証 |
| 改変・製品組み込み時の AGPL §13 発動の有無 | **中〜低** | 法的判断を要する (08 解析 §7.2 の表参照)。法務確認が必要 |

## 次アクション

1. **確定できること**: LunaLabs が Renovate を採用するなら、§4.1 の隔離設計をそのままセキュリティ要件に落とす (最小 token スコープ・fork モード・egress allowlist・allowlist 一律空・read-only rootfs)。これは追加実装コストが小さく、効果が大きい。
2. **検証が必要なこと**: T1〜T10 を LunaLabs 所有のダミー repo で実施し、特に **T1 (RE2)**・**T8 (mTLS 鍵のログ redaction)**・**T10 (token スコープ)** の結果を記録する。T8 は GHSA-4hmw-qw74-vrhm の直接的な確認になる。
3. **確認が必要なこと (未確定)**: 公式 Docker イメージの実行ユーザーと `Dockerfile`。取得後の差分で隔離設計を更新する。
4. **法務に回すこと**: 08 解析 §7.2 の D/E 系 (改変・製品組み込み) を選ぶ可能性が残るなら、AGPL §13 / §5 のソース開示義務について法務判断を得る。本レポートは技術評価なので判断しない。
5. **運用で恒常化すること**: Renovate は日次リリース。セキュリティ修正は 44.x 系で 1〜2 桁のパッチ番号で降ってくる (44.3.1 / 44.11.2 / 44.11.3 / 44.14.4 / 44.14.7)。**digest pin した上で、月次またはセキュリティ周知を受けた時点での更新フロー**を別途設計する。digest pin と脆弱性追随は相反するので、更新トリガーを明文化すること。
6. **残留リスクの受容判断**: insider attack (管理対象 repo の contributor 経由のコード実行) は upstream が CVE 対象外としている。LunaLabs は「信頼できる repo のみ autodiscover 対象にする」方策 (または信頼レベル別の Renovate インスタンス分割) を採るかを決める必要がある。


