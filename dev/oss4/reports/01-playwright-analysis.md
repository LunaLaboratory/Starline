# 01-playwright-analysis

- カテゴリ: A
- 対象: microsoft/playwright @ 1.65.0-next (main, commit `d9f2fd3e2232ace8e317a84eda6cb86e25bcf49c`) / 最新安定版 v1.64.0 (2026-10-07 リリース) / <https://github.com/microsoft/playwright>
- 実施日: 2026/10/11 (JST)
- 実行者: subagent-kagerou-A-01 (カテゴリA・3回目の再投入)

## 要約 (3行以内)

1. Playwright はブラウザ自動化ライブラリとテストランナーを単一モノレポへ統合した TypeScript プロジェクトで、全パッケージ Apache-2.0、contributors 470・月次リリースと保守は極めて健全。
2. アーキテクチャは「クライアント(JSON-RPC over WebSocket/pipe) とサーバ(dispatcher層) の分離」＋「ブラウザ別プロトコル(Chromium=CDP / Firefox=Juggler / WebKit=独自＋BiDi 系)」、selector はブラウザ内 injected スクリプトが評価する。
3. 既知脆弱性は最新版では解消済み (CVE-2025-59288 は <1.55.1、MCP の DNS Rebinding CVE-2025-9611 は別パッケージ @playwright/mcp <0.0.40)。LunaLabs の管理画面 E2E・認証フロー試験には素の採用＋薄いラッパ統合が最適と判断。

## 詳細

### 0. 取得方法と clone の状態

- 【事実】clone は `git clone --depth 1 --filter=blob:none` を指定して `C:\Users\neko-\AppData\Local\Temp\opencode\playwright` へ取得する手順だったが、**作業開始時点でディレクトリが既存**（前回の再投入試行の残り）だった。`rm -rf` は禁止のため削除せず、内容の妥当性を確認して再利用した。
- 【事実】`.git/HEAD` = `ref: refs/heads/main`、`.git/shallow` = `d9f2fd3e2232ace8e317a84eda6cb86e25bcf49c`。ルート `package.json` は `"name": "playwright-internal", "version": "1.65.0-next"`（private, engines node>=20, license Apache-2.0）。主要ディレクトリ (packages/, tests/, docs/, browser_patches/, utils/) が全て存在。
- 【推測】残存 clone が不完全である可能性は低い（ファイルツリーと package.json が整合）。ただし深掘りしていないファイルの欠損は否定できない（後述の未検証事項）。
- 【事実】git コマンドは `clone` 試行と `git --version` 以外一切実行していない（add/commit/push/checkout/stash 等は禁止のため）。commit ハッシュは `.git/shallow` の read で取得。

### 1. モノレポ構成

【事実】`packages/` 配下（17 パッケージ、すべて `package.json` に `"license": "Apache-2.0"` を確認したものは以下の 5 つ＋ NOTICE/サードパーティ通知）：

| パス | パッケージ名 | 役割 |
|---|---|---|
| `packages/playwright-core` | `playwright-core` | 中核。ブラウザ制御のサーバ実装＋プロトコル実装（CDP/Juggler/WebKit/BiDi） |
| `packages/playwright` | `playwright` | 公開 API facade。**テストランナー本体のソースもここに集約**（`src/runner`, `src/worker`, `src/matchers`, `src/reporters`, `src/plugins`, `src/mcp`, `src/loader`, `src/cli`, `src/common`, `src/transform`） |
| `packages/playwright-test` | `@playwright/test` | `playwright` への依存のみの再公開パッケージ（`dependencies: { "playwright": "1.65.0-next" }`、`exports["."] -> index.js`）。旧来の `packages/playwright-test/src/` は**もう存在しない** |
| `packages/playwright-client` | `@playwright/client` | "A thin client for Playwright"（private）。`playwright-core` 依存 |
| `packages/playwright-browser-chromium` / `-firefox` / `-webkit` | `@playwright/browser-*` | ブラウザ自動インストール用ラッパ（`install` スクリプトで `registry.installBrowsersForNpmInstall` を呼ぶ） |
| `packages/playwright-chromium` / `-firefox` / `-webkit` | `playwright-{chromium,firefox,webkit}` | ブラウザ別エントリポイント |
| `packages/{injected,isomorphic,protocol,utils}` | (private) | ブラウザ内注入スクリプト / ブラウザ・Node 両渡りコード / プロトコル型 / ビルドユーティリティ |
| `packages/{trace-viewer,html-reporter,dashboard,web,extension,recorder}` | (private) | トレース GUI / HTML レポート / ダッシュボード / docs サイト / 拡張 / レコーダー |

- 【事実】テストランナーの主要ソース: `packages/playwright/src/runner/{testRunner,tasks,taskRunner,dispatcher,workerHost,testServer}.ts`、`packages/playwright/src/worker/{workerMain,fixtureRunner,testInfo,testTracing}.ts`、`packages/playwright/src/loaders`…（実際は `src/loader/`）、`src/cli/`。
- 【事実】各 `src/` に `DEPS.list` が置かれており、レイヤ違反を検出すべく import 制約を機械管理している痕跡（内容精査は未実施=推測）。
- 【事実】`browser_patches/` は Chromium/WebKit/Firefox への patch 置き場（フォークビルド用。深掘りは未実施）。

### 2. アーキテクチャ: クライアント/サーバ分離とブラウザプロトコル

- 【事実】`packages/playwright-core/src/` は `client/`・`server/`・`common/`・`entry/`・`remote/`・`tools/` に分かれ、クライアント API（例: `client/locator.ts`, `client/page.ts`, `client/connection.ts`）はチャンネル経由でサーバ側の Dispatcher（`server/dispatchers/`）を操作する。プロトコル定義は `server/channels.d.ts`。
- 【事実】トランスポートは `client/jsonPipe.ts`・`client/pipeTransport.ts`・`server/pipeTransport.ts`。ローカルはプロセス間 pipe、リモートは WebSocket（`browserServerImpl.ts`, `remote/`）。
- 【事実】ブラウザ別プロトコル実装: `server/chromium/`（`crConnection.ts`, `crDevTools.ts` = Chrome DevTools Protocol）、`server/firefox/`（`ffConnection.ts` = Juggler。`firefox/protocol.d.ts`）、`server/webkit/`（`wkConnection.ts`。`webkit/protocol.d.ts`）、`server/bidi/`（`bidiChromium.ts`, `bidiFirefox.ts`, `bidiOverCdp.ts` 等 = WebKit BiDi/W3C BiDi 系の実装）。`server/android/`・`server/electron/` もある。
- 【事実】ブラウザダウンロード機構: npm install 時に `@playwright/browser-*` の `install.js` が `registry.installBrowsersForNpmInstall(['chromium','chromium-headless-shell','ffmpeg'])` を実行。`server/registry/index.ts` に CDN ミラーの実体: `https://cdn.playwright.projects/software/dbazure/download/playwright`, `https://playwright.download.prss.microsoft.com/dbazure/download/playwright`, `https://cdn.playwright.dev`。ダウンロードは `oopDownloadBrowserMain.ts` による別プロセス実行、SHA-1 検証（`calculateSha1`）、ロック（`lockfile`）、システム依存インストール（`server/registry/dependencies.ts`）。
- 【推測】ダウンロード URL は CDN ホスト名で、証明書検証は Node 既定の TLS 検証に従う（現行は安全側。後述 CVE 節参照）。

### 3. 制御フロー (テスト実行 → locator → action → assertion)

【事実】ファイルを読んで確認した経路:

1. **CLI/起動**: `playwright/src/program.ts`（CLI parse）→ `runner/testRunner.ts` → `runner/tasks.ts`（`loadUtils.loadTestList`, `createRootSuite`, TestGroup 生成、`createTestGroups.shuffleTestGroups`）。
2. **ロード**: テストファイルは別プロセス（`runner/loaderHost.ts`, `loader/loaderMain.ts`, `transform/` の Babel 変換）でロードされ、suite ツリーは IPC（`common/ipc.ts`）で返す。
3. **実行スケジューリング**: `runner/dispatcher.ts` の `Dispatcher` が `_workerSlots`（worker スロット）と `_queue: TestGroup[]` を持ち、`_workerLimitPerProjectId` でプロジェクト別上限、locks（`_heldLocks`）で直列化ジョブを制御。各スロットの `WorkerHost` がワーカープロセスを fork。
4. **ワーカ内**: `worker/workerMain.ts` → `worker/fixtureRunner.ts` が `common/fixtures.ts` の `FixturePool`（scope は `'test'|'worker'`、auto/option/deps/super override を持つ）→ `testType.ts`（test ビルダ）→ `common/test.ts` の Suite/TestCase 構造。
5. **Locator/アクション**: `client/locator.ts` → サーバ `server/frames.ts`・`server/frameSelectors.ts` → `server/input.ts`（actionability: visible/enabled/stable 等の待機）→ ブラウザ内評価は `packages/injected/src/injectedScript.ts` 経由。`client/timeoutSettings.ts` が auto-waiting の時間制御。
6. **記録/レポート**: `worker/testInfo.ts`（TestResult/TestStep 生成）→ `worker/testTracing.ts` + `server/trace/recorder/tracing.ts`（`server/trace/recorder/snapshotter.ts` で DOM snapshot）→ `runner/reporters.ts`・`src/reporters/base.ts` の Reporter インターフェース。

### 4. 並列実行モデル (workers)

- 【事実】並列度の既定は `common/config.ts` L111: `workers: resolveWorkers(takeFirst(..., userConfig.workers, '50%'))` — 既定は **CPU の 50%**。debug/pause 時は 1 に固定。`resolveWorkers` は `%` 文字列または数値を受け付け、正の整数のみ許可（L231-251）。
- 【事実】`Dispatcher` は「worker slot の配列 + 未実行 TestGroup キュー」モデル。プロジェクトごとの `workers` 上限を `_workerLimitPerProjectId` で保持（dispatcher.ts L40, L55-58）。job に `locks` が付く場合（例: リソース競合テスト）は `_findFirstJobToRun` が lock 保持状況を見て直列化する。
- 【事実】スケジューリング単位は「テストファイル」ではなく **TestGroup**（`runner/testGroups.ts`, `createTestGroups`/`shuffleTestGroups`）。同一グループ内は同一ワーカーで連続実行され、グループがジョブとしてキューイングされる（tasks.ts の `ProjectWithTestGroups.testGroups: TestGroup[]`）。
- 【推測】フェーズ概念（`Phase = { dispatcher, projects }`、setup→tests→teardown の順序制御）と dependent projects（`projectUtils.buildDependentProjects`）があり、teardown は maxFailures 後も継続する（dispatcher.ts L44 コメント）。
- 【事実】ワーカーは fork された子プロセス（`workerProcessEntry.ts`, `processHost.ts` で管理）。クラッシュ時は processHost が exit データを回収。

### 5. 主要データ構造・独自プロトコル・トレース形式

#### 5.1 プロトコル定義

- 【事実】`server/channels.d.ts` がクライアント↔サーバのプロトコル型定義。`server/dispatchers/` と `client/channelOwner.ts` が双方向にマッピングされる。
- 【事実】`injected` パッケージ（`packages/injected/src/`）はブラウザに **inject されるスクリプト群**（`injectedScript.ts`, `selectorEvaluator.ts`, `selectorGenerator.ts`, `roleSelectorEngine.ts`, `xpathSelectorEngine.ts`, `ariaSnapshot.ts`, `clock.ts`, `consoleApi.ts`, `webAuthn.ts`, `webMCP.ts`, `utilityScript.ts` 等）。これが DOM 操作の実体。

#### 5.2 Trace 形式

- 【事実】トレース書込: `server/trace/recorder/tracing.ts`。`const version: trace.VERSION = 10;` — **トレーススキーマの現行バージョンは 10**。
- 【事実】トレースモデル: `packages/isomorphic/trace/trace.ts`, `traceModel.ts`, `entries.ts`, `traceLoader.ts`, `traceModernizer.ts`, `snapshotRenderer.ts`, `snapshotStorage.ts`。`entries.ts` の型が「Viewer↔SW 間で受け渡すエントリ構造」（`ContextEntry`, `ActionEntry`, `trace.ResourceSnapshot`, `trace.ScreenshotTraceEvent`, `trace.AriaSnapshotTraceEvent`, `trace.VideoTraceEvent`, `trace.ErrorTraceEvent` 等）。
- 【事実】後方互換: `versions/traceV3.ts` 〜 `traceV10.ts` が存在（古いトレースを逐次 modernize）。
- 【事実】Trace Viewer の入力: **ZIP ファイル**。`packages/trace-viewer/src/sw/traceLoaderBackends.ts` が `@zip.js/zip.js` の `HttpReader` で zip を読み（Dropbox URL は dl.dropboxusercontent へ書き換え）、`sw/traceLoaderBackends.ts` の `ZipTraceLoaderBackend`。SW = Service Worker（`sw-main.ts`, `sw/progress.ts`）。UI は React（`ui/*.tsx`、`workbench.tsx`, `snapshotTab.tsx`, `networkTab.tsx`, `timeline.tsx`, `filmStrip.tsx`, `callTab.tsx`, `actionList.tsx`, `uiMode*.tsx`）。
- 【事実】HAR も独自実装（`server/har/`, `isomorphic/trace/versions/har.ts`）。

### 6. リバースエンジニアリング: selector エンジンの意味論

- 【事実】内蔵エンジン一覧（`server/selectors.ts` L32-48、Class Selectors のコンストラクタ）: `css, css:light, xpath, xpath:light, _react, _vue, text, text:light, id, id:light, data-testid, data-test-id, data-test, nth, visible, internal:control, internal:has, internal:has-not, internal:has-text, internal:has-not-text, internal:and, internal:or, internal:chain, role, internal:attr, internal:label, internal:text, internal:role, internal:testid, internal:describe, aria-ref, aria-template`。`_react`/`_vue` のみ main world 実行（L49-51）。testId 属性名は既定 `data-testid`（L53）。
- 【事実】エンジン登録 API: `Selectors.register(engine: channels.SelectorEngine)`（L58、名前は `^[a-zA-Z_0-9-]+$`）。＝**独自 selector エンジンを Node 側から差し込める拡張点**。
- 【事実】ブラウザ側評価: `packages/injected/src/selectorEvaluator.ts` の `SelectorEvaluatorImpl`。`SelectorEngine` インターフェースは `matches?(element, args, context, evaluator)` / `query?(context, args, evaluator)` の 2 メソッド（L40-43）。`QueryContext = { scope, pierceShadow, originalScope }`（L28-34）。shadow DOM 貫通（pierce）とスコープ拡張を持つ。
- 【事実】キャッシュ: `_cacheQueryCSS`, `_cacheMatches`, `_cacheQuery`, `_cacheMatchesSimple`, `_cacheMatchesParents`, `_cacheCallMatches`, `_cacheCallQuery` の 7 種（L49-55）— DOM クエリ再評価コストの削減。
- 【事実】テキストマッチは `selectorUtils.ts` の `elementText`（空白正規化: `normalizeWhiteSpace`）、可視判定は `domUtils.ts` の `isElementVisible`、`parentElementOrShadowHost`。text エンジンは `layoutSelectorUtils.ts` の `layoutSelectorScore` でスコアリング（最良一致要素の選択）。
- 【事実】パーサは `@isomorphic/selectorParser`（`packages/isomorphic/selectorParser.ts`）と `cssParser.ts`/`cssTokenizer.ts`。`parseSelector` / `stringifySelector` / `visitAllSelectorParts`。
- 【事実】ARIA role: `injected/src/roleSelectorEngine.ts` + `roleUtils.ts`。aria snapshot: `ariaSnapshot.ts` + `ariaSnapshotDistiller.ts`（YAML 形式の aria ツリー生成・`docs/src/aria-snapshots.md`）。
- 【推測】`internal:has` 等の `internal:` 接頭辞はユーザー非公開の合成セレクタで、`selectorGenerator`（`injected/selectorGenerator.ts`, `isomorphic/locatorGenerators.ts`）がレコーダー/Codegen でセレクタ文字列を組み立てる際に使う内部言語と解される。

#### 6.1 トレース入力形式（解析まとめ）

- 【事実】`.trace` は zip で、SW が `traceLoader.ts` の `TraceLoader` + `traceModel.ts`（`TraceModel` に ContextEntry/ActionEntry/index 化）を構築。UI は SW に `postMessage` でエントリ取得。**ZIP + エントリ名ベース + ContextEntry 1 件 + ActionEntry 配列 + 添付（screenshot/video/aria snapshot/har）** がデータ構造の骨格。
- 【未検証】zip 内エントリの完全なファイル名一覧（例: `trace.trace`, `trace.network`, `trace.stacks`, resources）は精査していない。`isomorphic/trace/traceLoader.ts` に定義があると推測（low）。

### 7. 拡張ポイント

| 拡張点 | 場所 | 内容 |
|---|---|---|
| Fixtures | `playwright/src/common/fixtures.ts`, `testType.ts` | `test.extend`, scope=`test`/`worker`, auto fixture, option fixture（config から注入）、`super` override |
| Reporters | `playwright/src/reporters/` | `base.ts`（インターフェース）、`reporterV2.ts`。内蔵: `list`, `dot`, `line`, `json`, `junit`, `html`, `github`, `blob`, `merge`, `perfetto`, `coverage`, `empty` |
| Plugins | `playwright/src/plugins/` | `webServerPlugin.ts`（`webServer` オプション）、`gitCommitInfoPlugin.ts`（`metadata.git`） |
| MCP | `playwright/src/mcp/test/` | `plannerTools.ts`, `generatorTools.ts`, `browserBackend.ts`, `testBackend.ts` — 自然言語からのテスト生成（エージェント連携） |
| Selector engines | `server/selectors.ts` register / `injected/selectorEvaluator.ts` | 独自セレクタエンジン |
| Config | `common/configLoader.ts`, `common/config.ts` | TS/JS config、projects、`use` オプション、workers、`reporter` 配列 |
| Trace Viewer | `packages/trace-viewer/` | SW + React のため単体差し替えも技術的には可能（推測） |

### 8. ライセンス (LICENSE 実物確認済み)

- 【事実】`LICENSE`（ルート、202 行を全確認）= Apache License Version 2.0 完全版。Appendix に:
  `Portions Copyright (c) Microsoft Corporation.` / `Portions Copyright 2017 Google Inc.`。`registry/index.ts` のヘッダも `Copyright 2017 Google Inc. All rights reserved.` + `Modifications copyright (c) Microsoft Corporation.`（Puppeteer 由来の遺伝）。
- 【事実】確認した `package.json` の `license` フィールドは**すべて Apache-2.0**: ルート (`playwright-internal`), `playwright`, `playwright-test`, `playwright-client`, `playwright-browser-chromium`。
- 【事実】`NOTICE` ファイルがルートに存在（Apache-2.0 4(d) の帰属保持要件に対応）。`packages/playwright/ThirdPartyNotices.txt` も存在。
- 【事実】Snyk DB の記載: `playwright-core` のライセンスは `Apache-2.0 >=0.9.18` / `ISC >=0.0.0 <0.9.18`（0.9.18 未満は ISC だった歴史）。
- 【提案】LunaLabs が**内部利用（テスト実行）のみ**なら Apache-2.0 の義務は発生しない。バイナリ/成果物を外部再頒布する場合のみ、LICENSE・NOTICE の保持と変更ファイルの明示が必要。SaaS として提供する場合も Playwright 自体を頒布しない限り契約は生じない（＝ copyleft ではない）。

### 9. 保守状況

- 【事実】GitHub REST API（2026-10-10 取得, `api.github.com/repos/microsoft/playwright`）: stars 97,421 / forks 6,576 / open issues 181 / created 2019-11-15 / pushed 2026-10-10T04:39Z / language TypeScript / license Apache-2.0 / default branch main。
- 【事実】リリース履歴（同 API, releases）: v1.59.1 (2026-04-01), v1.60.0 (05-11), v1.61.0 (06-15), v1.61.1 (06-23), v1.62.0 (07-24), v1.62.1 (07-30), v1.63.0 (09-04), **v1.64.0 (2026-10-07)**。= おおむね月次。カナリアは日次（`1.65.0-alpha-2026-10-10` 等が Snyk に出現）。
- 【事実】Snyk DB（2026-10-11 時点のページ）: Package Health Score 97/100、"security: No known security issues", maintenance Healthy、Maintainers 5、**Contributors 470**、weekly downloads 96.3M、Open Issues 149 / Open PR 18、Latest version 1.64.0。
- 【事実】`SECURITY.md` がルートに存在（脆弱性報告ポリシー）。
- 【判断】保守は**極めて健全**。Microsoft フルタイム团队＋470 contributors。LunaLabs が依存して良い水準。

### 10. 既知の脆弱性パターン (一次資料で確認できた範囲)

- 【事実】**CVE-2025-59288 / GHSA-7mvr-c777-76hp**: "Playwright downloads and installs browsers without verifying the authenticity of the SSL certificate"（Severity High, CVSS v4 ベクトル付き、公開 2025-10-14）。OSV の affected ranges: npm `playwright` — introduced 0 / **fixed 1.55.1**。fix は PR microsoft/playwright#37532 / commit `72c62d840247d9defd87c6beb0344d456794b570`（NVD/SocketDev 参照）。→ 現行 1.65.0-next（=1.64.0 以降）は**影響外**。インストール経路の TLS 検証が要件。
- 【事実】**CVE-2025-9611 / GHSA-6fg3-hvw7-2fwq**: "Microsoft Playwright MCP Server vulnerable to DNS Rebinding Attack"（High、公開 2026-01-07）。affected: npm `@playwright/mcp` — introduced 0 / fixed 0.0.40。**重要**: これは別リポジトリ `microsoft/playwright-mcp` の話。本 clone 内の `packages/playwright/src/mcp/test/*` はテスト生成用 MCP ツール（runner 統合）であり、**同一物ではない**（混同注意）。
- 【事実】GitHub Advisory Database で `query=playwright ecosystem:npm` は 21 件。多くは下流消費者（OneUptime GHSA-jw8q-gjvg-8w4q 等 "exposed Playwright browser object"、Flowise GHSA-r4hh-pcgx-j5r2、OpenClaw GHSA-w8g9-x8gx-crmm）または他ツール（@vitest/browser GHSA-p63j-vcc4-9vmv 等）。**パターン**: Playwright ブラウザオブジェクトを HTTP サービスに露出させると RCE 相当になる（`browser` オブジェクトは Node API を実行できるため）。
- 【事実】Snyk: playwright-core の脆弱性は「1 total、ただし最新 1.64.0 には none」— 過去 1 件が CVE-2025-59288 に相当と推測。
- 【観察/推測】本 clone の `server/fetch.ts` に `options.rejectUnauthorized = false` の分岐が存在するが（L239-241, L482-484）、これは APIRequestContext の `ignoreHTTPSErrors` ユーザー設定の反映で、既定は true（コメント: "rejectUnauthorized = undefined is treated as true in Node.js 12"）。ブラウザダウンロード経路（`registry/`）には `rejectUnauthorized: false` は無し（grep で確認）。＝ダウンロード経路は現行安全。

### 11. LunaLabs での用途適性 (management/webui・エージェント運用画面の E2E 試験、認証フロー試験)

- 【推測】適性は**高い**。理由:
  1. management/webui の E2E に必要な要素（Locator + auto-waiting + trace viewer による失敗解析 + 並列実行）が全部入りで、テストランナーまで同一パッケージに統合されている（外部ランナー選定が不要）。
  2. 認証フロー試験: `storageState`（認証状態の保存・再利用。`docs/src/auth.md` が存在）でログイン処理を 1 回に集約可能。fixtures で `page`/`context` をラップすれば「認証済みコンテキストを各テストに注入」できる。
  3. API 試験とブラウザ試験の統合: `server/fetch.ts`（APIRequestContext）で API 側の検証も同一コードベースに書ける。
  4. エージェント運用画面: `src/mcp/test/`（planner/generator tools）＋ `recorder/`（`server/recorder.ts`）で「自然言語→テスト生成→実行」の導線がOSS内に既にある。LunaLabs のエージェントが試験を自己生成する用途に接続可能。
- 【推測】実機 Raspberry Pi (alice-server, Ubuntu 24.04 aarch64, node 24) との相性: arm64 向けブラウザビルドは提供されている（`isOfficiallySupportedPlatform` / `hostPlatform` の存在から）。必要システムライブラリは `npx playwright install-deps` で入るが、**sudo が必要**（AGENTS.md の厳格制約に抵触するため、人間実行 or 起動元セッション判断が必要）。 chromium-headless-shell なら GUI 依存を削減可能。
- 【リスク/懸念事项】
  1. インストール容量: chromium + ffmpeg で数百 MB（`agents/temp/` ではなく永続領域 or CI キャッシュ）。
  2. 本環境の Windows コンソールは cp932 — テスト名・レポートの日本語は ASCII 化または locale 設定が必要（Windows シェル注意事項と整合）。
  3. 並列 worker の既定は CPU 50% — CI では明示的に `workers: N` を指定すべき。
  4. MCP サーバーを LAN に露出させる場合、CVE-2025-9611 のパターン（DNS rebinding）対策として bind 先 127.0.0.1 固定・Host 検証が必須。
- 【提案】統合方針: 素の `@playwright/test` を LunaLabs の `projects/software/e2e/`（もしくは webui パッケージ配下）に導入し、共通部分は「薄いラッパ（fixtures と 1 つの設定ファイル）」に留める。Playwright の内部（client/server 分離やプロトコル）に LunaLabs のロジックを混ぜない。レポートは内蔵 HTML reporter をそのまま使い、独自 viewer は作らない。

### 12. 統合工数見積 (提案・実測ではない)

| 作業 | 見積 (人時) | 確信度 |
|---|---|---|
| `@playwright/test` セットアップ＋設定（projects, reporters, baseURL, storageState） | 3-5h | medium |
| 認証フロー試験ひな形（login fixture + 3 パス） | 4-8h | medium |
| management/webui の E2E 試験 10 本 | 2-4 日 | low |
| CI 連携（GitHub Actions or 実機 runner、browser cache） | 1-2 日 | medium |
| 任意: エージェント（MCP）連携で試験自動生成 | 2-3 日 | low |
| 合計的最小導入（セットアップ＋認証＋主要 5 シナリオ＋CI） | 約 5-7 人日 | low |

代替案比較: **Puppeteer**（ランナー無し・並列制御は自前）、**Cypress**（同一オリジン制約・マルチタブ弱い）、**Selenium/WebDriver**（BiDi でモダン化したが API は旧態）、**WebdriverIO**（ランナー別体型）、**@vitest/browser**（Vitest 統合。ただし 2026 年に Critical advisory 2 件: GHSA-p63j-vcc4-9vmv / GHSA-g8mr-85jm-7xhm）。管理画面 E2E＋認証フローという要件では Playwright が最も要件一致。

### 13. 委譲先候補 (クリーンルームリライト可能モジュール)

1. **`packages/isomorphic/selectorParser.ts` + `cssParser.ts` + `cssTokenizer.ts`**（最推奨）
   - 理由: 純粋関数（DOM 非依存・Node 非依存）、入力=文字列、出力=AST/トークン列という境界が明確、テストケース生成が容易、Playwright の DSL（`css=...`, `text=...`, `internal:has(...)`）を Lang で再実装する演習題材として最適。依存ツリーが `isomorphic` 内に閉じている。
2. **`packages/isomorphic/trace/` のデータ構造部**（`entries.ts`, `trace.ts`, `versions/traceV*.ts`）
   - 理由: スキーマ＋バージョン modernize ロジック（V3→V10）のみで、I/O を持たない。トレース形式の後方互Compat 設計を学べる。
3. **`packages/isomorphic/` の小ユーティリティ群**（`semaphore.ts`, `timeoutRunner.ts`, `lruCache.ts`, `multimap.ts`, `rtti.ts`, `urlMatch.ts`, `stringUtils.ts`）
   - 理由: 1 ファイル＝1 責務で、クリーンルーム実装の単体テストが書きやすい。Lang の標準ライブラリ充実にも直結。
- 【注意】Apache-2.0 は派生物作成を法的に許可する（LICENSE・NOTICE 保持、変更明示のみ）。クリーンルームリライトは「ライセンス義務からの回避」ではなく「独自実装の学習・検証」が目的。

> 追記 (2026/10/11 JST, subagent-kagerou-A-01, 仕上げ再投入): 以下の 14-17 節は既存 0-13 節の内容を保持したままの追加調査。既存の出典・確信度・次アクションは末尾に変更なく維持している。

### 14. 追加調査: frameworks / expect / reporters / trace viewer

#### 14.1 `frameworks/` は 1.65.0-next 時点で存在しない

- 【事実】`packages/playwright/src/` の実ディレクトリは `agents/ cli/ common/ isomorphic/ loader/ matchers/ mcp/ plugins/ reporters/ runner/ transform/ worker/` の 12 個（glob で確認）。**`frameworks/` は無い**。リポジトリ内を grep しても `frameworks` への言及はヒットしない。
- 【事実】`packages/playwright/src/agents/`（`generateAgents.ts`, `agentParser.ts`）と `packages/playwright/src/isomorphic/` は既存節で未言及の領域。
- 【事実】旧来の `playwright-jest` / `playwright-mocha` / nest アダプタ的なものは本リポジトリに存在しない。ただし `src/matchers/expectLibrary.ts` のヘッダ注記に `Based on https://github.com/jestjs/jest/tree/v30.2.0/packages/expect` とあり、`src/matchers/DEPS.list` に `@jest/expect-utils` / `jest-matcher-utils` / `jest-message-util` が並ぶ。＝ Jest との関係は「テストフレームワークアダプタ」ではなく「expect 実装の移植元」のみ。`matcherHint.ts` にも jest からの mirror 注記あり。
- 【推測】外部テストフレームワーク横断のアダプタは保守対象外となり、自前ランナーへ一本化されたと解される（移除されたバージョンの特定は未確認=low）。

#### 14.2 expect (`matchers/`)

- 【事実】`matchers/expect.ts`: `expectFn.configure({ message, timeout, soft })`（L258-265）、`Object.defineProperty(expectFn, 'soft', ...)`（L269）で soft assertion を提供、`expectFn.poll(actual, { timeout, intervals })`（L275-277、既定 intervals [100, 250, 500, 1000] ms…L453）。`mergeExpects(...)`（L468）でカスタム expect の合成が可能。
- 【事実】soft assertion の実体は matcher result の `softError` フィールド（L94）— 失敗を即 throw せず収集し、テスト終端でまとめて報告する方式。
- 【事実】Playwright 拡張マッチャは `matchers.ts` に集約: `toBeAttached, toBeChecked, toBeDisabled, toBeEditable, toBeEmpty, toBeEnabled, toBeFocused, toBeHidden, toBeInViewport, toBeOK, toBeVisible, toContainClass, toContainText, toHaveAccessible{Description,ErrorMessage,Name}, toHaveAttribute, toHaveCSS, toHaveClass, toHaveCount, toHaveId, toHaveJSProperty, toHaveRole, toHaveText, toHaveTitle, toHaveURL, toHaveValue, toHaveValues, toPass`。aria/screenshot 系は `toMatchAriaSnapshot.ts` / `toMatchSnapshot.ts` に分離（glob でファイル存在確認済み）。
- 【事実】`index.ts` L44 で `expect` を再輸出、L946 で `mergeExpects` を再輸出。期待の反復実行は `@isomorphic/timeoutRunner` の `pollAgainstDeadline`（expect.ts L19 import）が担う。

#### 14.3 reporters

- 【事実】`reporters/base.ts` が共通基盤: `TestSummary` 型（L41-50: `didNotRun / skipped / expected / unexpected / flaky / interrupted / failuresToPrint / fatalErrors`）、`Screen`/`TerminalScreen` 抽象（L59-72、TTY 判定と幅・高さを内包）、既定 TTY 100x40（L74-75）。
- 【事実】現行インターフェースは `reporterV2.ts` の `ReporterV2`。補助として `teleEmitter.ts`（進捗イベント集約）、`internalReporter.ts`、`multiplexer.ts`。
- 【事実】7 節の内蔵 reporters に対応する実ファイルは `list.ts`+`listModeReporter.ts`, `line.ts`, `dot.ts`, `json.ts`, `junit.ts`, `html.ts`, `github.ts`, `blob.ts`, `merge.ts`, `perfetto.ts`, `coverage.ts`, `empty.ts`, `failures.ts` — 全て glob で存在確認済み。
- 【事実】`blob.ts`（CI シャーディングの中核）: `yazl.ZipFile` で zip を構築し、本体は **`report.jsonl`**（L100）。attachments は zip エントリとして同梱（L92-95, L139）。ファイル名は `*-<paddedShardNumber>.zip`（L124-128）、衝突防止に run guid を付与（L135）。`merge.ts` が複数 blob を統合。
- 【推測】CI では「各シャードが blob zip を出力 → `merge-reports` で HTML/JSON に統合」が正式フロー。＝ trace と blob が二大 zip フォーマット。

#### 14.4 trace viewer パッケージ

- 【事実】`packages/trace-viewer/` は独立パッケージ。`src/sw/traceLoaderBackends.ts` が `@zip.js/zip.js` の `HttpReader` で zip を読み、`ZipTraceLoaderBackend` として提供。Service Worker 本体は `src/sw-main.ts`・`src/sw/progress.ts`。UI は React（`ui/workbench.tsx`, `snapshotTab.tsx`, `networkTab.tsx`, `timeline.tsx`, `filmStrip.tsx`, `callTab.tsx`, `actionList.tsx`, `uiMode*.tsx`）。
- 【事実】UI から SW への `postMessage` でエントリを取得（zip の遅延読み出しは SW 側）。
- 【推測】Viewer は Playwright 非利用者へ `.trace` zip を渡すだけで共有・再現できる（結合面が zip 読み出しのみのため）。

#### 14.5 13 節クリーンルーム候補の実在検証（glob）

- 【事実】13 節の候補は全て実在を確認: `packages/isomorphic/selectorParser.ts`, `cssParser.ts`, `cssTokenizer.ts`, `trace/entries.ts`, `trace/trace.ts`, `trace/versions/traceV3.ts`〜`traceV10.ts`, `semaphore.ts`, `timeoutRunner.ts`, `lruCache.ts`, `multimap.ts`, `rtti.ts`, `urlMatch.ts`, `stringUtils.ts`。
- 【追加候補】本追記の調査で見出した追加の差し替え可能モジュール: `packages/playwright/src/reporters/json.ts`（JSON 出力スキーマ。LunaLabs の試験管理基盤への取り込み口）、`packages/isomorphic/codegen/*`（`javascript.ts`, `python.ts`, `java.ts`, `csharp.ts`, `jsonl.ts`, `languages.ts`＝ action 列→多言語コード生成。Lang 対応もこの層の拡張で可能）、`packages/trace-viewer/src/ui/snapshotTab.tsx` + `packages/isomorphic/trace/snapshotRenderer.ts`（DOM スナップショット復元・描画。zip 入力の React 部品なので独自ビューアへ差し替え可能）。

### 15. 追加調査: リバースエンジニアリング観点 (selector 解決・trace JSON 構造)

#### 15.1 selector 解決のデータフロー

- 【事実】selector の意味論評価は **Node 側では行わない**。Node 側（`server/frameSelectors.ts`）は injected script（`packages/injected/src/selectorEvaluator.ts`）を呼び出し、DOM ハンドルなどを受け取る形。RE の主戦場は 2 つ: (a) Node 側の selector 文字列パースと評価タスク分解、(b) injected script 内の DOM 照合ロジック。
- 【事実】Action 直前に毎回 selector を再評価する（auto-waiting の実体）。`client/timeoutSettings.ts` の残時間計算と `server/input.ts` の actionability 待機が組み合わさる。＝「セレクタ文字列 → AST → 部分ごとの query/matches → ハンドル」のパイプラインを押さえれば再実装可能。
- 【事実】`packages/isomorphic/` には parser（`selectorParser.ts`, `cssParser.ts`, `cssTokenizer.ts`, `locatorParser.ts`）と codegen（`locatorGenerators.ts`）が同居。Node/browser 両渡り（isomorphic）なので同一コードでパースとコード生成を共有する。

#### 15.2 trace JSON / zip 構造の骨格

- 【事実】トレースは zip。骨格:
  - `ContextEntry` 1 件 + `ActionEntry` 配列（action 名・パラメータ・開始/終了時刻・エラー・console・network 参照）。`isomorphic/trace/entries.ts` が Viewer↔SW 間の受け渡し型、`traceModel.ts` が Context 単位の index 化（`TraceModel`）。
  - `ResourceSnapshot`（DOM snapshot: html + frame 情報 + viewport）。`AriaSnapshotTraceEvent` / `ScreenshotTraceEvent` / `VideoTraceEvent` / `ErrorTraceEvent` が action に紐づく。
  - ストレージは `trace/snapshotStorage.ts`（zip からの遅延読み出し）、描画は `trace/snapshotRenderer.ts`。
- 【事実】スキーマ version は V10（`server/trace/recorder/tracing.ts` の `const version: trace.VERSION = 10;`）。旧版は `traceModernizer.ts` が `traceV3..V10` を逐次適用して読み出す（既存節 5.2・未検証事項 4 と整合）。

#### 15.3 blob レポート構造（CI 用）

- 【事実】blob = zip + `report.jsonl` + attachments（14.3）。`merge-reports --reporter=html` で統合。CI 連携の RE では `report.jsonl` スキーマが交換フォーマットの中核。JSON reporter（`reporters/json.ts`）は人間向け整形版として併存。

### 16. 総合評価の要約 (LunaLabs E2E 試験基盤として)

- **LICENSE（実物確認済み）**: Apache-2.0 完全版 + `Portions Copyright (c) Microsoft Corporation.` / `Portions Copyright 2017 Google Inc.`（Puppeteer 由来）。`NOTICE`・`packages/playwright/ThirdPartyNotices.txt` あり。LunaLabs が内部利用（試験実行）のみなら義務は実質ゼロ。外部再頒布時のみ LICENSE/NOTICE 保持と変更ファイルの明示が必要。copyleft ではない。
- **保守状況**: contributors 470・おおむね月次リリース・Microsoft フルタイム團隊・Snyk Health 97/100・既知脆弱性は最新版で解消済み（10 節）。極めて健全。
- **LunaLabs 適性**: **高い**（11 節）。管理画面 E2E・認証フロー試験に必要な Locator/auto-waiting/trace viewer/並列実行が全部入りで、ランナーまで同一パッケージ。`storageState` + fixtures でログイン処理を 1 回に集約できる。`src/mcp/test/`（planner/generator tools）は LunaLabs エージェントが試験を自己生成する導線として接続可能。
- **統合工数（提案・実測ではない）**: 最小導入 5-7 人日（12 節の表）。ラッパは薄く（fixtures + 1 設定ファイル）、reporters は内蔵のまま利用し、独自 viewer は作らない。
- **代替案**: Puppeteer（ランナー無し・並列制御は自前）、Cypress（同一オリジン制約・マルチタブ弱い）、Selenium/WebDriver（BiDi でモダン化したが API 旧態）、WebdriverIO（ランナー別体型）、@vitest/browser（Vitest 統合。ただし 2026 年に Critical advisory 2 件）。管理画面 E2E＋認証フロー試験の要件では **Playwright が最も要件一致。採用を推奨**。

### 17. 既知の脆弱性パターン補足 (一次資料で確認できた範囲)

- 【事実】CVE-2025-59288（install 時の TLS 未検証）: 影響 npm `playwright` <1.55.1。現行 1.65.0-next は影響外。対策は「1.55.1 以上に固定」のみで足りる。
- 【事実】CVE-2025-9611（DNS rebinding）: 影響 npm `@playwright/mcp` <0.0.40（別リポジトリ microsoft/playwright-mcp）。LunaLabs の**テスト生成用 MCP**（`src/mcp/test/`）とは別物。MCP サーバーを LAN 露出させる場合、bind 先 127.0.0.1 固定 + Host ヘッダ検証を設計要件に含める。
- 【パターン】GitHub Advisory DB での下流消費者インシデントの多くは「Playwright の browser/context オブジェクトを HTTP サービスやエージェント実行環境に露出」する形（browser オブジェクトは Node API を実行できるため RCE 相当）。LunaLabs では browser オブジェクトを API 境界の外に出さない（内部 fixture スコープに閉じる）ことが最重要防御。
- 【再掲/事実】`server/fetch.ts` の `rejectUnauthorized = false` 分岐は APIRequestContext の `ignoreHTTPSErrors` ユーザー設定の反映で既定は安全側。ダウンロード経路（`registry/`）に `rejectUnauthorized: false` は無し（grep 確認済み）。

## 出典 (URL・commit・ファイルパス)

1. clone（ローカル一次資料）: `C:\Users\neko-\AppData\Local\Temp\opencode\playwright` — commit `d9f2fd3e2232ace8e317a84eda6cb86e25bcf49c` (main, `.git/shallow`)、version `1.65.0-next` (root `package.json`)
2. `LICENSE` (Apache-2.0 全文, "Portions Copyright 2017 Google Inc.") / `NOTICE` / `SECURITY.md`
3. `packages/playwright-core/src/server/selectors.ts` L32-53（内蔵セレクタエンジン一覧・登録 API）
4. `packages/injected/src/selectorEvaluator.ts` L28-55（`SelectorEngine` インターフェース・QueryCache）
5. `packages/playwright/src/common/config.ts` L111, L231-251（workers 既定 50%・resolveWorkers）
6. `packages/playwright/src/runner/dispatcher.ts` L35-58（worker slot/queue・project 上限）、`runner/tasks.ts` L45-54、`runner/testGroups.ts`、`runner/workerHost.ts`、`worker/fixtureRunner.ts`
7. `packages/playwright/src/common/fixtures.ts` L26-55（FixtureRegistration・scope）
8. `packages/playwright-core/src/server/trace/recorder/tracing.ts` L59（`const version: trace.VERSION = 10`）
9. `packages/isomorphic/trace/entries.ts` L22-45（ContextEntry 構造）、`packages/isomorphic/trace/versions/`（V3-V10）
10. `packages/trace-viewer/src/sw/traceLoaderBackends.ts` L26-47（zip.js HttpReader・Dropbox 書換）
11. `packages/playwright-chromium/install.js` L20-27（`installBrowsersForNpmInstall(['chromium','chromium-headless-shell','ffmpeg'])`）
12. `packages/playwright-core/src/server/registry/index.ts` L47-51（CDN ミラー）、`registry/browserFetcher.ts` L80-104（別プロセス DL）
13. `https://api.github.com/repos/microsoft/playwright` （stars/forks/open issues/license/pushed_at）
14. `https://api.github.com/repos/microsoft/playwright/releases?per_page=8` （v1.59.1〜v1.64.0 の日付）
15. `https://security.snyk.io/package/npm/playwright-core` （health 97/100, contributors 470, weekly downloads 96.3M, no known issues）
16. `https://github.com/advisories?query=playwright+ecosystem%3Anpm` （21 advisories 一覧）
17. `https://api.osv.projects/software/v1/vulns/GHSA-7mvr-c777-76hp` （CVE-2025-59288, affected playwright <1.55.1, fix PR #37532）
18. `https://api.osv.projects/software/v1/vulns/GHSA-6fg3-hvw7-2fwq` （CVE-2025-9611, @playwright/mcp <0.0.40）
19. `packages/playwright/src/reporters/base.ts`, `packages/playwright/src/plugins/{webServerPlugin,gitCommitInfoPlugin}.ts`, `packages/playwright/src/mcp/test/*.ts` （拡張点）

## 確信度 (high/medium/low) と未検証事項

| 主張 | 確信度 |
|---|---|
| モノレポ構成・パッケージ名・ライセンス Apache-2.0 | high（package.json 実物） |
| クライアント/サーバ分離・ブラウザ別プロトコル・トレース v10・workers 50% | high（ソース実物） |
| selector エンジン意味論・キャッシュ構造 | high（ソース実物） |
| 保守状況（月次・470 contributors・96.3M DL/週） | high（GitHub API + Snyk） |
| CVE-2025-59288 / CVE-2025-9611 の影響範囲・修正版 | high（OSV 原文・fix commit 参照） |
| 統合工数見積 | low（実測ではない） |
| arm64 / Raspberry Pi 実機での動作 | low（未実行。`isOfficiallySupportedPlatform` の存在のみ） |
| zip 内エントリの完全ファイル名一覧 | low（未精査） |
| MCP が LunaLabs のエージェント運用に直接使えるか | low（別製品であり本解析では構成のみ） |

未検証事項:
1. 残存 clone の完全性（前回投入の残りを再利用。tests/, docs/, browser_patches/ の全ファイル存在は未確認）。ただし主要ソースは全て読めた。
2. CI matrix（`.azure-pipelines/`, `.github/workflows`）の未確認。arm64 Raspberry Pi サポートの公式表明は未確認。
3. 全 17 パッケージの `package.json` license フィールド（主要 5 つ＋ Snyk で確認。残りは推測で Apache-2.0）。
4. trace zip のエントリ命名・添付ファイル形式（snapshotterInjected の出力まで未到達）。
5. ダッシュボード (`packages/dashboard`)・web (`packages/web`)・recorder (`packages/recorder`) の実態。
6. Node 24 での `npm ci && npx playwright install` の実機動作（未実行）。

## 次アクション

1. 【起動元/kagerou】本レポートの採用判定。未検証事項のうち 5（dashboard/recorder/web）は優先度低。必要なら 4（trace zip 詳細）だけ追加解析を本 subagent に再投入可能。
2. 【LunaLabs 側】PoC: `@playwright/test` を webui 配下に最小導入し、管理画面ログイン→ダッシュボード表示の 1 シナリオを storageState 付きで書く。成功したら CI 連携へ。Raspberry Pi 実機ブラウザインストールは sudo が必要なため人間実行または起動元セッションの明示指示を待つ。
3. 【委譲】クリーンルームリライト候補として `isomorphic/selectorParser + cssParser/cssTokenizer` を採用する場合、別 subagent（カテゴリ B/C）に Lang での再実装を委譲。入出力仕様は本レポートのセクション 6 を引き継ぐ。
4. 【運用】依存採用時はバージョン下限を **1.55.1 以上**（CVE-2025-59288 対策）とし、`@playwright/mcp` を使うなら **0.0.40 以上**を須記録。月次で Snyk/GHSA をウォッチ。
5. 【記録】本レポートは subagent 制約により他ファイルを一切編集していない。commit・追記（cmdlog/CHANGELOG/agents-log）は起動元セッションが行うこと。

