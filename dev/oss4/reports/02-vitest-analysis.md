# 02-vitest-analysis

- カテゴリ: A (OSS 解析・リバースエンジニアリング・評価)
- 対象: vitest@5.0.3 / https://github.com/vitest-projects/software/vitest
- 実施日: 2026/10/10
- 実行者: shigure (v1) — Supervisor [kagerou] 配下サブエージェント (再投入)

## 要約 (3行以内)

- Vitest 5.0.3 (monorepo `@vitest/monorepo` 5.0.3) を静的解析。MIT/LunaLabs 利用可。Vite 8 対応・Node 22/24/26 対応。Vite の dev server・module runner・watcher を全面的に再利用する「Vite ネイティブ」アーキテクチャが v5 の中核。
- 実行基盤は自前 Pool (threads/forks/vmThreads/vmForks + browser + typecheck) と birpc による RPC。runner は v5 で `vitest` パッケージ内 (`src/runtime/runner/`) に統合され、旧 `@vitest/runner` パッケージは消滅。
- 既知脆弱性は browser モードの XSS (CVE-2026-47428, CVSS 9.6) と経路参照 (CVE-2025-24963) の 2 件を一次資料で確認。現在の v5.0.3 は両パッチ適用済みだが、browser API のネットワーク公開は避ける運用が必要。

## 詳細

### 0. 取得物・バージョン特定 [事実]

- clone は `git clone --depth 1 --filter=blob:none` を試行したが、直前の投入 attempt の残骸が `C:\Users\neko-\AppData\Local\Temp\opencode\vitest` に存在したため、それを再利用 (`git` コマンドは一切実行していない)。
- バージョン: ルート `package.json` が `"version": "5.0.3"` (`@vitest/monorepo`)、`packages/vitest/package.json` も `"version": "5.0.3"`。
- HEAD: `69e6369f64455b4d78a6338521bbfc5fdb909af0` (origin/main)。GitHub API (2026/10/10 時点) の upstream HEAD `5c95521730bbc58ab20052f7ff807c29a8fbeb65` の親コミットが本 HEAD であり、ほぼ最新 (1 commit 差分)。
- engines: `node: ^22.12.0 || ^24.0.0 || >=26.0.0`。peerDeps: `vite: ^6.4.0 || ^7.0.0 || ^8.0.0` (任意: `@vitest/coverage-v8`、`@vitest/coverage-istanbul`、`@vitest/ui`、`@vitest/browser*`、`jsdom`、`happy-dom`、`@edge-runtime/vm`、`@opentelemetry/api`)。packageManager: `pnpm@11.28.4`。

### 1. モノレポ構成と主要モジュール [事実]

pnpm workspaces (`pnpm-workspace.yaml` catalog 方式、vite 8.0.11 / chai ^6.3.0 / birpc ^4.2.0 / tinyspy ^4.0.6 / tinyglobby 0.2.17 等を catalog 集約)。`packages/` 配下は 14 パッケージ:

| パッケージ | 役割 |
| --- | --- |
| `vitest` | CLI・オーケストレータ・runtime (v5 で runner を内包) |
| `browser` / `browser-playwright` / `browser-preview` | ブラウザモード (webdriverio は peer) |
| `coverage-v8` / `coverage-istanbul` | カバレッジプロバイダ |
| `expect` | アサーションエンジン (jest expect 互換 + chai 再輸出) |
| `mocker` | モック (`vi.*`) の transform/interceptor |
| `spy` | スパイ (`@vitest/spy`、tinyspy ベース) |
| `snapshot` | スナップショット |
| `pretty-format` | 値の pretty-print (jest pretty-format 系) |
| `utils` | diff / error / serialize / source-map / timers 等の共通基盤 |
| `ui` | Web UI (`@vitest/ui`) |
| `web-worker` | Web Worker 環境サポート |

重要な構造変化 [事実]: `packages/` に runner 専用パッケージは無く、`packages/vitest/src/runtime/runner/` (collect.ts, run.ts, suite.ts, fixture.ts, test-state.ts, hooks.ts 等) にテストランナー本体が置かれている。旧 `@vitest/runner` は v5 で本体へ統合された。

`packages/vitest/src/` の内訳 [事実]: `api` (Commands API の認証)、`create` (`vitest init`)、`integrations` (chai/env/coverage/vi 等の接合層)、`node` (本体: core.ts, pool.ts, project.ts, test-run.ts, watcher.ts, reporters/ 等)、`public` (公開 export)、`runtime` (worker 側実行系)、`typecheck` (tsc 連携)、`utils`。

### 2. Vite との関係 [事実]

- **dev server 再利用**: `node/vite.ts` は Vite の `createServer` をそのまま呼び、Vitest はこれをオーケストレータの transform 基盤とする。ワーカーからのモジュール取得要求 (`rpc.fetch`) は `node/pools/rpc.ts` の `createMethodsRPC` が `project._transformService.fetch(url, importer, environment, ...)` に委譲し、Vite `DevEnvironment` の plugin container/moduleGraph を通る。
- **module runner**: worker 側は `runtime/moduleRunner/startVitestModuleRunner.ts` で Vite の `vite/module-runner` (`ModuleRunner`, `EvaluatedModules`, `FetchResult` 型) をラップ。`types/rpc.ts` に `import type { FetchFunctionOptions, FetchResult } from 'vite/module-runner'` が出る。
- **環境 (Environments)**: Vite 6+ の Environments API を使用。`__vitest__` (通常), `__vitest_vm__` (VM 実行用), `__vitest_worker__` などの環境名が RPC 経由でやり取りされる (`node/pools/rpc.ts` の `getEnvironment` / `transform` が `project.vite.environments[...]` を参照)。
- **watcher 再利用**: `node/watcher.ts` の `VitestWatcher.registerWatcher()` は `this.vitest.vite.watcher` (Vite のファイル watcher) に change/add/unlink ハンドラを登録するだけ。ウォッチ対象の絞り込み (forceRerunTriggers、project の監視ファイル) と「どのテストファイルを再実行するか」の解決 (moduleGraph の importers 巡回) のみが Vitest 責務。
- **config 共有**: `defineConfig` (`vitest/config`) と Vite config の `test` キー。`node/config/resolveConfig.ts` が Vitest オプション (`--shard` の `index/count` 分解等) を解決。
- **v5 新規 (experimental)**: `experimental.viteModuleRunner: false` で Vite module runner を使わない "native" 経路 (`NativeModuleRunner` + node loader hooks、`runtime/workers/base.ts` / `utils/nativeModuleRunner`)。既定は Vite module runner 側。

[解釈] Vitest は「テストランナーを Vite の上に乗せる」のではなく、「Vite の dev server を HTTP/transform 層として借り、テスト実行層だけを自前実装する」設計。再利用の線引きが明確。

### 3. 並列実行 (pools) [事実]

- pool 種別: `threads` / `forks` / `vmThreads` / `vmForks` (CLI completions や `cli-config.ts` の `pool` オプション、`runtime/runners/test.ts`・`node/pool.ts` の分岐で確認)。加えて `browser` (プロジェクトの `browser.enabled` 時は `getFilePoolName()` が 'browser' を返す) と typecheck pool (tsc) が存在。
- 実体: `node/pools/pool.ts` の自前 `Pool` クラス (タスクキュー + `maxWorkers` 並列数制御 + `activeTasks` 管理 + cancel)。worker 実装クラスは `node/pools/workers/` 配下: `ThreadsPoolWorker` (node:worker_threads の `Worker`、`postMessage` 通信、entrypoint `dist/workers/threads.js`)、`ForksPoolWorker` (`child_process.fork`、IPC、SIGKILL_TIMEOUT 500ms は "jest does 500ms by default, let's follow it" とコメント)、`VmThreadsPoolWorker`、`VmForksPoolWorker`、`TypecheckPoolWorker`。
- tinypool 等の外部 pool ライブラリ依存は `packages/vitest/package.json` の dependencies に無く [事実]、v5 は自前実装に移行したと解釈。
- タスク分配: `node/pool.ts` の `executeTests()` が (1) sequencer でソート/shard、(2) environment と project でグルーピング (`groupSpecs`)、(3) 1 テストファイル 1 タスク (`PoolTask`) のキュー投入、(4) `pool.run(task, 'run' | 'collect')`。worker 当たりの同時実行ファイル数は設定 (`isolate`, `fileParallelism`, `maxWorkers`, `memoryLimit`) で制御。`NODE_COMPILE_CACHE` は v8 カバレッジ時に無効化される (V8 の compile cache が source position を落とすため)。
- project ごとに env / execArgv / conditions (`resolveConditions` で Vite 6+ は `viteConfig.ssr.resolve.conditions`) を分離。

### 4. RPC / ワーカー間通信 [事実]

- 使用ライブラリ: `birpc@^4.2.0` (catalog)。`runtime/rpc.ts` の `createRuntimeRpc` と `node/pools/rpc.ts` の `createMethodsRPC` の双向定義。
- worker→node 側 `RuntimeRPC` (`types/rpc.ts`): `fetch` / `resolve` / `fetchWarmModules` / `prewarmModuleGraph` / `transform` (Vite dev server へのモジュール要求と解決)、`onUserConsoleLog` / `onUnhandledError` / `onQueued` / `onCollected` / `onTaskUpdate` / `onAfterSuiteRun` / `onTaskArtifactRecord` (イベントと結果の送出)、`snapshotSaved` / `resolveSnapshotPath`、`onTestModuleDependencies`、`getCountOfFailedTests`、`ensureModuleGraphEntry` (watch 連携の moduleGraph 登録) 等。node→worker 側は `RunnerRPC` (`onCancel`) のみ。
- birpc は `serialize`/`deserialize` を差し替え可能 (型が `Pick<BirpcOptions<...>, 'on' | 'post' | 'serialize' | 'deserialize'>`) で、forks はプロセス境界 JSON、threads は structured clone 経由。`createSafeRpc` は Proxy で全 RPC 呼び出しを `withSafeTimers` (fake timers 使用中でもタイマーが壊れないようにする `@vitest/utils/timers` の差し替え) で包む。`timeout: -1` (無期限)。
- 最適化 [事実]: v5 は `fetchWarmModules` (ワーカー起動時に「サーバ側が既に transform 済みでディスクに置いたモジュール」を一括受領し、1 モジュール 1 RTT を避ける) と `prewarmModuleGraph` (vm pool worker が環境セットアップ中にサーバ側で import graph を先行 transform) を持つ。watcher 無効化との整合は「ファイル変更でサーバ側 moduleGraph から落ちる」ことで担保する設計。

### 5. 制御フロー: テスト収集 → 実行 → レポート [事実 + 解釈]

1. **CLI/起動**: cac ベースの CLI (`node/cli/`、`cli-config.ts` が全オプションの辞書) → `startVitest` → Vite dev server 生成 → `Vitest` クラス (`node/core.ts`)。
2. **spec 収集**: `node/specifications.ts` の `globTestSpecifications` — project ごとに `globTestFiles` (tinyglobby + picomatch、include/exclude パターンと CLI の filename フィルタ、行番号フィルタ `testLocations`、`-t` による testNamePattern)、typecheck 対象ファイルも併せて `TestSpecification` 化。`project._isCachedTestFile` でキャッシュ判定。
3. **順序制御**: `sequence.sequencer` (既定 `BaseSequencer`)。`sort()` (過去の実行時間で遅いファイルを先頭へ) と `shard()` (`--shard=index/count` 指定時に等分配。watch との併用は `resolveConfig.ts` が禁止)。`passWithNoTests` が false かつ shard count > ファイル数の場合はエラー。
4. **キック**: `Vitest.runTestSpecifications` → `pool.runTests` (`node/pool.ts` の `executeTests`)。
5. **worker 起動**: `runtime/workers/{threads,forks,vm*}Worker.ts` → `runtime/workers/init*.ts` → `setupBaseEnvironment` (`runtime/workers/base.ts`、chai config セット、env ロード、coverage 開始) → `runBaseTests.ts` の `run(method, files, config, moduleRunner, environment, traces)`。
6. **収集 (collect)**: `runtime/runner/collect.ts` の `collectTests` — setupFiles 実行 → テストファイルを module runner で import (この import により `test()/describe()` が collector context に登録される) → `File` タスク化 → `rpc.onCollected(files)`。
7. **実行 (run)**: `runtime/runner/run.ts` の `startTests` — suite 走査、before/after/all/around/each フック (`hooks.ts`, `fixture.ts` の fixture 機構)、`limitConcurrency` (suite 並列と test 並列)、retry (count/delay/condition)、shuffle、`runner.onTaskUpdate` 相当の差分を `rpc.onTaskUpdate(packs, events)` で送出。abort/timeout は `deadline.ts` / `context.ts` の signal。
8. **集約・レポート**: node 側 `node/test-run.ts` の `TestRun` (`start` / `enqueued` / `collected` / `updated` / `end`) → `Vitest.state` (StateManager) → `Vitest.report(...)` が reporter 群へ配信 (`onTestRunStart` / `onTestModuleQueued` / `onTestModuleCollected` / `onTestRunEnd` / `onFinished` 等)。テスト単位の差分更新 (`onTaskUpdate`) なので、watch 中の部分再実行でも reporter は全体像を再構成できる。
9. **終端**: `core.ts` の `start()` が `TestRunResult` (testModules, unhandledErrors) を返し、CLI が exit code を算出。`_checkUnhandledErrors` で未捕捉エラーを失敗に反映。

### 6. watch / shard / UI [事実]

- **watch**: `node/watcher.ts` + `node/stdin.ts` (対話 CLI: フィルタ変更、失敗のみ再実行 `rerunFailed`、`u` で snapshot update 等)。`--changed`, `--related` は git 変更/逆依存ベースの絞り込み。関連して `node/cache*` / `affected-modules.ts` / `recorded-modules.ts` が「changed ファイルの importers 特定」を担う。
- **shard**: `--shard=<index>/<count>`。sort 後のファイル列を等分 (BaseSequencer.calculateShardRange)。CI の水平分割用。カバレッジは shard ごとの一時ディレクトリ (`getCoverageFilesDirectory(reportsDirectory, globalConfig.shard)`) に出して後段 merge。
- **UI**: `@vitest/ui` (Vue 3 + UnoCSS、client は `vite build`、node 側は sirv で static 配信 + Vite middleware)。API はトークン認証 (`node/index.ts` が html に `window.VITEST_API_TOKEN` を注入、`api/check.ts` の `isValidApiRequest` が `crypto.timingSafeEqual` で token 検証)。browser モードでは `/__vitest_browser_api__` WebSocket API も token 保護対象 (下記 CVE 参照)。既定 UI ポートと `--api.port/host` は CLI 設定。
- **reporters**: `node/reporters/` に default, verbose, dot, minimal, tree, tap, tap-flat, json, junit, html, blob, github-actions, hanging-process, summary, durationBreakdown, diagnostics 等。

### 7. expect API と chai の関係 [事実]

- `@vitest/expect` の構成: `jest-expect.ts` (Jest 互換 `expect` の実装本体 = JestChaiExpect)、`jest-asymmetric-matchers.ts` (Any/ObjectContaining/ArrayContaining/StringMatching 等)、`chai-style-assertions.ts` (chai スタイル `expect(x).to.equal` 系)、`jest-extend.ts` (matcher 群を chai の `use` プラグインとして登録)、`jest-matcher-utils.ts` ( equality testers)、`state.ts` (assertion state / snapshot state)。
- chai との関係は「ラップ」ではなく「併存 + プラグイン登録」[事実]: `expect/src/index.ts` は `export * as chai from 'chai'` で chai 本体をそのまま再輸出し、`jest-extend.ts` は `import { use, util } from 'chai'`。`vitest` パッケージの `integrations/chai/config.ts` (`setupChaiConfig`) が `chai.config` をランタイム設定から注入する。依存は `chai@^6.3.0` (catalog) と `@types/chai`。
- マッチャー利用側の API は Jest 互換 (`expect(x).toBe/toEqual/toMatchObject/toThrow/toMatchSnapshot/...`) と chai スタイル (`expect(x).to.be.true`, `assert.*`) の両方が動く。`expect.extend` によるカスタムマッチャー、`addCustomEqualityTesters`、asymmetric matcher もサポート。
- snapshot は `@vitest/snapshot` が担当し、`resolveSnapshotPath` は RPC で node 側に解決を委譲 (環境依存のパス解決をワーカー外で行うため)。

### 8. モック機構 [事実]

- 入口は `vi` (`runtime/integrations/vi.ts`)。関数スパイは `@vitest/spy` (tinyspy 系、`vi.fn`/`vi.spyOn`、`mock.results`/`calls` 等のメタデータ)。
- モジュールモック (`vi.mock`, `vi.doMock`, `vi.unmock`, `vi.hoisted`) は `@vitest/mocker` の **Vite プラグインによるソース transform** が中核 [事実]: `mocker/src/node/hoistMocksPlugin.ts` (plugin 名 `vitest:mocks`, `enforce: 'post'`) が regexp で `vi.mock(` 等を検出し、`hoistMocks` (acorn + magic-string) で import 文より前に巻き上げる。`hoistableMockMethodNames = ['mock','unmock']`、`dynamicImportMockMethodNames = ['mock','unmock','doMock','doUnmock']`、`utilsObjectNames = ['vi','vitest']`。
- 実行時の差し替えは `runtime/moduleRunner/moduleMocker.ts` (VitestMocker) / `bareModuleMocker.ts` / `nativeModuleMocker.ts` (native module runner 用) / `mocker/src/node/{interceptorPlugin,redirect,automock,automockPlugin,esmWalker}.ts`。mocker の browser 実装は `mocker/src/browser/` (MSW ベースの `interceptor-msw.ts` とネイティブ `interceptor-native.ts`、auto-register)。
- browser 側は直近のコミット (upstream HEAD `5c95521` "fix(browser): clean up unmocked and pending mocks") でも手が入る活発エリア。

### 9. coverage プロバイダ [事実]

- 2 つの公式プロバイダ: `@vitest/coverage-v8` (既定) と `@vitest/coverage-istanbul`。カスタムプロバイダ (`provider: 'custom'`, `customProviderModule`) も可能。
- v8 プロバイダの依存: `@bcoe/v8-coverage` (NODE_V8_COVERAGE のパース/merge)、`ast-v8-to-istanbul` (V8 の range coverage を istanbul 形式へ AST ベースで精密変換、v3 以降の `v8-to-istanbul` 比で精度改善)、`@vitest/istanbul-lib-coverage` / `-lib-report` (istanbul の fork で CoverageMap とレポート生成)。
- worker 側は `runtime/integrations/coverage.ts` (`startCoverageInsideWorker` / `stopCoverageInsideWorker`)、node 側 `node/coverage.ts` が集約。`NODE_V8_COVERAGE` の出力先管理 (pool.ts のコメントによれば v8 provider 利用時は worker とその子プロセスの compile cache を停止)、shard 対応の merge、`onAfterSuiteRun` フックで「suite 実行後」の境界を捉える。
- istanbul プロバイダは transform 時に `@babel/core` でインストゥルメント注入 (catalog に `@babel/core ^8.0.6`、`@babel/plugin-proposal-decorators`)。
- browser モード向け coverage も各プロバイダが `./browser` export で提供。

### 10. エラー出力フォーマット [事実]

- `node/printError.ts` が error 表示の中核: `capturePrintError` は `Console` を `Writable` に差し替えて出力を文字列化 (reporter や UI への流用用)、`printError` 本体は code frame 表示、`ParsedStack` の "nearest" フレーム特定、プロパティ表示、screenshot パス表示など。
- 差分表示は `@vitest/utils/diff` (jest-diff 系) で生成し、`ErrorWithDiff` として reporter に渡る。色は tinyrainbow、スタックの sourcemap 逆引きは `@vitest/utils/source-map` (`parseErrorStacktrace`, `extractSourcemapFromFile`)。既定で無視するスタックパターン (`defaultStackIgnorePatterns`) を持つ。
- ワーカー境界を超えるエラーは serialized error (`@vitest/utils/serialize`) として RPC 送信され、reporter 側で再構成。`unhandledErrors` / `dangerouslyIgnoreUnhandledErrors` オプションで未捕捉エラーの扱いを制御。

### 11. LICENSE・保守状況 [事実]

- LICENSE: MIT。著作権表記は `Copyright (c) 2021-Present VoidZero Inc. and Vitest contributors` (LICENSE 全文を確認)。各パッケージも `"license": "MIT"`。LunaLabs での利用・改変・再配布はライセンス上問題なし (著作権表示の保持が条件)。
- 保守状況 [事実]: HEAD は 2026-10-09/10 時点の main。upstream HEAD (2026-10-10, `5c95521`) は browser mock の修正で、本チェックアウトの直近の子コミット。メジャーリリースが v5 系 (Node 22.12+ / Vite 6.4〜8 対応) まで進行。CI (`pnpm typecheck && lint && build && test:ci`) と ecosystem-ci、型生成 (`scripts/explain-types.ts`)、`knip` による未使用依存検査など運用品質は高い。
- 体制 [推測]: VoidZero Inc. (Evan You の企業) が著作権者に名を連ね、Vite/Rolldown と同じ経済圏で企業保守されている。採用・依存の合理的な選択肢。

### 12. LunaLabs 用途適性・統合工数 [提案]

対象 (TS/JS プロジェクトのユニットテスト・webui・ツール群) への適性:

- **適性: 高** [提案]。理由: (1) Vite の transform をそのまま使うため TS/ESM/path alias が設定いらずで動く (LunaLabs のツール群は Node 22+ 前提と親和)、(2) API が Jest 互換で学習コストが低く、chai スタイルも併用可、(3) watch + UI + coverage が既定で一体化、(4) projects (workspace) 機能で monorepo 内の複数プロジェクトを 1 コマンドで扱える、(5) reporter が豊富 (junit/json/blob は CI 連携に有効)。
- **統合工数 (推定) [提案・未検証]**: 新規導入なら `vite` + `vitest` + `@vitest/coverage-v8` の install、`vitest.config.ts` 作成、`test` スクリプト追加で 0.5〜1 人日。CI 組み込み (job 追加・カバレッジ閾値・shard 分割) で +0.5 人日。webui (ブラウザ) テストまで必要なら `@vitest/browser` + playwright/webdriverio で +1〜2 人日 (別途ドライバの運用が必要)。既存テストが別フレームワークなら移行コストが主眼。
- **運用上の注意 [提案]**: (1) browser API / UI をネットワーク公開しない (`browser.api.host` は既定 localhost 運用)、(2) v8 coverage 利用時は compile cache が無効化される点を起動時間のトレードオフとして認識、(3) pnpm catalog と Vite 8 への追従 (アップグレードは monorepo 全体で整合を取る) — LunaLabs は現状 Node 22/24 系なので engines は充足。

### 13. 代替案比較 [提案]

| 案 | 長所 | 短所 | 評価 |
| --- | --- | --- | --- |
| **Vitest 5 採用** | Vite 資産の再利用、Jest 互換 API、watch/UI/coverage 一体化、projects、活発な保守、MIT | Vite への依存 (Vite の破壊的変更の影響を受ける)、browser モードは別運用、機能が多く学習曲面が広い | 第一候補 |
| **node:test 継続/拡張** | 追加依存ゼロ、Node 22/24 に内蔵、`node --test` | expect の非互換、module mock が限定的、reporter/UI/スナップショットは手作り、DOM テストは別環境が必要 | 補助 (ユーティリティの smoke テスト等) |
| **Jest** | 情報が極めて多い、エコシステム (CRA/Vue CLI 等) | transform が Babel/ts-jest 起点で Vite エコシステムと二重化、実行速度で劣る傾向、ESM 対応の歴史的もつれ | 非推奨 (Vite 系なら Vitest が自然) |
| **自前ミニマムランナー** | 依存ゼロ、完全制御、軽量 | expect/snapshot/watch/coverage/mock の再実築コスト、保守の手間 | 併用 (下記 15 のクリーンルーム候補) |

### 14. 既知の脆弱性パターン (一次資料で確認できた範囲) [事実]

`SECURITY.md` に threat model が明文化されており、「developer のブラウザから localhost dev server への到達」を信頼しない境界としている。確認できた具体的な advisory:

1. **GHSA-2h32-95rg-cppp / CVE-2026-47428** (critical, CVSS 3.1 = 9.6, CWE-79): browser モードの `/__vitest_test__/` が `otelCarrier` クエリをそのまま inline script として注入していた反射 XSS。ページには `VITEST_API_TOKEN` が埋め込まれるため、same-origin スクリプト実行 → トークン奪取 → `/__vitest_browser_api__` WebSocket の `triggerCommand` (readFile/writeFile) 呼び出し → `vite.config.ts` 書換 → Node 側 RCE という連鎖が PoC で示された。影響: `@vitest/browser` >=4.0.17 <4.1.6 および >=5.0.0-beta.0 <5.0.0-beta.3。修正: 4.1.6 / 5.0.0-beta.3。**本対象 v5.0.3 は修正済み**。関連: GHSA-9crc-q9x8-hgqq (Vitest API への未認証クロスサイト WebSocket アクセス)。
2. **GHSA-8gvc-j273-4wm5 / CVE-2025-24963** (medium, CVSS 5.9, CWE-22): browser モード HTTP server の `__screenshot-error` ハンドラが任意ファイルパスを読み返す経路参照。`browser.api.host: true` でネットワーク公開時のリスク。影響: `@vitest/browser` >=2.0.4 <2.1.9、>=3.0.0 <3.0.4。修正: 2.1.9 / 3.0.4。**v5.0.3 は対象外**。
3. **パターンとしての教訓 [解釈]**: 両者とも「dev server / browser API を信頼しない入力から守る」話。LunaLabs での運用では (a) browser API・UI の host 公開はしない、(b) ローカルブラウザで不審な `/__vitest_*` URL を開かない、(c) バージョンは最新に追従、の 3 点を運用規程に織り込むのが妥当。

### 15. クリーンルームリライト可能モジュールの提案 [提案]

最も再実装価値が高く、独立して検証可能なもの:

1. **最小テストランナー (collect→run→TAP 出力)** — `runtime/runner/collect.ts` + `run.ts` のサブセット。仕様: `test(name, fn)`/`describe` のグローバル登録 → テストファイルを `await import()` で読み込み (トップレベルの登録を集める) → 逐次/限定並列実行 (suite ごとの before/after フック、`test.each` 相当の展開、timeout、skip/todo/only) → TAP 風テキスト or JSON 結果。Vitest から学ぶべきは「isolate と fileParallelism の分離」「result pack (差分更新) の考え方」だが、最初は逐次実行でよい。Node 標準のみで実装でき、依存ゼロ。LunaLabs のツール群の smoke テストにそのまま使える。
2. **expect/assertion エンジンのミニマム版** — `@vitest/expect` のサブセット (toBe/toEqual/deepEqual/toThrow/toMatchSnapshot-lite)。`toEqual` の構造比較 (asymmetric matcher 対応) と `toThrow` のエラー条件判定が核。+ 差分表示 (簡易 diff)。node:assert の deepStrictEqual を土台に Jest 互換 API の薄いラッパとして実装可能。
3. **(発展) Module mock の hoist +差し替え** — `vi.mock` 相当を Node の `module.register` (Node 22+) フックで実装する案。Vitest は Vite plugin で transform するが、loader フックで差し替える別解がある。優先度は低め。

## 出典 (URL・commit・ファイルパス)

1. https://github.com/vitest-projects/software/vitest (commit `69e6369f64455b4d78a6338521bbfc5fdb909af0` = 本解析での HEAD; upstream HEAD `5c95521730bbc58ab20052f7ff807c29a8fbeb65`, 2026-10-10)
2. `LICENSE` (MIT, "Copyright (c) 2021-Present VoidZero Inc. and Vitest contributors")
3. `package.json` (version 5.0.3, engines node ^22.12.0 || ^24.0.0 || >=26.0.0)
4. `pnpm-workspace.yaml` (catalog: vite 8.0.11, chai ^6.3.0, birpc ^4.2.0, tinyspy ^4.0.6 等)
5. `packages/vitest/package.json` (peerDeps vite ^6.4.0 || ^7.0.0 || ^8.0.0; deps chai / @vitest/mocker / tinyglobby / birpc)
6. `packages/vitest/src/node/core.ts` (`start()` / `runTestSpecifications` / `_testRun` / `report`)
7. `packages/vitest/src/node/pool.ts` (`createPool`, `executeTests`, shard 分岐、NODE_COMPILE_CACHE 無効化)
8. `packages/vitest/src/node/pools/pool.ts` および `pools/workers/{threadsWorker,forksWorker}.ts` (worker_threads / child_process.fork)
9. `packages/vitest/src/runtime/rpc.ts` および `packages/vitest/src/types/rpc.ts` (birpc, RuntimeRPC の fetch/onCollected/onTaskUpdate 等)
10. `packages/vitest/src/node/pools/rpc.ts` (`createMethodsRPC`、`_transformService.fetch` による Vite DevEnvironment 利用、fetchWarmModules/prewarmModuleGraph)
11. `packages/vitest/src/runtime/runBaseTests.ts` / `runtime/runner/{collect,run}.ts` (収集と実行の本体)
12. `packages/vitest/src/runtime/workers/base.ts` (setupChaiConfig、experimental.viteModuleRunner: false 時の NativeModuleRunner 分岐)
13. `packages/vitest/src/node/watcher.ts` (`this.vitest.vite.watcher` 再利用)
14. `packages/vitest/src/node/vite.ts` (`createServer` ラップ、isFileServingAllowed)
15. `packages/expect/src/{index.ts,jest-expect.ts,jest-extend.ts,chai-style-assertions.ts}` (chai 再輸出と chai `use` プラグイン登録)
16. `packages/vitest/src/integrations/chai/config.ts` (`setupChaiConfig`)
17. `packages/mocker/src/node/hoistMocksPlugin.ts` (plugin 名 `vitest:mocks`、vi.mock 巻き上げ transform)
18. `packages/coverage-v8/package.json` および `src/provider.ts` (@bcoe/v8-coverage, ast-v8-to-istanbul, @vitest/istanbul-lib-coverage/report)
19. `packages/vitest/src/node/printError.ts` / `src/node/reporters/` (reporter 一覧: default/verbose/dot/json/junit/html/blob/github-actions 等)
20. `packages/ui/node/index.ts` および `packages/vitest/src/api/check.ts` (API token、`crypto.timingSafeEqual`)
21. `SECURITY.md` (threat model、in-scope/out-of-scope の例示)
22. https://api.github.com/advisories/GHSA-2h32-95rg-cppp (CVE-2026-47428, otelCarrier XSS)
23. https://api.github.com/advisories/GHSA-8gvc-j273-4wm5 (CVE-2025-24963, __screenshot-error 経路参照)
24. https://api.github.com/repos/vitest-projects/software/vitest/commits/main (HEAD 日時 2026-10-10T08:16:16Z)

## 確信度 (high/medium/low) と未検証事項

- **high**: バージョン 5.0.3 / MIT / engines・peer 依存 / モノレポ構成 / pool の 4 種別と自前 Pool / birpc RPC の関数名 / Vite dev server・module runner・watcher の再利用 / expect と chai の関係 / hoistMocks plugin の存在と方式 / coverage v8/istanbul の依存関係 / 2 件の GHSA (CVE・影響バージョン・修正バージョン)。
- **medium**: upstream HEAD との差分が実運用に与える影響 (本解析は 1 commit 古いツリーを見た)。UI の WebSocket 周り (クライアント実装のみ確認、サーバ側の WS ハンドシェイクは未精読)。`@vitest/browser` の webdriverio/playwright provider の内部。
- **未検証事項**: 実測ベンチマーク (Jest/自前ランナーとの速度比較は行っていない — clone は取得したが install/test は実行していない)。LunaLabs 側の既存テスト資産の有無と移行対象範囲。Vite 8.0.11 との実挙動 (peer レンジ対応は package.json 上の事実)。native module runner (`experimental.viteModuleRunner: false`) の完成度。

## 次アクション

1. [提案] LunaLabs の TS/JS ツール群に対し、`vitest@5` + `@vitest/coverage-v8` の最小構成を試験導入 (1 プロジェクトで 1 週間の試行) し、watch/coverage/CI reporter (junit or json) の実用性を評価する。
2. [提案] browser モードの要否を別途判定 (webui の DOM テストが必要か)。必要なら `@vitest/browser` + playwright を試験導入。ただし API は localhost 限定運用を規程化。
3. [提案] クリーンルーム検証候補として「最小テストランナー」(15 の 1) を 1 本実装し、Vitest の API サブセット (test/describe/hook/timeout/only/skip 程度) との等価性を Fixture テストで確認する。依存ゼロ・Node 22+ 前提で LunaLabs のツール群へ組み込み可能。
4. [提案] 上記 15-2 (expect ミニマム版) はランナーと合わせて段階的に。snapshot は将来課題でよい。
5. 追加調査が必要な場合: benchmark 取得、Jest との並列比較、Vitest 5 の migration guide (docs/) の精読。


