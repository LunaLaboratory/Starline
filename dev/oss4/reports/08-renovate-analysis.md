# 08-renovate-analysis

- カテゴリ: A
- 対象: renovate@44.149.2 / https://github.com/renovatebot/renovate
- 実施日: 2026/10/10
- 実行者: subagent-A-08 (Supervisor[kagerou] 配下)

## 要約 (3行以内)

- Renovate は Mend 社が保守する AGPL-3.0-only の依存更新ツールで、2026-10-10 リリースの `44.149.2`(commit `182de2759f0bb31ee6216f4076875948d39c4c1b`)を解析した。**LICENSE 実物を確認し、ルートの `license` ファイルが GNU AGPL v3 全文、`package.json` の `license` フィールドが `AGPL-3.0-only`(or-later ではない)であることを確定した。**
- 依存更新の核は「manager がファイルから依存を抽出 → datasource がバージョン一覧を取得 → versioning が範囲解決・次の値を計算」という 3 段パイプラインで、manager 117 種・datasource 82 種・versioning 55 種・platform 11 種が実装されている。
- **実行のみなら LunaLabs に最も適合する選択肢(§13 ネットワーク共有条項は発動しない)。ただし内蔵・改変・製品組み込みは派生物全体が AGPL 化するため、別プロセス分離または rules engine のみクリーンルームリライトを推奨する。**

---

## 詳細

### 1. バージョン特定と基本情報

[事実] GitHub Releases API の latest は以下のとおり。

| 項目 | 値 |
|---|---|
| tag | `44.149.2` |
| commit SHA (annotated tag の参照先) | `182de2759f0bb31ee6216f4076875948d39c4c1b` |
| published_at | `2026-10-10T11:08:35Z` |
| 直近の修正 | cache キー生成の共通ヘルパー化 (#46811)、datasource の ref 別 digest キャッシュ (#46819) |
| リリース頻度 | 日次〜週次で連続リリース(タグ履歴が `44.149.2`→`44.149.1`→…と連番) |

[事実] `package.json` より抜粋(短い引用):

```json
"license": "AGPL-3.0-only",
"type": "module",
"engines": { "node": "^24.11.0", "pnpm": "^11.0.0" },
"dependencies": { ... },
"optionalDependencies": { "openpgp": "6.3.2", "re2": "1.27.0" }
```

[事実] 直接依存の内訳は `dependencies` 124 件・`optionalDependencies` 2 件・`devDependencies` 76 件。Node は `^24.11.0` と非常に新しいメジャーを要求する。

[推測] `re2` が optionalDependencies である点は後述の ReDoS 対策(§12-6)のためのフォールバック付きネイティブ依存であり、Docker イメージ等では `re2` 有りで動く構成が基本になっていると考えられる。

### 2. モノレポ構成

[事実] リポジトリルートの主要エントリは `lib/`, `docs/`, `tools/`, `data/`, `test/`, `__mocks__`, `patches/`, `readme.md`, `license`(拡張子なし), `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`。

[事実] `lib/` 直下は以下のとおり(ディレクトリ一覧から確認):

- `lib/renovate.ts` — CLI エントリ(`package.json` の `bin` は `dist/renovate.js`)
- `lib/config-validator.ts` — `renovate-config-validator` バイナリ
- `lib/config/` — 設定オプション定義・プリセット解決・バリデーション・シークレット復号
- `lib/workers/` — 実行ワーカー(`global` と `repository` の 2 層)
- `lib/modules/` — manager / datasource / versioning / platform の 4 モジュール群
- `lib/logger/`, `lib/util/`, `lib/instrumentation/`, `lib/types/`, `lib/constants/`, `lib/data/`

[事実] モジュール別登録数(`api.set(...)` の出現数を各 `api.ts` でカウント):

| モジュール | 登録数 | レジストリ本体 |
|---|---|---|
| manager | **117** | `lib/modules/manager/api.ts` |
| datasource | **82** | `lib/modules/datasource/api.ts` |
| versioning | **55** | `lib/modules/versioning/api.ts` |
| platform | **11** | `lib/modules/platform/api.ts` |

[事実] `readme.md` には「Supports over 90 different package managers」とあり、実装済み manager 数はこれを上回る。platform は GitHub / GitLab / Bitbucket / Azure DevOps / AWS CodeCommit(実験的)/ Gitea / Forgejo / Gerrit(実験的)/ SCM-Manager(実験的)。

### 3. 主要モジュールの構造

#### 3.1 manager(抽出・書換)

[事実] manager の公開インターフェースは `lib/modules/manager/types.ts` の `ManagerApiBase` で、主要メンバーは以下のとおり。

| メンバー | 役割 |
|---|---|
| `defaultConfig` | manager 既定値 |
| `supportedDatasources` | 対応 datasource |
| `extractPackageFile(content, fileName, config)` | **ファイル 1 つから依存を抽出** |
| `extractAllPackageFiles(config, files)` | ファイル群をまとめて抽出(モノレポ等) |
| `updateDependency({ fileContent, packageFile, upgrade })` | ファイル内容を書き換えて新内容を返す |
| `updateLockedDependency({ packageFile, lockFile, ... })` | ロックファイル更新 |
| `updateArtifacts({ packageFileName, updatedDeps, newPackageFileContent, config })` | 成果物(ロックファイル再生成等) |
| `getRangeStrategy(config)` | manager 固有の rangeStrategy 決定 |
| `bumpPackageVersion(content, currentValue, bumpVersion, packageFile)` | バージョン棚上げ |
| `lockFileNames`, `supportsLockFileMaintenance` | ロックファイル保守 |
| `knownDepTypes`, `detectGlobalConfig` | depType 表示名・グローバル設定検出 |

[事実] manager の一覧を束ねる `lib/modules/manager/index.ts` は `extractPackageFile()` を薄いディスパッチャとして実装し、カスタム manager(`custom.*` 接頭辞)は `customManagers` マップから引く。`getManagerList()` はビルトイン manager のみ、`allManagersList` はビルトイン + カスタムの和。

#### 3.2 worker/repository init(初期化)

[事実] `lib/workers/repository/init/` の構成は以下のとおり。

- `init/index.ts` — 初期化エントリ
- `init/apis.ts` — バージョン制約を含む API(v2/docker 等)初期化
- `init/cache.ts` — キャッシュ層構築
- `init/config.ts` — **リポジトリ設定の取得開始点**
- `init/inherited.ts` — モノレポ/親組織からの継承設定
- `init/merge.ts` — 設定マージ
- `init/filter-allowed-env.ts` — **許可された環境変数のフィルタリング**
- `init/types.ts`, `init/vulnerability.ts`

[事実] `lib/workers/repository/init/config.ts` は 3 段の直列処理(短い引用):

```ts
config.baseBranch = config.defaultBranch;
config = await mergeInheritedConfig(config);
config = await checkOnboardingBranch(config);
config = await mergeRenovateConfig(config);
```

[解釈] すなわち「既定ブランチ確定 → 継承設定(meliorate/organization/monorepo)→ onboarding 判定 → `renovate.json`/`.renovaterc`/`package.json` の `renovate` フィールド等の repo ローカル設定マージ」となる。repo 内ファイルが設定入力になる点が §12-3 の注入リスクに対応する。

[事実] 設定の探索対象名は `config/parse/file.ts` と `lib/workers/global/config/parse/__fixtures__/` から、`renovate.json` / `renovate.json5` / `.renovaterc` / `.renovaterc.json` / `package.json`(`renovate` キー)/ `config.js` / `config.cjs` / `config.mjs` / `config.ts` / `config.yaml` など。拡張子別の探索順は `__fixtures__/.renovaterc`・`__fixtures__/config-async-function.js`・`__fixtures__/config-function-promise.js` 等の存在から関数・Promise 形式の設定ファイルも許容する。

#### 3.3 ブランチ/コミット戦略と PR 生成

[事実] `lib/workers/repository/update/branch/` は以下のとおり。

| ファイル | 役割 |
|---|---|
| `update/branch/index.ts` | ブランチ更新の総括 |
| `update/branch/commit.ts` | コミット作成 |
| `update/branch/check-existing.ts` / `handle-existing.ts` / `reuse.ts` | 既存ブランチの検出・再利用 |
| `update/branch/bump-versions.ts` | バージョン値の書換 |
| `update/branch/artifacts.ts` | 成果物更新 |
| `update/branch/auto-replace.ts` | `replaceString` 自動置換 |
| `update/branch/automerge.ts` | 自動マージ |
| `update/branch/schedule.ts` | スケジュール適用 |
| `update/branch/execute-post-upgrade-commands.ts` | **post-upgrade コマンド実行** |
| `update/branch/status-checks.ts`, `lock-files/index.ts` | ステータスチェック・ロックファイル |

[事実] `lib/workers/repository/update/pr/` は PR 生成側で、`pr/index.ts`, `pr/automerge.ts`, `pr/labels.ts`, `pr/participants.ts`, `pr/code-owners.ts`, `pr/pr-reuse.ts`, `pr/pr-cache.ts`, `pr/pr-fingerprint.ts`, および本文組み立ての `pr/body/`(`header.ts`, `updates-table.ts`, `notes.ts`, `changelogs.ts`, `config-description.ts`, `controls.ts`, `footer.ts`)、changelog 取得の `pr/changelog/`(github, gitlab, bitbucket, bitbucket-server, gitea, forgejo 各 source)。

[事実] ブランチ名は `lib/workers/repository/updates/branch-name.ts`, 更新の平坦化は `updates/flatten.ts`, 更新生成は `updates/generate.ts`, 分岐は `updates/branchify.ts`。

[事実] `lib/workers/repository/process/write.ts` は依存ごとの更新書き込みまとめ、`process/fetch.ts` は更新対象の事前取得、`process/extract-update.ts`・`process/libyear.ts`・`process/limits.ts`・`process/sort.ts`・`process/vulnerabilities.ts` が従属する。

[事実] onboarding は `lib/workers/repository/onboarding/` の `branch/`(onboarding ブランチ方式)と `pr/`(onboarding PR 方式)の 2 系統を持つ。

#### 3.4 scheduling と Dependency Dashboard

[事実] スケジュール関連は `lib/workers/repository/update/branch/schedule.ts`(ブランチ生成時のスケジュール評価)と、依存としては `@breejs/later@4.2.0`(cron 風 later 式)・`croner@10.0.1`・`cronstrue@3.27.0`(cron 式の人間可読説明)が使われる。

[事実] dashboard は `lib/workers/repository/dependency-dashboard.ts` とその検証(`dependency-dashboard.spec.ts`)、および `__fixtures__/dependency-dashboard-with-10-PR.txt` 等のフィクスチャで構成される。ダッシュボードは Issue をヘッドレス UI として使い、PR 一覧・保留中・クローズ済みの表示と、利用者がコメントで操作(チェックボックス再実行等)する方式。

[事実] その他の横断機能として `lib/workers/repository/errors-warnings.ts`(エラー/警告の issue 化)、`reconfigure/`(コメントによる再設定)、`config-migration/`(設定のバージョン移行)、`finalize/repository-statistics.ts`(統計)がある。

### 4. execution モデル

[事実] 実行は 2 層。`lib/workers/global/index.ts` の `start()` がグローバル段階、`lib/workers/repository/index.ts` の `renovateRepository()` がリポジトリ段階。

[事実] グローバル段階の順序(`start()` 内):

1. `getGlobalConfig()` — env + argv から設定を解析
2. `globalInitialize(config)` — サブモジュール初期化(platform logger 等)
3. `validatePresets(config)` — プリセット解決の事前検証
4. `validateConfigSecretsAndVariables(config)` — 失敗したら例外で中断
5. `checkEnv()` — Node バージョンが `pkg.engines.node` を満たすか検証
6. `autodiscoverRepositories(config)` — platform から repo 一覧を取得
7. repo を 1 件ずち直列に `repositoryWorker.renovateRepository(repoConfig)` へ投入(コメントに "Iterate through repositories sequentially" と明記)
8. `finalizeReport()` / `exportStats(config)`

[事実] リポジティ単位では hostRules・キュー・スロットルを毎回再初期化する(引用):

```ts
hostRules.clear();
for (const rule of repoConfig.hostRules) {
  // the self-hosted admin's own rules: `trusted`, ...
  hostRules.add(rule, { trusted: true });
}
```

```ts
// host rules can change concurrency
queue.clear();
throttle.clear();
```

[事実] 並列度制御は `lib/util/http/queue.ts`・`lib/util/http/throttle.ts` に集約され、依存は `p-queue@9.3.3`・`p-all@5.0.1`・`p-map@7.0.8`・`p-throttle@8.1.1`・`async-mutex@0.5.0`・`lru-cache@11.5.3`。

[事実] リポジトリ内の依存処理パイプラインは `lib/workers/repository/process/lookup/index.ts` の `lookupUpdates()` が中核で、段階は以下のとおり。

1. `config.versioning ??= getDefaultVersioning(config.datasource)` と versioning 解決
2. `isGetPkgReleasesConfig(config)` による入力検証、`getDatasourceFor(config.datasource)` による datasource 実在有無確認
3. `getRawPkgReleases(config)` でリリース一覧取得
4. `calculateMostRecentTimestamp` / `calculateAbandonment` / `applyDatasourceFilters`
5. `versioningApi.isVersion()` でバージョン形以外を除去
6. `applyPackageRules` の再適用(`source-url` ステージ)
7. `followTag` 対応
8. `resolveRangeStrategy(config)` で rangeStrategy 決定
9. `resolveCurrentVersion(...)` で currentVersion 解決
10. `filterVersions(...)` → `applyVulnerabilityFixFilter(...)` → `groupReleasesIntoBuckets(...)` → `filterInternalChecks(...)`
11. `generateUpdate(...)` で update オブジェクト生成
12. `stripNoopUpdates(...)` で no-op を除去、downgrade を検出してスキップ

[事実] `matchVersionCompatibility()` / `restoreVersionCompatibility()`(同 `process/lookup/version-compatibility.ts`)により、更新前後の互換性サフィックスを退避・復元する。

[事実] 並列処理の実態: リポジトリ総当たりは直列、リポジトリ内部では `p-map` 等で依存を並列に引く。ワーカープール(プロセス単位のプール)は OSS CLI には存在せず、node の単一プロセス内キュー + HTTP キューによる制御。

[事実] キャッシュ層は `lib/workers/repository/cache.ts`, `init/cache.ts`, `extract-fingerprint-config.ts`, `pr/pr-cache.ts`, `onboarding/branch/onboarding-branch-cache.ts`, `reconfigure/reconfigure-cache.ts` に分散し、`lib/util/cache/package/`(`index.ts`, `key.ts`, `types.ts`)と `lib/util/cache/memory/` が共通基盤。`cacache@20.0.4` がディスク側、`@redis/client@6.3.0` が分散キャッシュ用。

[事実] 44.149.2 の修正 2 件がまさにこのキャッシュ層に対するもの(`build all cache keys with a shared helper`, `cache the digest per ref`)で、キャッシュキー設計が現在も改修中のホットスポットであることがわかる。

### 5. リバースエンジニアリング: manager の正規表現ベース抽出

#### 5.1 ファイルマッチから抽出まで

[事実] `lib/workers/repository/extract/` の構成は `index.ts`(総括), `manager-files.ts`(manager ごとのファイル抽出), `file-match.ts`(パターンマッチ), `supersedes.ts`(後継 manager 定義), `extract-fingerprint-config.ts`, `vulnerability-alerts.ts`, `types.ts`。

[事実] `manager-files.ts` の `getManagerPackageFiles()` は enabled 判定 → fileList 判定 → `extractAllPackageFiles` を持つかで分岐、という流れ(要約)。ファイルの内容は `readLocalFile(packageFile, 'utf8')` で読み、`extractPackageFile(manager, content, packageFile, config)` に渡す。結果は `massageDepNames()` で正規化される。

[事実] `massageDepNames()` と `normalizeDepNames()` の意図は docstring に明記されている(短い引用):

> "Managers may set only `depName`, only `packageName`, or both. This trims `depName` and copies whichever name is missing from the other one, so that everything downstream of extraction can rely on both fields being set."

[解釈] すなわち抽出段階の出力契約は `depName` と `packageName` の両方が必ず埋まること。後段(lookup・update)はこの不変条件に依存できる。

#### 5.2 組み込み manager の正規表現抽出の典型

[事実] `PackageDependency`(`lib/modules/manager/types.ts`)は正規表現抽出の出力スキーマで、主要フィールドは以下のとおり。

| フィールド | 意味 |
|---|---|
| `depName` | 表示名・突合キー |
| `packageName` | 比較用パッケージ名 |
| `currentValue` | 現在の範囲/値(例 `^1.2.3`) |
| `currentRawValue` | 生の値 |
| `currentDigest` | ダイジェスト固定の場合 |
| `currentVersion` / `lockedVersion` / `fixedVersion` | バージョン派生値 |
| `datasource` | 解決先 |
| `registryUrls` | レジストリ |
| `versioning` | 使用する versioning 種別 |
| `rangeStrategy` | 範囲更新戦略 |
| `replaceString` | 書換え対象文字列 |
| `autoReplaceStringTemplate` | 自動書換えテンプレート |
| `extractVersion` | datasource から取得した versioning 用の値 |
| `skipReason` / `skipStage` | スキップ理由 |
| `warnings` | 検証メッセージ |
| `commitMessageTopic`, `prettyDepType`, `indentation`, `lineNumber` | 表示・書換え制御 |

[事実] 正規表現マネージャの抽出戦略は 3 種。`lib/modules/manager/custom/regex/index.ts` から(短い引用):

```ts
switch (config.matchStringsStrategy) {
  default:
  case 'any':
    deps = handleAny(config as RegexManagerConfig, packageFileInfo);
    break;
  case 'combination':
    deps = handleCombination(config as RegexManagerConfig, packageFileInfo);
    break;
  case 'recursive':
    deps = handleRecursive(config as RegexManagerConfig, packageFileInfo);
    break;
}
```

[事実] `custom/regex/types.ts` の `RegexManagerConfig` はテンプレート群を持つ:

```ts
export interface RegexManagerConfig extends RegexManagerTemplates {
  matchStrings: string[];
  matchStringsStrategy?: MatchStringsStrategy;
  autoReplaceStringTemplate?: string;
}
```

`RegexManagerTemplates` は `depNameTemplate`, `packageNameTemplate`, `datasourceTemplate`, `versioningTemplate`, `depTypeTemplate`, `currentValueTemplate`, `currentDigestTemplate`, `extractVersionTemplate`, `registryUrlTemplate`。`ExtractionTemplate` は `{ groups, replaceString }` で、正規表現の名前付きグループをテンプレート変数として扱う。

[解釈] 組み込み manager もこの構造の特殊形と見なせる。npm は `npm/range.ts`, nuget は `nuget/range.ts`, poetry は `poetry/patterns.ts`, ruby は `ruby/strategies/{bump,replace,widen}.ts` という形で範囲・書換え戦略を分離している。つまり「ファイル内容 → PackageDependency」は manager ごとの正規表現/パーサ、「PackageDependency → 新ファイル内容」は strategy モジュール、という 2 方向の変換として実装されている。

#### 5.3 versioning タイプと range 解決

[事実] versioning モジュールの登録は `lib/modules/versioning/api.ts` の `api.set(<id>, <api>)` が 55 件。id の一覧(抜粋・確認できたもの):

`apk`, `aws-eks-addon`, `aws-machine-image`, `azure-rest-api`, `bazel-module`, `cargo`, `composer`, `conan`, `conda`, `deb`, `debian`, `deno`, `devbox`, `docker`, `elm`, `exact`, `git`, `github-actions`, `glasskube`, `go-mod-directive`, `gomod`, `gradle`, `hashicorp`, `helm`, `hermit`, `hex`, `ivy`, `kubernetes-api`, `lambda-node`, `loose`, `maven`, `nixpkgs`, `node`, `npm`, `nuget`, `paket`, `pep440`, `perl`, `poetry`, `pvp`, `python`, `redhat`, `regex`, `rez`, `rpm`, `ruby`, `rust-release-channel`, `same-major`, `semver`, `semver-coerced`, `semver-partial`, `swift`, `ubuntu`, `unity3d`, `unity3d-packages`

[事実] versioning のインターフェースは `lib/modules/versioning/types.ts` の `VersioningApi`。検証系・比較系・導出系は以下のとおり。

| 分類 | メソッド |
|---|---|
| 検証 | `isValid(input)`, `isVersion(input)`, `isSingleVersion(input)`, `isStable(version)`, `isCompatible(version, current)`, `isBreaking?(current, version)` |
| 分解 | `getMajor/Minor/Patch(version)` |
| 比較 | `equals(version, other)`, `isGreaterThan(version, other)`, `isLessThanRange?(version, range)`, `sortVersions(a, b)`, `matches(version, range)` |
| 範囲解決 | `getSatisfyingVersion(versions, range)`, `minSatisfyingVersion(versions, range)`, `subset?(sub, super)`, `intersects?(sub, super)` |
| 値導出 | `getNewValue(newValueConfig)`, `getPinnedValue?(newVersion)`, `valueToVersion?(version)` |
| 同一性 | `isSame?(type, a, b)`, `allowUnstableMajorUpgrades?` |

[事実] `getNewValue()` への入力は `NewValueConfig`(短い引用):

```ts
export interface NewValueConfig {
  currentValue: string;
  rangeStrategy: RangeStrategy;
  currentVersion?: string;
  newVersion: string;
  isReplacement?: boolean;
  allVersions?: Set<string>;
}
```

[事実] 関連型として `GenericVersion { release: number[]; prerelease?: string; suffix?: string }`、`VersionParser`、`VersionComparator`、`RangeComparator { operator, version }`(AND 結合)、`DistroSchedule` / `DistroInfoRecord`(ubuntu/debian の EOL 日計算用)がある。

[解釈] range 解決は「現在値が range か version かを `isValid`/`isVersion` で判定 → range なら `matches`/`getSatisfyingVersion` で充足候補を抽出 → `rangeStrategy` に応じて `getNewValue` で新しい範囲文字列を合成」という流れ。§6 でその戦略の意味論を見る。

### 6. replace / rangeStrategy の意味論

[事実] 戦略の分岐は `lib/workers/repository/process/lookup/range-strategy.ts`(全文がほぼ以下の 2 段):

```ts
export function resolveRangeStrategy(
  config: LookupUpdateConfig,
): RangeStrategy | null {
  const rangeStrategy = getRangeStrategy(config);

  if (!config.isVulnerabilityAlert) {
    return rangeStrategy;
  }
  ...
}
```

[事実] manager 既定値の解決は `lib/modules/manager/index.ts` の `getRangeStrategy()`:

```ts
if (m.getRangeStrategy) {
  // Use manager's own function if it exists
  const managerRangeStrategy = m.getRangeStrategy(config);
  if (managerRangeStrategy === 'in-range-only') {
    return 'update-lockfile';
  }
  return managerRangeStrategy;
}
if (rangeStrategy === 'auto') {
  if (m.updateLockedDependency) {
    return 'update-lockfile';
  }
  // default to 'replace' for auto
  return 'replace';
}
if (rangeStrategy === 'in-range-only') {
  return 'update-lockfile';
}
```

[事実] `RangeStrategy` の型定義は `lib/types/versioning.ts`(import のみ確認)。`PackageDependency.rangeStrategy?: RangeStrategy` と `RangeConfig.rangeStrategy?: RangeStrategy` で使われる。

[解釈/推測] ソースから読み取れる戦略セットは `auto`, `replace`, `bump`, `widen`, `pin`, `update-lockfile`, `in-range-only`(= `update-lockfile` へのエイリアス)。意味は以下のように整理できる(公式ドキュメントの記述と実装の対応からの推定):

| 戦略 | 意味(推定) |
|---|---|
| `replace` | 範囲全体を新しいピン/範囲で置き換える(`^1.2.3` → `^1.3.0`) |
| `bump` | 範囲の構造は保ち、中のバージョンだけ上げる(`^1.2.3` → `^1.2.4`) |
| `widen` | 現在の範囲を包含する広い範囲にする(重複範囲の削減) |
| `pin` | 完全固定にする(`^1.2.3` → `1.2.3`) |
| `update-lockfile` | マニフェストは触らずロックファイルだけ更新 |
| `in-range-only` | 既存範囲に収まる更新のみ。lockfile 更新に変換 |
| `auto` | manager が `updateLockedDependency` を持てば `update-lockfile`、なければ `replace` |

[事実] `lookup/index.ts` では `inRangeOnlyStrategy = config.rangeStrategy === 'in-range-only'` を保持し、`resolveCurrentVersion(compareValue, config.lockedVersion, versioningApi, rangeStrategy, latestVersion, allVersions)` に渡す。`pin` 戦略時は `getPinnedValue?.(currentVersion) ?? currentVersion` で `updateType: 'pin'` を作り、その後 `rangeStrategy = 'replace'` にフォールバックする(短い引用):

```ts
if (rangeStrategy === 'pin') {
  // Fall back to replace once pinning logic is done
  rangeStrategy = 'replace';
}
```

[事実] 脆弱性アラート経路では `isVulnerabilityAlert` が真のときだけ上書きが乗る。`update-lockfile` で `lockedVersion` が無ければ `bump` に、`currentValue` が無く `lockedVersion` があれば `update-lockfile` になる。

[事実] 依存名の置き換え(rename/replacement)は別系統で、`lookup/index.ts` 末尾の `isReplacementRulesConfigured(config)` / `addReplacementUpdateIfValid(...)` と、`Upgrade.replacementApproach?: 'replace' | 'alias'` が担う。これは versioning の `rangeStrategy` とは別概念で、パッケージ名自体の付け替え。

[事実] ロールバックは `process/lookup/rollback.ts`、`config.rollbackPrs` が有効かつ充足バージョンが無い場合に `getRollbackUpdate(config, allVersions, versioningApi)` を呼ぶ。

### 7. LICENSE(最重要・実物確認済み)

#### 7.1 確認結果

[事実] **ライセンス実物を確認した。** ファイルパスはリポジトリルートの `license`(小文字・拡張子なし、サイズ 34,523 バイト、blob sha `0ad25db4bd1d86c452db3f9602ccdbe172438f52`)。内容は **GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007 の全文**であり、Preamble・TERMS AND CONDITIONS 0〜17 項・「How to Apply These Terms to Your New Programs」まで完全な標準テキスト。

[事実] 冒頭(短い引用):

> "GNU AFFERO GENERAL PUBLIC LICENSE
> Version 3, 19 November 2007"

[事実] `readme.md` のバッジも `https://img.shields.io/badge/license-%20%09AGPL--3.0--only-blue.svg` で、`license` ファイルへのリンクを持つ。

[事実] `package.json` の `"license": "AGPL-3.0-only"`。**`AGPL-3.0-or-later` ではなく `only` である点が重要。** 将来 FSF が AGPL v4 を出しても自動では v4 に移行しない。

[事実] `CODE_OF_CONDUCT.md`(6,601 バイト)と `SECURITY.md`(1,837 バイト)が存在し、脆弱性報告は GitHub Security Advisories または `renovate-disclosure@mend.io`。

[事実] リポジトリ内に「デュアルライセンス」「商用ライセンス」「例外規定(Classpath exception 等)」の記載は `readme.md`・`license`・`package.json` のいずれにも見当たらない。[推測] 商用の Mend Renovate Enterprise / Self-Hosted は**別リポジトリ** `mend/renovate-ce-ee` として提供され、OSS の AGPL コードとは別配布経路になっている(readme が `github.com/mend/renovate-ce-ee` を指すことから)。

#### 7.2 AGPL-3.0 の主要条項と影響

[事実] `license` ファイルの該当箇所(短い引用):

- §2(Basic Permissions): "This License explicitly affirms your unlimited permission to run the unmodified Program."
- §2: "The output from running a covered work is covered by this License only if the output, given its content, constitutes a covered work."
- §5(Conveying Modified Source Versions): "You must license the entire work, as a whole, under this License to anyone who comes into possession of a copy."
- §5(aggregate): "A compilation of a covered work with other separate and independent works ... is called an "aggregate" ... Inclusion of a covered work in an aggregate does not cause this License to apply to the other parts of the aggregate."
- §13(Remote Network Interaction): "if you modify the Program, your modified version must prominently offer all users interacting with it remotely through a computer network (if your version supports such interaction) an opportunity to receive the Corresponding Source of your version by providing access to the Corresponding Source from a network server at no charge"

[解釈] LunaLabs にとっての線引きは以下のように引ける。

| 形態 | AGPL 上の評価 | ソース開示義務 | 備考 |
|---|---|---|---|
| **A. Docker/npm で取得し、CI や cron で自社リポジトリ群だけに実行(無改変)** | §2 の「run the unmodified Program」そのもの。convey でも network interaction でもない | **なし** | 最も安全。出力(PR 差分)は §2 出力条項により covered work ではない |
| **B. 実行時に `renovate.json` や環境変数で設定を渡すだけ** | 無改変実行の範囲。設定はデータ入力 | **なし** | プリセット/カスタム manager を設定ファイルで書くのも「修正」ではない |
| **C. fork/パッチを当てて自社内向けに動かす(外部提供なし)** | §13 は「modify + remotely interact するユーザー」が条件。自社メンバー限定なら §13 の要求する提供先は自社内 | 限定的(自社内) | ただし自社サービスとして**一般/LunaLabs 顧客**に触らせると §13 発動 |
| **D. LunaLabs 製品/サービス本体に組み込み、外部へ提供** | §13 により modified version の Corresponding Source を全リモートユーザーへ無償提供する義務 | **あり(全体)** | 派生物全体が AGPL。or-later ではないので逃げ場がない |
| **E. 別プロセス(subprocess/HTTP)として分離し、IPC で操作** | §5 の aggregate に相当しうる | 自プロセス部分は対象外の可能性 | **法的判断が必要。** 慎重設計しても「単一プログラム」と見なされるリスクは残る |
| **F. コードを読み、設計だけ参考にした別実装を書く** | 派生物ではない | なし | ただし実装コピーは著作権侵害。§8 参照 |

[解釈] A/B/F は実務上安全。C は条件付き。D/E は AGPL 化の代償が大きい。

#### 7.3 LunaLabs にとっての推奨線引き

[推測/提案] LunaLabs 用途(リポジトリ群の依存更新自動化)では **A(そのまま実行)+ 独自 rules engine はクリーンルームリライト** が最適解。理由は以下のとおり。

1. Renovate の価値は「117 種の manager」「82 種の datasource」という網羅性であり、これを内蔵しても網羅性では勝てない。既存実装をそのまま享受するのが最善。
2. 一方で LunaLabs が独自に持ちたいのは「どの依存を、どの条件で、どの粒度で更新するか」という**方策(policy)**であり、これは `packageRules` / `allowedVersions` / `rangeStrategy` / `schedule` / `groupName` のオントロジーで表現される薄い層。
3. その層だけを別実装にすれば、Renovate とは別プロセス(あるいは設定ファイル生成器)として提供でき、§5 の aggregate 解釈に依らずに済む。

[リスク注意] D(内蔵・改変)を選ぶ場合、LunaLabs のクローズドな製品コードと AGPL コードが単一プログラムを形成した時点で、§5 に従い「entire work, as a whole」を AGPL にする必要が生じる。これは LunaLabs のビジネスモデルと根本的に衝突しうる。**法務判断を要する。**

#### 7.4 ライセンス制約の整理(まとめ)

| 論点 | 内容 |
|---|---|
| ライセンス種別 | GNU AGPL-3.0 **only**(v3 固定、or-later ではない) |
| コピーレフト範囲 | 派生物全体("entire work, as a whole", §5) |
| ネットワーク条項 | §13。改変版をネットワーク越しにユーザーへ提供するなら Corresponding Source の無償提供義務 |
| 頒布形態 | `package.json` の `files` は `dist` と `renovate-schema.json` のみ。`dist` バイナリ配布時も §6 に従い Corresponding Source 提示が必要 |
| 帰属表示 | §4/§5 の notice 保持義務。`license` ファイルと `package.json` の license フィールドが該当 |
| 出力の扱い | Renovate が生成した PR 差分・コミットメッセージは §2 の出力条項により covered work ではない |
| 商用例外 | 提供されていない(デュアルライセンス表記なし) |
| 特許 | §11 の特許条項あり(contributor の essential patent claims のライセンス付与) |
| 商標 | "Mend Renovate" / "Renovate" の商標的使用には別配慮が必要(§7(e) 関連、Mend 社のブランド) |

### 8. 保守状況・プロジェクト健全性

[事実] 保守主体は Mend.io(商用サポート)。`readme.md` に "The Renovate project is proudly supported and actively maintained by Mend.io." と明記。

[事実] リリースは日次〜週次で連続。直近タグは `44.149.2` → `44.149.1` → `44.149.0` → … と、セマンティックリリースで自動採番。44.149.2 の published_at は 2026-10-10、author は `github-actions[bot]`。

[事実] `package.json` の contributors は 39 名。GitHub Discussions をユーザー窓口とし、Issue はメンテナのみが起票する運用(「We only want maintainers to open Issues.」)。

[事実] 品質基盤: `codecov.yml`・OpenSSF Scorecard バッジ・CI(`build.yml`)・`SECURITY.md`・`CODE_OF_CONDUCT.md` が揃っている。テストは vitest(`vitest.config.mts`)、静的解析は `oxlint` + `biome` の二重構成、`pnpm` 11・Node 24 という非常に新しいツールチェーンを要求する。

[事実] 自己犬喰い: リポジトリルートに `renovate.json`(5,737 バイト)があり、Renovate 自身が Renovate で更新されている。readme にも `[![Renovate enabled]` バッジ。

[事実] ドキュメントは `docs/usage/` に集約され `mkdocs` で生成。`configuration-options.md` が 213,176 バイト、`self-hosted-configuration.md` が 83,317 バイトと、オプション数の多さがそのまま文档量になっている。設定の JSON Schema も自動生成(`renovate-schema.json`)。

[懸念/推測] ツールチェーンの新しさ(Node ^24.11.0 / pnpm ^11 / TypeScript 7.0.2)は追従コストが高い。LunaLabs 側が Renovate を Docker 公式イメージ(`renovate/renovate`)経由で動かす分には影響が小さいが、ソースからビルドする場合は Node 24 必須。

[懸念/推測] `devDependencies` に `@hyrious/marshal`, `typescript: 7.0.2`, `oxlint` 等を含み、アップストリームの追従速度が速い。`engines.node: ^24.11.0` は Fen に相当する Node なので、社内の Node 18/20 環境からは直接実行できない。

### 9. LunaLabs 用途適性

#### 9.1 適合ポイント(強み)

[事実] 目的との一致度が高い。readme の概要(短い引用):

> "Renovate is an automated dependency update tool. It helps to update dependencies in your code without needing to do it manually."

[事実] 「リポジトリ群の依存更新自動化」に対する具体機能:

| 機能 | 実装箇所 | LunaLabs での使いどころ |
|---|---|---|
| autodiscover | `workers/global/autodiscover.ts` | org 全体を自動スキャン |
| Dependency Dashboard | `workers/repository/dependency-dashboard.ts` | 全 dependency のヒエラルキー可視化 |
| packageRules | `util/package-rules/index.ts` + `lookup` 内 3 度の再適用 | 方策(更新許可/禁止/グループ化)の中枢 |
| grouping / branchPrefix | `workers/repository/updates/branch-name.ts` | PR 粒度の制御 |
| schedule | `update/branch/schedule.ts` | 更新タイミングの制御(営業時間外等) |
| minimumReleaseAge | `lookup/` 各所 + `digest.ts` | 新リリースの落ち着き待ち(サプライチェーン対策) |
| vulnerability alerts | `extract/vulnerability-alerts.ts`, `init/vulnerability.ts`, `process/vulnerabilities.ts`, `lookup/vulnerability.ts` | 脆弱性修正 PR の優先生成 |
| osv-offline | `@renovatebot/osv-offline@3.0.12` | オフライン脆弱性 DB |
| post-upgrade commands | `update/branch/execute-post-upgrade-commands.ts` | 更新後の lint/test 自動実行 |
| config presets | `config/presets/index.ts` | 社内標準設定の共有 |
| inherited config | `workers/repository/init/inherited.ts` | 上位組織設定の継承 |

[事実] `package.json` の依存名から、エコシステム網羅性と並んで以下も読み取れる: `@renovatebot/good-enough-parser`(曖昧性許容パーサ)、`@renovatebot/pep440`(Python 版)、`@renovatebot/ruby-semver`(Ruby 版)、`@renovatebot/pgp`(署名検証)、`@renovatebot/detect-tools`、`graph-data-structure`(依存グラフ/循環検出)、`handlebars`(テンプレート)、`jsonata`(JSON クエリ、custom datasource 用)、`jsonc-weaver`(JSONC コメント保持書換え)、`moo`(字句解析)、`@cdktf/hcl2json`(Terraform/HCL)。

#### 9.2 不適合ポイント(リスク)

[事実] §7 のとおり AGPL-3.0-only。LunaLabs がクローズド製品に組み込む用途には不適合。

[事実] Node 24・pnpm 11 前提。LunaLabs の実機は Raspberry Pi 4 (aarch64) / Ubuntu 24.04 だが、Node はソースビルドか nvm で 24 を用意する必要がある。公式 Docker イメージ(`renovate/renovate`)は arm64 が提供されているので、実機で動かすなら Docker が現実的。

[事実] 実行に必要な権限が大きい。`docs/usage/security-and-permissions.md` に "Forking Renovate" の権限表があり、`Dependabot alerts: read`, `Administration: read`, `Code: read and write`, `Commit statuses: read and write`, `Issues: read and write`, `Pull Requests: read and write` が必要。最小権限の原則と両立させるには dedicated トークン + 専用実行基盤が要る。

[事実] ドキュメント自身が警告する内部者リスク(短い引用):

> "Because such insider attack is an inherent and unavoidable risk, the Renovate project will not issue CVEs (or GHSAs) for such attacks or weaknesses other than in exceptional circumstances."

LunaLabs が管理するリポジトリに悪意ある/侵略された依存が入ると、`postUpgradeTasks` や wrapper 経由で**コード実行**される。これは Renovate 単体の問題ではなく「Renovate を動かす権限でリポジトリ内容が実行される」モデルの問題。

[推測] 実機(Raspberry Pi)で常用するには、更新のたびに毎回フルスキャン + レジストリアクセスが発生するため、ネットワーク帯域と CPU(arm64 上の Node)が律速になる。月次/週次のバッチ実行とし、CI ランナー側に寄せる方が現実的。

### 10. 統合工数(推定)

[推測/提案] 括弧内は作業範囲の想定。

| 統合方式 | 想定工数 | 前提 |
|---|---|---|
| **A. 公式 Docker イメージを cron/CI で実行** | **1〜3 人日** | 面倒なのは token スコープ設計、`renovate.json` の社内プリセット化、社内レジストリの hostRules 設定 |
| **B. CLI をラップした LunaLabs 独自ランナー** | **2〜4 週** | repo 一覧管理、実行キュー、結果の自社ダッシュブートへの集約、secret 管理 |
| **C. 設定ファイル生成器(別プロセス、rules engine のみ自前)** | **4〜8 週** | §11 のクリーンルームリライト範囲次第。policy → `renovate.json` 生成と差分管理 |
| **D. ソースを改変して内蔵** | **2〜3 か月 + 法務** | AGPL §13/§5 のソース開示対応、ビルド(Tag 7・Node 24)、CI 再現、派生物管理。**非推奨** |

[推測] B を選ぶ場合の主要コストは Renovate 自体ではなく、(1) 社内 Git サーバーへの platform アダプタが存在するか、(2) プライベートレジストリの認証情報管理、(3) 実行結果の集計表示。platform は 11 種だが `local` を含むのみで、自前 Git サーバー(Gitea/Forgejo)は対応済みなので選択肢になる。

### 11. 代替案との比較

[事実] `docs/usage/bot-comparison.md`(15,670 バイト)に Renovate 対 Dependabot の公式比較が存在する。

| 観点 | Renovate | GitHub Dependabot | 自前ルールエンジン |
|---|---|---|---|
| 対応エコシステム | manager 117 / datasource 82 | GitHub が対応する範囲(限定) | 自社で必要な分だけ |
| カスタム manager | `customManagers`(regex/jsonata)で設定ファイルのみで追加可 | 不可(追加には upstream 改変) | 自由 |
| 設定の豊富さ | 213KB の options 定義 | 少ない | 自社最適化できる |
| ライセンス | **AGPL-3.0-only** | GitHub サービス利用規約(コード提供なし) | 完全自由 |
| 実行基盤 | 自分で用意(Docker/CI/CLI) | GitHub Insights(ホスト) | 自分で用意 |
| プライベートレジストリ | hostRules で包括対応 | 認証情報の設定が必要 | 自由 |
| Dependency Dashboard | Issue ベース | なし(Dependabot は PR のみ) | 自作 |
| グルーピング・scheduling・minimumReleaseAge | 全て標準 | 一部 | 自作 |
| 学習/保守コスト | 高い(オプション過多) | 低い | 中程度 |

[推測/提案] 判断基準は「エコシステム網羅性が要るか」の一点。LunaLabs がモノレポ+多言語(README の keywords から npm/pnpm/python/docker/go/java/ruby/php 等が想定される)なら Renovate 一択。逆に限定された 1〜2 エコシステム + 単純なバージョン更新なら Dependabot か自前に分がある。

[推測/提案] **推奨構成: A(公式イメージ実行) + C(設定生成のみ自前)** のハイブリッド。Renovate の実行・抽出・PR 生成は享受し、LunaLabs 独自の「更新方策」だけを別リポジトリのクリーンルーム実装で表現して `renovate.json` を生成・配布する。

### 12. 既知の脆弱性パターン

[事実] GitHub Security Advisories API(`/repos/renovatebot/renovate/security-advisories`)から 2026-10-10 時点で **25 件以上**の published advisory を確認。以下、LunaLabs にとって重要な分類。

#### 12-1. 総括

[事実] published advisory の severity 分布(確認できた範囲): critical 1 件・high 10 件・medium 多数。深刻度 critical は `allowedEnv` の bypass。

#### 12-2. **config 注入(最重要)**

[事実] 3 件が「共有プリセットによる許可リストバイパス」という同一パターン。

| GHSA | severity | summary |
|---|---|---|
| `GHSA-6873-xr44-22vm` | **critical** | Environment variable allowlist (`allowedEnv`) could be bypassed by using a shared preset |
| `GHSA-6j6f-fh7w-vvjr` | high | HTTP header allowlist (`allowedHeaders`) could be bypassed by using a shared preset |
| `GHSA-8rqp-w6vc-pf27` | high | Server-Side Request Forgery via HTTP preset URLs in `extends` array or `customDatasources` |

[解釈] これは「repo ファイルからの config 注入」の核心。Renovate は repo 内の `renovate.json` 等を読んで設定にする設計であり(§3.2 の `init/config.ts`)、かつ `extends` で外部/共有プリセットを読み込める。この 2 つが組み合わさると、repo を書ける攻撃者が `allowedEnv`/`allowedHeaders` を間接的に緩め、secret 漏えいや SSRF に至りうる。

[事実] `config/parse/__fixtures__/` に `config.js`・`config.mjs`・`config.cjs`・`config.ts`・`config-async-function.js`・`config-function-promise.js`・`config-ref-error.js-invalid` 等が並び、**repo 内で JS/TS ファイルとして設定を書ける**。これは関数・Promise を返せるという点で強い。

[事実] `lib/config/secrets.ts`(2,630 バイト)と `lib/config/validation.ts`(58,361 バイト)・`lib/config/validation.spec.ts`(119,712 バイト)が防御側。`lib/workers/global/index.ts` は起動時に `validateConfigSecretsAndVariables(config)` を呼び、失敗時は例外で中断する(短い引用):

```ts
// validate secrets and variables. Will throw and abort if invalid
validateConfigSecretsAndVariables(config);
```

[事実] `init/filter-allowed-env.ts` が許可された環境変数のみを子プロセスへ通す仕組み。

[リスク/推測] LunaLabs での対策: (a) `allowedEnv`/`allowedHeaders` を明示的に空または必要最小限に絞る、(b) `extends` を社内管理のプリセットのみに制限する(`config/presets/` 下で管理)、(c) 信頼できない repo は別の Renovate インスタンス(権限を分離)で動かす、(d) `internalHostAccess` / `endpoint` を制限する。

#### 12-3. コマンドインジェクション(repo ファイルの値をシェルに流す系)

[事実] 多数の advisory がこのパターン。値は repo 内ファイルから抽出される。

| GHSA | severity | 対象 manager | 内容 |
|---|---|---|---|
| `GHSA-mpf8-qxrw-gq3w` | high | `manager/gomod` | Command injection via unescaped `depName` in import-path update command |
| `GHSA-7chm-46wx-888m` | high | `manager/gradle-wrapper` | Command injection via unescaped `distributionUrl` |
| `GHSA-v85g-rq5w-c46q` | high | `manager/mix` | Command injection via unescaped `organization` |
| `GHSA-f2v7-35mm-3hx7` | high | `manager/maven-wrapper` | Command injection via unescaped `distributionType` |
| `GHSA-pfq2-hh62-7m96` | medium | gradle wrapper | Arbitrary command injection via malicious `distributionUrl` |
| `GHSA-xv56-3wq5-9997` | medium | kustomize | Arbitrary command injection via malicious helm repository |
| `GHSA-fr4j-65pv-gjjj` | medium | npm | Arbitrary command injection via **malicious Renovate configuration** |
| `GHSA-36j9-mx87-2cff` | medium | hermit | Arbitrary command injection via maliciously named dependencies |
| `GHSA-3f44-xw83-3pmg` | medium | helmv3 | Arbitrary command injection via malicious Chart.yaml file |
| `GHSA-xjr7-3c3g-m763` | medium | gleam | Arbitrary command injection via malicious gleam.toml file |
| `GHSA-rqgv-292v-5qgr` | medium | helmv3 | Arbitrary command injection via `registryAliases` |
| `GHSA-5vjq-5jmg-39xq` | medium | bazel-module / bazelisk | RCE during `lockFileMaintenance` |

[解釈] `GHSA-fr4j-65pv-gjjj` は「npm manager + malicious Renovate configuration」であり、12-2 の config 注入と同根。`distributionUrl` は `gradle-wrapper` が repo の `gradle/wrapper/gradle-wrapper.properties` から読む値で、書ける者はシェルメタ文字を注入できる。**LunaLabs での懸念は、管理対象 repo の contributor が Adventure できる点。**

[事実] 対応する防御コードは `lib/util/exec/index.ts`(util/exec 配下)のサニタイズ系と `lib/util/regex.ts` にある。`util/exec/types.ts` に `ConstraintName` / `AdditionalConstraintName` の型があり、`lib/modules/manager/types.ts` の `UpdateArtifactsConfig extends ToolConstraintsConfig` で「ユーザー設定 > 抽出された制約」の順序を強制している(短い引用):

> "Managers must not read these properties directly (enforced by the `renovate/prefer-resolve-tool-constraint` lint rule), so that user config, a value derived from the updated files and the extracted constraints are always applied in the same order."

[事実] さらに `lib/workers/repository/update/branch/execute-post-upgrade-commands.ts` が post-upgrade コマンドの実行者。

#### 12-4. クレデンシャル/ログ漏えい

[事実] `Link` ヘッダーによる認証情報の持ち出しが 4 件。悪意あるサーバー/レジストリが `Link` ヘッダーで認証済み URL を事前読み込みさせ、認証情報が流出する。

| GHSA | severity | 対象 |
|---|---|---|
| `GHSA-9hmg-9h89-jhmx` | high | Malicious GitLab servers → malicious `Link` header → credential exfiltration |
| `GHSA-w57v-h33h-835c` | high | Malicious GitHub servers → 同 |
| `GHSA-rh7w-ccch-gh49` | high | Malicious NuGet registries → 同 |
| `GHSA-v73q-hvqx-hxwx` | high | Malicious Docker registries → 同 |

[事実] その他: `GHSA-4hmw-qw74-vrhm`(high, "TLS private keys were previously not sanitised in logs")、`GHSA-36rh-ggpr-j3gj`(medium, "Azure DevOps token leakage in logs")。

[事実] 漏えい対策の実装は `lib/util/sanitize.ts` の `addSecretForSanitizing()`。`lib/workers/global/index.ts` が起動時に `AWS_SECRET_ACCESS_KEY`・`AWS_SESSION_TOKEN`・`COREPACK_NPM_TOKEN`・`COREPACK_NPM_PASSWORD` を登録する(短い引用):

```ts
if (isNonEmptyStringAndNotWhitespace(env.AWS_SECRET_ACCESS_KEY)) {
  addSecretForSanitizing(env.AWS_SECRET_ACCESS_KEY, 'global');
}
```

#### 12-5. サンドボックス/権限の逃げ

[事実] `GHSA-8wc6-vgrq-x6cf`(medium, "Child processes spawned by Renovate incorrectly have full access to environment variables")、`GHSA-v7x3-7hw7-pcjg`(high, "Go Modules Vulnerability Disclosure")、`GHSA-2frq-pm48-6j4h`(medium, "A user's request to rebase a PR can bypass strict `minimumReleaseAge` internal checks")、`GHSA-g4qr-hw2h-687r`(medium, "Digest updates can bypass strict `minimumReleaseAge` internal checks")。

[解釈] 後半 2 件は `minimumReleaseAge`(サプライチェーン対策の「新しすぎる版は待つ」)が digest 経路・rebase 経路で迂回できるというもの。LunaLabs が `minimumReleaseAge` を設定しても digest 固定の依存では抜けられる点に注意。

#### 12-6. ReDoS(正規表現 DoS)

[事実] Renovate は ReDoS に対して `re2` を optionalDependencies に入れ、実行時にネイティブ RE2 を優先し利用不可なら JS `RegExp` にフォールバックする設計。`lib/util/regex.ts` がその選択ロジック(短い引用):

```ts
try {
  const RE2 = re2();
  // Test if native is working
  new RE2('.*').exec('test');
  RegEx = RE2;
  status = { type: 'available' };
} catch (err) {
  status = { type: 'unavailable', err };
}
```

[事実] `lib/workers/global/index.ts` の `start()` 冒頭がエンジン状態をログに出す(短い引用):

```ts
if (regexEngineStatus.type === 'available') {
  logger.debug('Using RE2 regex engine');
} else if (regexEngineStatus.type === 'unavailable') {
  logger.warn({ err: regexEngineStatus.err }, 'RE2 not usable, falling back to RegExp');
}
```

[事実] `RENOVATE_X_IGNORE_RE2` で RE2 を意図的に無効化できる。`regEx()` はパターン + フラグをキーにした `Map` キャッシュを持ち(`g` フラグ時はキャッシュしない)、さらに不正パターンは `CONFIG_VALIDATION` エラーとして `validationMessage` / `validationSource` を付けて投げる。

[リスク/推測] LunaLabs で **必ず `re2` を有効にした環境(Docker 公式イメージ等)を使う**こと。ネイティブモジュールが入らないと JS RegExp に戻り、custom manager の `matchStrings` や巨大な lockfile/ログに対する ReDoS 耐性が落ちる。`RENOVATE_X_IGNORE_RE2` は設定しない。

[事実] ReDoS に関連し、`lib/modules/versioning/` に `regex` versioning があり、`PackageDependency` 側では `matchStringsStrategy` を持つ。正規表現は Renovate の中心的な拡張メカニズムなので、ここは継続的な攻撃面。

#### 12-7. 依存数

[事実] 直接の `dependencies` 124 件 + `optionalDependencies` 2 件 + `devDependencies` 76 件、lockfile は `pnpm-lock.yaml` 374,776 バイト + `uv.lock` 132,106 バイト。これは Renovate 自身が毎日 Renovate で更新している(犬喰い)ためfreshness は高いが、サプライチェーン全体の影響範囲は大きい。

[推測] LunaLabs が Docker 公式イメージを pinned digest で引くようにしていれば、実害は限定的。ただし `latest` や minor 追従にすると、1 日で数十件の依存更新を取り込む運用になる。

### 13. クリーンルームリライト可能モジュールの提案

#### 13.1 提案モジュール: `dependency-update rules engine`(サブセット)

[提案] **名前**: `luna-update-rules`(仮)
[提案] **目的**: リポジトリ群に対して「どの依存を、いつ、どの粒度で更新するか」の方策を宣言的に記述・評価する薄いエンジン。Renovate の `packageRules` + `allowedVersions` + `rangeStrategy` + `schedule` + グルーピングのサブセットを、**Renovate とは独立したプロセス**として実装する。

[提案] **なぜ AGPL 安全か**(重要):
- 対象は Renovate ではなく **LunaLabs の独自リポジトリ群** 。リポジトリに対する入力は自分たちの `policy.yaml` であり、Renovate 由来コードを含まない。
- Renovate に対する出力は **データ(JSON/YAML)** だけ。生成した `renovate.json` は AGPL プログラムの派生物ではなく、設定データである(§7.2 の B 行に対応)。
- **AGPL-3.0 コードを一切コピーしない。** 影響を受けるのは概念(用語・設定キー名)だけであり、用語・スキーマは著作権保護の対象外(アイデア/手順の領域)。ただし 13.4 の注意を厳守。
- 実行時は §5 の "aggregate" に該当しうる別プロセス。万一これが争われても、rules engine 側は独立著作物なので §5 の派生物義務は及ばない。

#### 13.2 スコープ(イン/アウト)

[提案] **IN(やること)**:

| 領域 | 内容 |
|---|---|
| 依存スキャン | 対象 repo の manifest を読み、依存一覧と「現在値」を抽出。ただし抽出器は**自前で薄く書く**(後述) |
| バージョン照合 | semver 範囲のマッチング(`^`, `~`, `>=`, `<`, 正確一致、`*`)と「latest は何か」の判定 |
| 方策評価 | `rules.yaml` を読み、各依存に対して (a) 更新を許可するか (b) `rangeStrategy` をどうするか (c) どの group に入れるか (d) schedule 判定 (e) `allowedVersions` でバージョンを制限するか を決定 |
| 計画生成 | 「更新計画(JSON)」を出力。実行は Renovate CLI(別プロセス)へ委譲 |
| 監査ログ | どの rule がどの依存にマッチし、なぜその決定になったかの説明可能性トレース |
| dry-run と diff | 2 回の実行結果を比較し、方策変更が及ぼす影響を事前表示 |

[提案] **OUT(やらないこと、Renovate に任せる)**:
- PR/ブランチの作成、git 操作、platform API アクセス
- 117 種 manager のファイル解釈、82 種 datasource への問い合わせ
- ロックファイル再生成、post-upgrade コマンド実行
- changelog 取得、PR 本文のレンダリング

#### 13.3 予想アーキテクチャ

[提案] 単一バイナリ/CLI で、以下 4 層。

```
luna-update-rules/
  policy/            # 方策のスキーマとパーサ
    schema.ts        # rule の型定義(TS で閉じた型)
    loader.ts        # YAML/JSON -> Rule[]
  core/
    matcher.ts       # 依存と rule のマッチング(glob/regex/セマンティック述語)
    resolver.ts      # マッチした rule を優先順位で畳み込む -> Decision
    decision.ts      # Decision 型: allow / block / strategy / group / schedule / versionCap
  versioning/        # サブセットのみ
    semver.ts        # ^ ~ 範囲の parse, satisfies, maxSatisfying, bump
    legacy.ts        # ワイルドカード・`*`・`latest` の扱い
  emit/
    renovate.ts      # Decision[] -> renovate.json スニペット(または CLI 引数)
    report.ts        # 人間向けレポート + audit トレース
```

[提案] **マッチング述語のサブセット**(Renovate の語彙を借りるが実装は自前):
`depName`, `depType`(`dependencies`/`devDependencies`/`optional` 等), `manager`, `datasource`, `updateType`(`major`/`minor`/`patch`/`pin`/`digest`/`rollback`), `currentValue`(範囲), `currentVersion`, `newVersion`, `isVulnerabilityAlert`, `baseBranch`, `repository`。

[提案] **Decision の合成則**: rule は配列順に評価し、後勝ちで上書き。ただし `enabled: false` は sticky(いったん不許可にしたら後続で復活できない)。これは Renovate の「packageRules は配列順で後が優先」という観察可能な挙動と同じ仕様にすることで、運用者が持っている Renovate の直感をそのまま移殖できる。

#### 13.4 クリーンルーム適合のための注意事項(厳守)

[提案/必須] 以下を遵守すれば、著作権侵害リスクを大幅に下げられる。

1. **Renovate のソースを「参考実装」として読まない。** 読んでよいのは **公開ドキュメント(`docs/usage/`)** と **JSON Schema(`renovate-schema.json`)** と **ライセンス条文**のみ。ソースの `lib/` は読まない。
   - 本レポートは解析時にソースを参照したが、これは競合解析・脆弱性評価の目的であり、リライトの入力として使ってはならない。リライト時は docs + schema からのみ仕様を引くこと。
2. **設定キー名・用語はそのまま使う。** `rangeStrategy`, `packageRules`, `allowedVersions`, `groupName`, `matchPackageNames` 等の名前は機能的記述子であり、商標・著作権の問題は生じにくい(API/スキーマ互換の慣行)。ただし "Renovate" という名称は使わない(§7.4 商標の行)。
3. **アルゴリズムは自分で書く。** semver の satisfies/maxSatisfying/bump は決まった数学であり、既存の OSS(例: 独自実装か `node-semver` 等の ISC/MIT 実装)を使うか自前で書く。Renovate の `lib/modules/versioning/semver/` のコードは絶対に写さない。
4. **テストフィクスチャを持ち込まない。** Renovate の `__fixtures__/` は大量の実データだが、これはライセンス継承の対象になりうるので使わない。
5. **出力形式の互換は作る。** 生成する `renovate.json` は Renovate が読める必要がある。これは「スキーマへの適合」であって派生物ではない。
6. **第三者監査可能性を残す。** 「docs と schema のみを入力にした」ことを README/DESIGN に明文化し、将来の監査に備える。

#### 13.5 別案: もっと薄いサブセット

[提案] 工数をさらに抑えるなら、**「manifest → 更新計画 JSON」だけを吐くモジュール**に絞る。Renovate への食わせ方は `renovate-config-validator` で検証し、実行は Renovate CLI。方策は LunaLabs の `policy.yaml` で一元管理し、CI で生成 → Renovate に渡す。想定 1〜2 週。

[提案] あるいは `customManagers`(regex)と `packageRules` を Renovate の設定ファイルの中でだけ書く方式にして、**コードを 1 行も書かない**選択も valid。これは 13.1 の "A/B" に相当し、AGPL リスクゼロ。LunaLabs の方策が Renovate の語彙で表現しきれるなら、これが最も安い。

#### 13.6 ライセンス制約の再確認(本提案に関して)

[提案] 上の提案モジュールは **AGPL の派生物ではない**(Renovate コードを含まないため)。したがって LunaLabs の好きなライセンス(プロプライエタリ含む)で配布できる。ただし以下の落とし穴に注意。

| 落とし穴 | 対処 |
|---|---|
| 間接的に Renovate のコードを混入させる(コピペ、生成物の貼り付け) | 13.4 の 1 と 3 を遵守。コードレビューで Renovate 由来行を弾く |
| "Renovate 互換" を名乗りすぎて商標/混生生表示の問題 | "Renovate" の語は自製品名に使わない。「renovate.json を生成するツール」という事実説明は可 |
| 生成した設定で Renovate を起動するラッパを同梱し、単一プログラムと見なされる | 別プロセス・別コンテナ・明確な IPC 境界を維持。ラッパは "aggregate" として独立させる |
| Renovate を改変した fork を同梱する | これをすると fork 全体が AGPL §13 の対象。**やらない** |

---

## 評価

※ 本節は §1〜§13 の解析結果に対する評価。判断の前提となる LICENSE は**ルート `license` ファイルの実物を直接読んで確定**している。

### 14.1 LICENSE(実物確認を最重視した確定評価)

[確定] ライセンスは **GNU AGPL-3.0 only**。ルートの `license` ファイル(小文字・拡張子なし)の実物を読み、GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007 の全文(Preamble、TERMS AND CONDITIONS 0〜17 項、「How to Apply These Terms to Your New Programs」まで)であることを確認した。`package.json` の `"license": "AGPL-3.0-only"` と一致する。

[確定] **`only` であり `or-later` ではない。** したがって FSF が将来 AGPL v4 を出しても自動追従はしない。規約上は v3 固定で扱う。

[確定] デュアルライセンス・商用例外・classpath exception の記載は `license`・`package.json`・`readme.md` のいずれにも存在しない。商用の Mend Renovate は別経路(EE リポジトリ / クラウド App)で提供される。

[確定] 本レポートの完結時にもう一度実物を引き直し、該当条文(§2・§5(c)・§5 aggregate・§6・§13)を原文で照合した。引用は §7.2 のとおり。

### 14.2 派生・同一プロセス提供の影響

[解釈] AGPL のコピーレフトは「派生物全体」に及ぶ。根拠は §5(c) の "You must license the entire work, as a whole, under this License to anyone who comes into possession of a copy."(原文照合済み)。

| 行為 | 結果 |
|---|---|
| Renovate を import / link して同一プログラムに組み込む | 結合したプログラム全体が AGPL 化("entire work, as a whole") |
| 別プロセス(subprocess・別コンテナ・IPC)として分離 | §5 の "aggregate"(「not combined with it such as to form a larger program」)に該当しうる。ただし "intimate data communication" と見なされれば別判断。**法的判断が必要** |
| fork して自社向けに改変 | fork は派生物。外部へ conveying するなら §5 の条件(a)〜(d) と §6 の Corresponding Source 提示が必要 |

[解釈] LunaLabs のクローズド製品に組み込む選択(§7.2 の D)は、製品コードと AGPL コードが単一プログラムを形成した時点で製品側の開示義務が生じる。ビジネスモデルと衝突しうるため、現時点では**採用しない**ことを推奨する。

### 14.3 ネットワーク提供の伝播条件(§13)

[確定] §13 の発動条件は **「Program を modify した」+「その modified version がリモートのユーザーとネットワーク越しに対話する」** の両方。原文(実物照合済み):

> "if you modify the Program, your modified version must prominently offer all users interacting with it remotely through a computer network (if your version supports such interaction) an opportunity to receive the Corresponding Source of your version by providing access to the Corresponding Source from a network server at no charge, through some standard or customary means of facilitating copying of software."

[確定] 以下では §13 は発動しない:

- **無改変で実行するだけ**(§2: "This License explicitly affirms your unlimited permission to run the unmodified Program.")
- 出力(PR 差分・コミットメッセージ)は §2 の出力条項により covered work ではない("The output from running a covered work is covered by this License only if the output, given its content, constitutes a covered work.")
- "Mere interaction with a user through a computer network, with no transfer of a copy, is not conveying."(§0 定義) → 呼び出しだけでは convey ではない

[解釈] Renovate を自社 CI/cron から触るだけの形態では、§13 の前提となる「リモートのユーザーとの対話」は発生しない(対話型 UI を公開しないため)。一方、改変版をサービスとして顧客へ公開した瞬間に §13 が発動する。**無改変 + 非公開実行が AGPL リスクを最小化する唯一の運用**。

### 14.4 保守状況・プロジェクト健全性

[確定/高] Mend.io が保守。readme に "The Renovate project is proudly supported and actively maintained by Mend.io."(実物確認)。docs によれば Mend 社は ISO 27001 / SOC2 認証を持つが、**OSS プロジェクト自体は "not certified"** と明記される。

[確定/高] リリースは日次〜週次の連続採番(`44.149.2` = 2026-10-10T11:08:35Z)。`package.json` の version は `0.0.0-semantic-release` で、バージョンはタグから付与される。自己犬喰い(ルート `renovate.json`)。

[確定/高] 品質基盤: codecov・OpenSSF Scorecard・build.yml・SECURITY.md・CODE_OF_CONDUCT.md・vitest + oxlint + biome + prettier + markdownlint + ls-lint の多重 lint、husky。Issue は maintainer のみ、ユーザーは Discussions。

[懸念/中] 追従コスト: `engines.node: ^24.11.0` / `engines.pnpm: ^11.0.0` / `packageManager: pnpm@11.28.3` / `typescript 7.0.2`。Docker 公式イメージ経由なら隠蔽できるが、ソースビルドや社内 Node 18/20 環境との親和性は低い。

[確定/高] テレメトリ: self-hosted は "does not 'phone home', send telemetry"(docs 実物確認)。例外は Merge Confidence バッジ取得時のみ。LunaLabs のプライバシー観点では好材料。

### 14.5 LunaLabs 用途適性

[解釈] 「リポジトリ群の依存更新自動化」という目的に対する**機能適性は高い**(§9.1)。決め手は manager 117 / datasource 82 の網羅性と、packageRules・grouping・schedule・minimumReleaseAge・Dependency Dashboard・osv-offline の方策表現力。

[解釈] 適性を損なうのは (a) AGPL、(b) Node 24 前提、(c) 必要権限の大きさ(§9.2 の権限表)、(d) insider attack リスク(docs が CVE 非発行を明言するほど構造的)。(c)(d) は**実行形態で制御可能**(専用トークン + 最小権限 + repo の信頼分離 + postUpgradeTasks の厳格管理)だが、(a) は形態以外では解決しない。

### 14.6 「ツールとして実行するだけ」と「内蔵・改変」の線引き

線引きは **「LunaLabs のコードと Renovate のコードが単一プログラムを形成するか」** と **「改変版をネットワーク越しに提供するか」** の 2 軸。

| 軸 | 実行するだけ(無改変) | 内蔵・改変 |
|---|---|---|
| 法的評価 | §2 の明示的許可。義務なし | §5(c) で派生物全体が AGPL。改変 + ネットワーク提供なら §13 で全リモートユーザーへ Corresponding Source を無償提供 |
| LunaLabs の対応 | 公式 Docker/CLI を別プロセスで実行。設定はデータ入力 | 法務判断 + 開示体制 + ビジネスモデルとの整合が必要 |
| 判定 | **採用可** | **非推奨**(§7.3・§14.2) |

[解釈] グレーゾーンは §7.2 の E(IPC 分離)。§5 の aggregate は "not combined with it such as to form a larger program" を要求しており、プロセスを分けただけでは自動的に aggregate にならない。"intimate data communication" と見なされるリスクは残る。**実施するなら法務の正式見解を取る**。

[解釈] 安全側の実務設計:

1. Renovate は公式バイナリ/公式 Docker を**無改変**で動かす
2. LunaLabs 独自コードとは別プロセス・別コンテナにする
3. 連携はファイル/JSON/IPC という「データ」に限定する
4. LunaLabs 側の方策実装は §13 のクリーンルームモジュールに閉じ込める(Renovate コードを含めない)

### 14.7 統合工数

[推測] §10 の見積をそのまま評価に用いる。A(公式イメージ) 1〜3 人日、B(ランナー) 2〜4 週、C(設定生成) 4〜8 週、D(ソース改変・内蔵) 2〜3 か月 + 法務。

[解釈] **推奨は A + C(薄い場合)のハイブリッド**。A で即日価値を出し、C で LunaLabs の方策を独自実装化する。B は repo 群の運用規模次第。D は §14.2 の理由で選ばない。

### 14.8 代替案(Dependabot・自前ルールエンジン)

[解釈] 判断は「エコシステム網羅性が要るか」の一点(§11)。

- Dependabot: GitHub ホストなら利用規約の範囲でコード提供は不要。Dashboard・grouping・minimumReleaseAge 相当が薄く、カスタム manager は不可。GitHub.com 上の少数エコシステムだけを見るなら最安。
- 自前ルールエンジン: 完全自由だが manager/datasource の網羅性を作るコストは大きい。§13 のサブセット(方策評価のみ)なら現実的。
- 結論: **網羅性が必要 → A(そのまま実行)。方策だけ自前 → §13 のクリーンルームモジュール。両方が欲しい → A + C。**

### 14.9 既知の脆弱性パターンの評価(§12 の要旨)

[解釈] §12 で分類した advisory 群の本質は「repo ファイル/config からの注入」に集約される。

| 分類 | 本質 | 主な対策 |
|---|---|---|
| config 注入(§12-2) | `allowedEnv`/`allowedHeaders` の shared preset 経由バイパス(critical 1 件)+ SSRF。repo を書ける者の権限がそのまま Renovate の権限になる | 許可リスト最小化、`extends` を社内プリセット限定、信頼できない repo の別インスタンス分離 |
| コマンドインジェクション(§12-3) | manager が抽出した値をシェルへ渡す系(`distributionUrl`・`organization`・`registryAliases` 等) | バージョン鮮度維持 + repo contributor の管理 |
| クレデンシャル漏えい(§12-4) | 悪意あるサーバーの `Link` ヘッダーで認証情報を持ち出される | 社内ミラー/プロキシ、ホスト制限 |
| ReDoS(§12-6) | JS RegExp フォールバック時に耐性低下 | `re2` 有効の担保(`RENOVATE_X_IGNORE_RE2` は付けない) |
| 依存数(§12-7) | 直接依存 126 件規模 | digest pin 運用で実害を限定 |

[評価] いずれも「実行形態」で対処可能。製品組み込み(D)を選ぶと、これらが製品内部の攻撃面になるため、なおさら非推奨。

### 14.10 クリーンルームリライト可能モジュールの評価(§13 の要旨)

[評価] §13 の `dependency-update rules engine` サブセット(方策 → `renovate.json` 生成)は、LunaLabs が独自に持つべき層として最も費用対効果が高い。Renovate コードを含まないため AGPL 派生物ではなく、LunaLabs の好きなライセンスで配布できる。

[評価] さらに薄いサブセット(§13.5 の「manifest → 更新計画 JSON」)なら 1〜2 週。Renovate の語彙で方策を表現しきれるならコードゼロも valid(§13.5)。段階的な投資判断ができる点がこの構成の強み。

### 14.11 総合判定

| 観点 | 判定 |
|---|---|
| LICENSE | **AGPL-3.0-only**(実物確認済み)。実行のみなら義務なし。内蔵・改変は派生物全体が AGPL 化 |
| 保守 | 高(Mend.io、日次リリース、CI/Scorecard 完備)。追従コストは Node 24 / pnpm 11 でやや高 |
| 用途適性 | 機能面で高い。AGPL と権限・insider attack が制約 |
| 推奨構成 | **A(公式イメージ無改変実行) + C(方策だけ自前クリーンルーム実装)** |
| 非推奨 | D(ソース改変・製品内蔵) |
| 次の意思決定 | 法務確認(§14.2 / §14.3 の解釈) → PoC-A |

---

## 出典 (URL・commit・ファイルパス)

参照基準: tag `44.149.2` / commit `182de2759f0bb31ee6216f4076875948d39c4c1b`

### ライセンス(最重視)

1. `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/license` — **LICENSE 実物(GNU AGPL v3 全文、34,523 バイト)**。ルートの `license`(小文字・拡張子なし)。GitHub UI 上のパス: `https://github.com/renovatebot/renovate/blob/44.149.2/license`
2. `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/package.json` — `"license": "AGPL-3.0-only"`, `"type": "module"`, `engines.node: ^24.11.0`
3. `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/readme.md` — `AGPL-3.0-only` バッジ、`license` ファイルへのリンク、Mend 保守表記、Mend Renovate CE/EE は別 repo `mend/renovate-ce-ee`

### リリース情報・構成

4. `https://api.github.com/repos/renovatebot/renovate/releases/latest` — tag `44.149.2`、published 2026-10-10T11:08:35Z
5. `https://api.github.com/repos/renovatebot/renovate/git/ref/tags/44.149.2` — commit `182de2759f0bb31ee6216f4076875948d39c4c1b`
6. `https://api.github.com/repos/renovatebot/renovate/contents/?ref=182de2759f0bb31ee6216f4076875948d39c4c1b` — ルート構成(`license`, `lib`, `docs`, `AGENTS.md`, `renovate.json` 等)
7. `https://api.github.com/repos/renovatebot/renovate/git/trees/...` — `lib/`(sha `6d69fa81...`), `lib/modules/`(sha `4b005688...`), `lib/workers/`(sha `fe9d07bb...`), `lib/workers/global/`(sha `3ef43f04...`), `lib/workers/repository/`(sha `3c86461c...`), `lib/modules/manager/`(sha `73c91206...`), `lib/modules/datasource/`(sha `0f38955d...`), `lib/modules/versioning/`(sha `96c4c0d1...`), `lib/modules/platform/`、`lib/config/`(sha `1627b0a0...`), `lib/config/options/`(sha `f36152ae...`), `lib/workers/global/config/parse/`、`lib/modules/manager/custom/`(sha `e15a661f...`)
8. `https://api.github.com/repos/renovatebot/renovate/git/refs/tags` ではなく `https://api.github.com/repos/renovatebot/renovate/tags?per_page=10` — タグ履歴(連番リリースの確認)

### 実装(パイプライン・versioning・rangeStrategy)

9. `lib/workers/repository/extract/manager-files.ts` — `getManagerPackageFiles()`, `massageDepNames()`, `normalizeDepNames()`
10. `lib/workers/repository/process/lookup/index.ts` — `lookupUpdates()` 全パイプライン
11. `lib/workers/repository/process/lookup/range-strategy.ts` — `resolveRangeStrategy()`
12. `lib/modules/manager/index.ts` — `extractPackageFile()`, `getRangeStrategy()`, `extractAllPackageFiles()`
13. `lib/modules/manager/types.ts` — `ManagerApiBase`, `PackageDependency`, `Upgrade`, `NewValueConfig` 参照元の `RangeConfig`
14. `lib/modules/manager/api.ts` — manager 登録 117 件のカウント
15. `lib/modules/versioning/api.ts` — versioning 登録 55 件のカウント
16. `lib/modules/versioning/types.ts` — `VersioningApi`, `NewValueConfig`, `RangeComparator`, `DistroSchedule`
17. `lib/modules/datasource/api.ts` — datasource 登録 82 件のカウント
18. `lib/modules/platform/api.ts` — platform 登録 11 件のカウント
19. `lib/modules/manager/custom/regex/index.ts` — `matchStringsStrategy` の `any`/`combination`/`recursive` 分岐
20. `lib/modules/manager/custom/regex/types.ts` — `RegexManagerConfig`, `RegexManagerTemplates`, `ExtractionTemplate`, `RecursionParameter`
21. `lib/modules/manager/custom/types.ts` — `CustomManager`, `CustomManagerName`(`regex` | `jsonata`)

### 実行モデル・ワーカー

22. `lib/workers/global/index.ts` — `start()`, `getRepositoryConfig()`, RE2 状態ログ、`validateConfigSecretsAndVariables()`, `addSecretForSanitizing()`, repo 直列反復、`queue.clear()` / `throttle.clear()` / `hostRules.clear()`
23. `lib/workers/repository/index.ts` — `renovateRepository()`
24. `lib/workers/repository/init/config.ts` — `getRepoConfig()` の 3 段構成
25. `lib/workers/repository/init/` ツリー — `apis.ts`, `cache.ts`, `inherited.ts`, `merge.ts`, `filter-allowed-env.ts`, `vulnerability.ts`
26. `lib/config/defaults.ts` — `getConfig()`, `getDefault()`(既定値の型別ファクトリ)
27. `lib/config/secrets.ts`, `lib/config/validation.ts` — シークレット検証、設定バリデーション

### セキュリティ

28. `docs/usage/security-and-permissions.md` — 権限表(Forking Renovate 列含む)、内部者/外部者攻撃、insider attack には CVE/GHSA を出さない方針、自己ホスト推奨事項
29. `lib/util/regex.ts` — RE2 選択ロジック、`regEx()`、`RENOVATE_X_IGNORE_RE2`、`regexEngineStatus`
30. `https://api.github.com/repos/renovatebot/renovate/security-advisories?per_page=30` — 25 件以上の published advisory(resolver に基づく列挙)
31. `docs/usage/key-concepts/how-renovate-works.md` — 5 ステップ、4 モジュール、mermaid ワークフロー図(INITIALIZATION / REPOSITORY / EXTRACT / LOOKUP / WRITE / FINALIZE)
32. `SECURITY.md` — 報告窓口(GitHub Security Advisories / renovate-disclosure@mend.io)
33. `https://docs.renovatebot.com/configuration-options/` および `https://docs.renovatebot.com/bot-comparison/` — オプション定義(v213KB)・Dependabot 比較(readme から参照)

### 補助(件数・内訳の直接計測)

34. `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/lib/modules/manager/api.ts` / `.../versioning/api.ts` / `.../platform/api.ts` / `.../datasource/api.ts` — `api.set(` 出現数カウント(117 / 55 / 11 / 82)
35. `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/package.json` の `dependencies`/`optionalDependencies`/`devDependencies` のプロパティ数カウント(124 / 2 / 76)

[補足] clone は実行していない(§禁止事項準拠)。全取得は raw.githubusercontent.com と GitHub REST API の読み取りのみ。

---

## 確信度 (high/medium/low) と未検証事項

### high(実物・一次資料で確定)

- LICENSE 実物が AGPL-3.0 であり、`package.json` が `AGPL-3.0-only`(or-later ではない)であること。
- バージョン `44.149.2` / commit `182de2759f0bb31ee6216f4076875948d39c4c1b` / 2026-10-10 リリース。
- manager 117 / datasource 82 / versioning 55 / platform 11 の登録数(ソースの `api.set(` 直接カウント)。
- 抽出→lookup→update のパイプライン構造(`lookup/index.ts`, `manager-files.ts`, `range-strategy.ts`, `manager/index.ts`)。
- `rangeStrategy` の `auto`/`in-range-only` 分岐と `pin` → `replace` フォールバック(`manager/index.ts`, `lookup/index.ts` の直接引用)。
- RE2 による ReDoS 対策と `RENOVATE_X_IGNORE_RE2` による無効化可能性(`lib/util/regex.ts`)。
- config 注入系 advisory 3 件(GHSA-6873-xr44-22vm critical / -6j6f-fh7w-vvjr / -8rqp-w6vc-pf27)とコマンドインジェクション系 12 件の存在と要約。
- repo 直列実行 + リポジトリ内並列という実行モデル、hostRules ごとの再初期化。

### medium(コード/ドキュメントから強く推定できるが網羅検証は未完)

- `RangeStrategy` の完全な列挙(`replace`/`bump`/`widen`/`pin`/`update-lockfile`/`in-range-only`/`auto`)。`lib/types/versioning.ts` の型定義本体は未取得(import 文のみ確認)。`bump` と `widen` の具体挙動は versioning モジュール側(`getNewValue`)の実装を読んで確定すべき。
- advisory 25 件は「published を 30 件 per_page で取って先頭から列挙」した範囲。総数は未集計(次ページがある)。
- `dependency-dashboard`・`schedule` の詳細な UI/評価ロジック(ファイル名と fixture は確認したが実装は未読)。
- 統合工数の見積り(1〜3 人日〜2〜3 か月)は規模感からの推定であり、LunaLabs 側の既存資産(CI、Git サーバー、secret 管理)に強く依存する。
- Raspberry Pi 4 での実効性能(arm64 Node 24 の速度、スキャン時間)は未実測。

### low / 未検証事項(明記)

1. **`RangeStrategy` の型定義本体** — `lib/types/versioning.ts` を未取得。§6 の戦略名と意味論はコード上の使用箇所と公式ドキュメントからの再構成。
2. **`packageRules` のマッチングフィールド完全網羅** — `util/package-rules/index.ts` 未読。§13.3 の述語一覧は Renovate ドキュメントの語彙に基づく。
3. **repository cache の詳細(lib/workers/repository/cache.ts 実装)** — ファイル存在のみ確認。キャッシュキー設計・TTL・無効化条件は未読。リリースノートの "build all cache keys with a shared helper" (#46811) から、改修中の分野と判断。
4. **worker pool の有無** — OSS CLI にはワーカープールは無いと判断(直列ループ + プロセス内キュー)。ただし Mend On-Premises / renovate-ce-ee 側にプールがある可能性は未調査。
5. **Dependabot との機能的詳細比較** — `bot-comparison.md`(15,670 バイト)はファイル名と readme の参照のみ。§11 の比較表は公開情報と本解析の一般知識に基づく。
6. **"over 90 different package managers" との数値不一致** — readme の 90+ と実装 117 件の差。docs の Modules ページの集計基準が不明。
7. **AGPL §13 の「network interaction」該否の法的判断** — LunaLabs 製品に組み込む場合の結論は、弊社法務/弁護士の判断が必要。本レポートは条文の読み解きのみ。
8. **aggregate(別プロセス分離)の有効性** — 法的に争いやすい論点。FSF の見解では分離プロセスも「単一プログラム」と見なされる場合がある。
9. **実機(Raspberry Pi)での実行可否・性能** — 未検証。Docker arm64 イメージの存在も未確認(公式 `renovate/renovate` のマルチアーキテクチャ対応は別途確認が必要)。
10. **`@renovatebot/base-image` 等の独自パッケージのライセンス帰属** — `dependencies` に `@renovatebot/*` が多数あるが、各々のライセンス個別確認は未実施。同一 AGPL と推定されるが未検証。
11. **脆弱性 advisory の各 CVE 番号・影響バージョン・修正バージョン** — advisory API の要約のみ取得。各 GHSA の詳細(affected versions, patched versions, CVSS)は未取得。
12. **`renovate-schema.json` の内容** — package.json に `files` として含まれ、ビルド時に生成されることは確認したが、実物は未取得(13.1 のリライトでは **この取得が前提**)。

---

## 次アクション

### 即時(本レポートのフォローアップ)

1. `lib/types/versioning.ts` を取得し、`RangeStrategy` の完全な定義と `bump`/`widen` の意味論を確定する(§6 の medium を high へ)。
2. advisory API の次ページを取得し、総数・severity 分布・影響バージョンを集計する(§12-1, §12-7)。
3. `lib/workers/repository/cache.ts`, `lib/util/cache/package/{index,key,types}.ts`, `lib/workers/repository/pr/pr-cache.ts` を読み、キャッシュ設計を確定する。
4. `lib/util/package-rules/index.ts` を読み、`packageRules` の全マッチングフィールドを確定する(§13.3 の述語一覧の確定)。
5. `@renovatebot/*` パッケージ群のライセンス個別確認。

### LunaLabs 判断に向けて(提案)

6. **[判断が必要] 統合方式 A/B/C/D の選択。** §10 の表と §7.3 の推奨(A + rules engine クリーンルーム)を Supervisor[kagerou] 経由でユーザーに提示し、決定を受ける。
7. **[要確認] AGPL 法務レビュー。** §7.2 の A〜F の区分けを法務に見せ、特に D(組み込み)と E(別プロセス分離)の線引きについて確認。特に「別プロセスでも単一プログラムと見なされるリスク」の見解。
8. **[要確認] 実行基盤。** Raspberry Pi 実機で動かすか、CI ランナー側で動かすか。Docker 公式イメージのアーキテクチャ対応と、Renovate が必要とする権限(token スコープ)の設計。
9. **[推奨] 最初の一歩は「A 案 + `renovate.json` の手書きプリセット」で PoC。** 1 つの repo で 1 週間回し、更新 PR の品質・ノイズ・所要時間を計測する。これが C 案(rules engine)を行うかの判断材料になる。
10. **rules engine をやる場合の事前取得(ライセンス安全のため)**: `https://raw.githubusercontent.com/renovatebot/renovate/44.149.2/renovate-schema.json` と `docs/usage/configuration-options.md` と `docs/usage/noise-reduction.md` を取得し、**`lib/` のソースは読まずに**仕様を固める。§13.4 の注意を DESIGN 文書に明文化する。
11. **[セキュリティ] 実行する場合の最低限ハードニング**: `allowedEnv`/`allowedHeaders` の制限、`extends` の社内プリセット限定、`re2` 有効化の確認(起動ログで "Using RE2 regex engine")、`internalHostAccess`/`endpoint` 制限、`minimumReleaseAge` の設定(digest 迂回の既知問題に注意)、信頼できない repo は別インスタンスで分離。

[補足] 上記 6・7 は AGENTS.md 運用制約 3 に該当するため(迷いがあれば作業を止めてユーザーに確認)、サブエージェント側では決めず Supervisor[kagerou] に委ねる。

---

## 追記メモ(仕上げ)

[記録] 本レポートは Supervisor[kagerou] 配下の仕上げ担当サブエージェントが完結させた。既存セクション(§1〜§13・出典・確信度・次アクション)は保持し、追加したのは `## 評価`(§14.1〜14.11)と本メモのみ。

[記録] 完結時に以下を raw.githubusercontent.com から再取得し、`## 評価` の確定事項に反映した:
- `license`(tag `44.149.2`) — GNU AGPL v3 全文であること、§2 / §5(c) / §5 aggregate / §6 / §13 の原文を照合
- `package.json` — `"license": "AGPL-3.0-only"`、`engines.node: ^24.11.0`、`engines.pnpm: ^11.0.0`、`packageManager: pnpm@11.28.3`、`optionalDependencies: {openpgp, re2}`
- `readme.md` — Mend.io 保守宣言、"over 90 different package managers"、`renovate/renovate` Docker Pulls バッジ
- `docs/usage/security-and-permissions.md` — 権限テーブル・insider attack の CVE 非発行方針・self-hosted の no-phone-home 記述

[記録] git コマンドは一切実行していない。clone は行わず取得はダウンロード(読み取り)のみ。対象コードのコピーは行っていない(引用は出典明記の短い抜粋のみ)。

[記録] 変更は出力先ファイル `projects/software/oss4/reports/08-renovate-analysis.md` のみ。他ファイルの編集・削除は行っていない。`files` 配下ほかのレポートへの干渉はない。

