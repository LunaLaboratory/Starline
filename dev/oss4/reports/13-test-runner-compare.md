# 13-test-runner-compare

- カテゴリ: C (OSS 調査・比較)
- 対象: vitest / jest / node:test
- 実施日: 2026/10/11
- 実行者: kagerou-sub-c13 (Supervisor [kagerou] 配下サブエージェント・カテゴリC 再投入)
- 前提: `projects/software/oss4/reports/02-vitest-analysis.md` (Vitest 5.0.3 解析) の記載は重複引用せず、比較軸 (Jest・node:test との差分) に限定

## 要約 (3行以内)

- 一次資料 (公式ドキュメント・GitHub API・npm registry) で3ランナーを比較。TS/ESM ゼロコンフィグ・Jest 互換 API・CI 向け reporter/shard/merge-reports・v8 coverage 既定・保守の活発さから **Vitest 5.0.3 を推奨** (採否は Supervisor 判断)。
- Jest は新規採用を非推奨。公式 docs 自身が「Jest は Vite 非サポート。代替は Vitest」と明記し、ESM が実験サポート (`--experimental-vm-modules` 必須) で `jest.mock` は ESM に非適用、coverage 既定が babel 変換経由と、Vite/ESM 系スタックと二重化する。
- node:test は Node 製ツール群の依存ゼロ smoke テストに推奨するが、DOM/browser 環境・fixture API・型検査がなく、モジュールモックと coverage が実験的なため webui (Next.js 14) の主 runner には非推奨。

## 詳細 (比較表)

凡例: [事実]=一次資料で確認 / [推測]=一次資料からの合理的推論 / [提案]=LunaLabs 向け判断。`02` = `reports/02-vitest-analysis.md`。

### A. マスタ比較表

| 比較軸 | Vitest 5.0.3 | Jest 30.5.2 | node:test (Node 22/24/26) |
| --- | --- | --- | --- |
| 言語/型: TS トランスパイル不要 | [事実] Vite (esbuild) 経由で TS/JSX を設定なしで実行 (features 一覧)。02 で Vite dev server 再利用を確認済み | [事実] Babel (`@babel/preset-typescript`) または ts-jest。Babel 経由は「purely transpilation」で実行時の型チェックは発生しない (docs 明記) | [事実] Node の型ストリップ (`--no-strip-types` 指定時は .ts テストファイルも走る) [推測] アマロ方式で検査は行われない (strip のみなので [要検証]) |
| 言語/型: 型エラー検出 | [事実] typecheck pool (tsc) でテスト実行と別系統に型検証可能 (02)。型テストは `expect-type` (experimental) | [事実] ts-jest 利用時に型エラーを報告、または別途 `tsc` (docs が同列に推奨) | [事実] 仕組みなし (docs に記載なし) |
| 言語/型: ESM/CJS | [事実] 「ESM first, top level await」。CJS も Vite 変換で混在可 (02 の transform 基盤) | [事実] ESM は **experimental**。`--experimental-vm-modules` が必須。CJS (`jest.mock`) と ESM (`jest.unstable_mockModule`) で API が分岐 | [事実] Node ネイティブローダーなので ESM/CJS をそのまま実行。`node:test` は `node:` scheme のみ |
| 実行性能: 並列モデル | [事実] fork プロセス既定 / threads / vmForks / vmThreads / browser pool。ファイル単位の isolate と fileParallelism 制御 (02・features) | [事実] child_process ワーカーが既定、`--workerThreads` は experimental。`maxWorkers` 既定は「コア数-1 (watch 時は半分)」(CLI docs) | [事実] 既定はファイルごとに別 child process (process-level isolation)。同時実行数 `--test-concurrency` 既定 `os.availableParallelism() - 1` |
| 実行性能: 起動時間・実測値 | 不明 (本調査で実測せず) | 不明 (本調査で実測せず) | 不明 (本調査で実測せず) |
| 機能: watch | [事実] 既定 watch (CI では自動で run)。Vite moduleGraph ベースの「関連テストだけ再実行」(features・02 の watcher.ts) | [事実] `--watch` / `--watchAll` / `--onlyChanged` (git ベース)。watchPlugins | [事実] `--watch` あり。**Stability 1 - Experimental** |
| 機能: snapshot | [事実] Jest 互換 (`toMatchSnapshot`)。`@vitest/snapshot`、RPC で path 解決を node 側に委譲 (02) | [事実] 内蔵スナップショット (最も枯れた実装の一つ)。`--ci` で新規 snapshot は失敗させられる | [事実] `t.assert.snapshot` (v22.3.0 追加、v23.4.0 で実験解除)。`--test-update-snapshots` |
| 機能: モック | [事実] `vi.*` 関数スパイ + `vi.mock` による ESM モジュールモック (Vite plugin で hoist transform)。`vi.hoisted` / `vi.doMock` (02) | [事実] `jest.fn` / `jest.spyOn` / `jest.mock` (CJS hoist)。ESM では `jest.unstable_mockModule` (factory 必須・「work in progress」と docs) | [事実] `mock.fn/method/property/getter/setter`。モジュールモックは `--experimental-test-module-mocks` で **Stability 1.0 - Early development**。timers/Date モックあり |
| 機能: coverage プロバイダ | [事実] v8 既定 (`@vitest/coverage-v8`) + istanbul  provider、custom provider 可 (02) | [事実] `babel` (既定) または `v8` (CLI docs) | [事実] `--experimental-test-coverage` (V8 系)。**Stability 1 - Experimental**。lcov reporter、除外/包含フラグ、しきい値フラグあり |
| 機能: 型モック/型関連 | [事実] 型テスト (`expect-type`) と型チェック (tsc pool) を実行系と分離 | [事実] 型検査は ts-jest/tsc 任せ。型テストの内蔵仕組みは docs に記載なし | [事実] 型検査・型テストの仕組みなし |
| 機能: fixture | [事実] fixture 機構あり (`fixture.ts`、test context 経由の自動 setup/teardown) (02) | [事実] fixture API はなく `setupFilesAfterEach` / `beforeEach` で代替 | [事実] 明示的な fixture API はない。`globalSetup`/`globalTeardown` (v24.0.0) と TestContext |
| 機能: shard | [事実] `--shard=<i>/<n>` + `--reporter=blob` + `--merge-reports` (coverage merge も統合) (features・02) | [事実] `--shard` あり。ただし testSequencer に `shard` メソッド実装が必要 (CLI docs) | [事実] `--test-shard=<i>/<n>` (v20.5.0/v18.19.0 追加) |
| 機能: browser モード | [事実] `@vitest/browser` (playwright/webdriverio provider) でコンポーネントテスト・visual regression (features) | [事実] 内蔵なし。jsdom environment または別途 Playwright | [事実] 内蔵なし |
| 機能: API/UI 付属 | [事実] `@vitest/ui` (Web UI、API token 認証) (02) | [事実] なし | [事実] なし (TestsStream で自作可) |
| 運用: 設定の簡潔さ | [事実] `vitest.config.ts` が Vite config と共有 (test キー)。app と projects/software/build で同一の transform/resolver (features) | [事実] `jest.config.{js,ts,mjs,mts,cjs,cts,json}` を自動探索。TS config は `@jest-config-loader ts-node` 指定 (config docs) | [事実] 専用設定ファイルはなく CLI フラグ主体 (既定のファイルパターンも Node 側で定義) |
| 運用: CI 親和性 | [事実] 既定で CI (process.env.CI) 判定して run モード。reporters は junit/json/blob/github-actions/html 等 (02・features) | [事実] `--ci`、`--json`、`--reporters` (junit はサードパーティ `jest-junit` を docs が例示)。`--collectTests` で実行なし収集 (30 系 CLI) | [事実] reporters は spec/tap/dot/junit/lcov 内蔵。ただし「バージョン間で出力形式が変わる可能性がありプログラム依存すべきでない」と docs が明記 |
| 運用: 終了コード規約 | [事実] CLI が算出 (02)。docs 上は unhandled error で exit code が変わると明記 (features) | [事実] `testFailureExitCode` 設定あり (root config のみ有効なオプションの一覧に存在)。既定値の明示値は未確認 | [事実] 「If any tests fail, the process exit code is set to `1`」(docs 明記)。coverage しきい値未達も exit 1 |
| 運用: レポート形式 | [事実] default/verbose/dot/minimal/tree/tap/json/junit/html/blob/github-actions (02)。junit は内蔵 | [事実] default/custom reporters、`--json`。junit は外部パッケージ方式 | [事実] junit 内蔵、lcov 内蔵、カスタム reporter は stream 実装 |
| ライセンス | [事実] MIT (02・npm registry) | [事実] MIT (GitHub API)。OpenJS Foundation 管理 | [事実] Node.js に同梱 (Node のライセンス体系、追加依存ゼロ) |
| 保守: 最新版・日付 | [事実] 5.0.3 / 2026-09-30 (GitHub releases)。5.0.2=09-25, 5.0.1=09-15, 5.0.0=09-03 | [事実] 30.5.2 / 2026-09-18 (GitHub releases)。30.5.1=09-01, 30.5.0=08-28, 30.4.2=05-09 | [事実] Node に同梱。機能がマイナーごとに追加 (例: test tags=26.2.0、randomize=26.1.0、expectFailure=25.5.0) |
| 保守: DL 数 (直近1か月) | [事実] 507,368,435 (2026-09-09〜10-08, npm) | [事実] 218,127,606 (同期間, npm) | 該当なし (Node 同梱) |
| 保守: スター/活動 | [事実] 02 で活発な開発を確認。pushed_at 2026-10 台 | [事実] 45,552 stars、pushed_at 2026-10-08、2013 創業 | [事実] Node 本体の release cadence に従う |
| 既知 CVE | [事実] 4件 (下記 B)。いずれも 5.0.3 は修正済み・開発サーバ/UI 露出条件付き | [事実] GitHub Advisory DB で jest / babel-jest / ts-jest いずれも 0 件 (2026-10-11 時点) | [未検証] node:test 単体の advisory は本調査では未確認 |

### B. Vitest の既知 CVE (一次資料で確認した範囲) [事実]

| ID | 深刻度 | 内容 | 影響 | 修正 |
| --- | --- | --- | --- | --- |
| GHSA-2h32-95rg-cppp / CVE-2026-47428 | critical (CVSS 9.6) | browser モード `/__vitest_test__/` の otelCarrier 反射 XSS → API token 奪取 → RCE 連鎖 (02 より) | @vitest/browser >=4.0.17<4.1.6 / >=5.0.0-beta.0<5.0.0-beta.3 | 4.1.6 / 5.0.0-beta.3 (5.0.3 は対象外) |
| GHSA-5xrq-8626-4rwp / CVE-2026-47429 | critical | Vitest UI server 待機中の任意ファイル読み取り・実行 | vitest >=4.0.0<4.1.0 / <3.2.6 | 3.2.6 / 4.1.0 (5.0.3 は対象外) |
| GHSA-82fw-gwwq-j7x9 / CVE-2026-84373 | medium | @vitest/mocker redirect mock の経路参照・ファイル読み取り | @vitest/mocker, vitest >=2.1.0<4.1.11 / >=5.0.0-beta.1<5.0.0-rc.2 | 4.1.11 / 5.0.0-rc.2 (5.0.3 は対象外) |
| GHSA-9crc-q9x8-hgqq / CVE-2025-24964 | critical | Vitest API server 待機中に悪意あるサイトから RCE | vitest >=1.0.0<1.6.1 / >=2.0.0<2.1.9 / >=3.0.0<3.0.5 | 1.6.1 / 2.1.9 / 3.0.5 (5.0.3 は対象外) |

[解釈] いずれも「開発サーバ/UI/browser API を listen させた状態」が前提。`SECURITY.md` の threat model (02) もこの境界を信頼しない設計。ローカルホスト限定・CI では UI/API 無効化で運用すれば実リスクは小さい [提案]。

### C. 実行性能に関する注記 [未検証]

- 第三者計測値は出典が一次資料ではないブログが中心で、本調査では採用しなかった。公式の comparison ページ (vitest.projects/software/guide/comparisons.html) は一次資料だが Vitest 側の主張であり、中立な実測ではない。
- したがって起動時間・実行時間の比較は **不明**。LunaLabs で判断するには同一ハードウェアでの実測 (次アクション参照) が必要 [提案]。

### D. LunaLabs での用途評価 [提案]

対象: (a) management/webui (Next.js 14、DOM/コンポーネントテスト対象)、(b) Node 製ツール群 (TS、Node 22/24 前提)。

| 候補 | 用途適性 | 推奨/非推奨 | 理由 |
| --- | --- | --- | --- |
| **Vitest 5.0.3** | (a)(b) 両方に最適 | **推奨 (1件)** | (1) Vite config 共有で Next/webui 側の alias や TS 設定を二重管理しない、(2) DOM は happy-dom/jsdom environment、必要になれば browser モードで実ブラウザ検証へ発展可能、(3) Jest 互換 API で移行・学習コストが低い、(4) junit/blob/github-actions reporter + shard/merge-reports で CI 親和性が高い、(5) v8 coverage 既定で Node ツール群のカバレッジも同じ構成で取れる、(6) 保守が最活発 (5.0.0〜5.0.3 が約1か月で4リリース、DL は Jest の約2.3倍) |
| Jest 30.5.2 | (b) は可、(a) は可だが非推奨 | **非推奨** | (1) 公式 docs が「Jest は Vite 非サポート。代替は Vitest」と明示しており、Next.js 周辺の Vite エコシステムと二重化、(2) ESM が実験サポートで `--experimental-vm-modules` が必須、かつ ESM モジュールモックは `jest.unstable_mockModule` に分岐して WIP、(3) coverage 既定が babel 変換経由で Vite 系と transform が重なる、(4) jest パッケージ自体の CVE は 0 件で清潔・情報量は最大である点は長所だが、新規採用の決定打にならない |
| node:test | (b) のみ | **部分的推奨 (主 runner には非推奨)** | (1) 追加依存ゼロ・Node 同梱で Node ツール群の smoke テストに最適、(2) watch/coverage/モジュールモックが実験的で本番 test suite の主 runner には耐えない、(3) DOM/browser 環境がなく webui のコンポーネントテストに対応不可、(4) fixture API・型検査がない、(5) 機能が Node マイナーで変わる (22/24/26 混在環境で移植性コスト) |

[提案] 構成案: 主 runner = Vitest (monorepo の `projects` 機能で toolchain と webui を分離)、副 = node:test (依存ゼロを必須とする配布物・smoke)。jest は既存テストがある場合のみ移行元として扱う。

## 出典 (URL)

一次資料 (公式ドキュメント・公式 API・npm registry) のみ。clone は未実施。

1. https://nodejs.org/api/test.html (node:test 公式 API ドキュメント, v26.11.1。安定性表記・watch/coverage/snapshot/mocking/reporters・終了コード)
2. https://raw.githubusercontent.com/nodejs/node/v24.x/doc/api/test.md (Node 24 の test.md ソース。snapshot 追加 v22.3.0・v23.4.0 実験解除、watch Stability 1、coverage Stability 1、reporters 追加 v19.6.0/v18.15.0、既定ファイルパターンと `--no-strip-types`、`--test-rerun-failures`)
3. https://raw.githubusercontent.com/nodejs/node/v24.x/doc/api/cli.md (Node 24 CLI ソース。`--test-shard` 追加 v20.5.0/v18.19.0、`--test-concurrency` 追加 v21.0.0 と既定 `os.availableParallelism() - 1`、`--experimental-test-coverage` 追加 v19.7.0/v18.15.0、`--experimental-test-module-mocks` 追加 v22.3.0 で Stability 1.0)
4. https://jestjs.io/docs/getting-started (Jest Getting Started, v30.5。Babel/ts-jest・型チェック非実施の明記・`npm init jest@latest`・「Jest is not supported by Vite ... One alternative is Vitest」)
5. https://jestjs.io/docs/ecmascript-modules (Jest ESM ガイド。experimental サポート、`--experimental-vm-modules` 必須、`jest.mock` は CJS 向けで ESM は `jest.unstable_mockModule` ("work in progress")、Node 24.9+ の `require(esm)` 対応、Node からの乖離リスト)
6. https://jestjs.io/docs/cli (Jest CLI リファレンス。`maxWorkers` 既定 (コア数-1/watch 時半分)、`--workerThreads` は experimental、`--coverageProvider` 既定 babel、`--shard`、`--ci`、`--json`、`--collectTests`、`--waitForUnhandledRejections`)
7. https://jestjs.io/docs/upgrading-to-jest30 (Jest 30 upgrade guide。Node 18+ 必須、TS 5.4+、内部モジュールの bundled 化、glob v10)
8. https://raw.githubusercontent.com/jestjs/jest/main/website/versioned_docs/version-30.5/Configuration.md (Jest 設定 docs ソース。`coverageProvider` 既定 babel、config ファイル自動探索と TS config の ts-node loader、reporters の jest-junit 例、root 限定オプション一覧に `testFailureExitCode`)
9. https://api.github.com/repos/jestjs/jest (Jest リポジトリメタ。MIT、45,552 stars、created 2013-12-10、pushed_at 2026-10-08)
10. https://api.github.com/repos/jestjs/jest/releases?per_page=6 (リリース日。v30.5.2=2026-09-18, v30.5.1=09-01, v30.5.0=08-28, v30.4.2=05-09, v30.4.1=05-08, v30.4.0=05-07)
11. https://api.github.com/repos/vitest-projects/software/vitest/releases?per_page=6 (リリース日。v5.0.3=2026-09-30, v5.0.2=09-25, v5.0.1=09-15, v5.0.0=09-03)
12. https://api.npmjs.org/downloads/point/last-month/jest,vitest (npm DL 数。jest 218,127,606 / vitest 507,368,435、期間 2026-09-09〜2026-10-08)
13. https://api.github.com/advisories?ecosystem=npm&affects=jest&per_page=100 (jest 0 件) および同 `affects=vitest` (CVE-2026-84373 / CVE-2026-47429 / CVE-2025-24964)、同 `affects=babel-jest`・`affects=ts-jest` (各 0 件)。CVE-2026-47428 は 02 経由で確認 (影響パッケージは @vitest/browser)
14. https://registry.npmjs.org/jest/latest / https://registry.npmjs.org/vitest/latest (バージョン・engines・license・peerDeps。jest engines `^18.14.0 || ^20.0.0 || ^22.0.0 || >=24.0.0`、vitest engines `^22.12.0 || ^24.0.0 || >=26.0.0`・peer vite `^6.4.0 || ^7.0.0 || ^8.0.0`)
15. https://vitest.projects/software/guide/features.html (Vitest features 一覧。Vite config 共有、watch の module graph 再実行、CI 時の run モード自動切替、ESM first、Tinybench benchmark、Projects、snapshot、chai+Jest expect、happy-dom/jsdom、browser mode、v8/istanbul coverage、in-source testing、expect-type 型テスト、sharding+blob+merge-reports、未捕捉エラーの exit code 影響)

参考 (一次資料ではない参考情報として確認のみ):
- vitest.projects/software/guide/comparisons.html (Vitest 公式の比較ページ = プロジェクト側の主張。中立な実測ではないため性能結論には未使用)

## 確信度 (high/medium/low) と未検証事項

- **high**: 各ツールのバージョン・ライセンス・engines・直近リリース日・npm DL 数 (すべて API 直接取得)。Jest の ESM 実験性と `--experimental-vm-modules` 必須、`jest.mock` の ESM 非適用、maxWorkers 既定、coverageProvider 既定 babel、`--collectTests`。node:test の process isolation と concurrency 既定、既定ファイルパターン、終了コード 1、snapshot/reporter の追加バージョン。Vitest の CVE 一覧と影響/修正バージョン。
- **medium**: Jest `testFailureExitCode` の既定値 (明示値未確認)。node:test の TS 型ストリップが「検査なし」である点 (strip という語義からの推論)。Node 22 LTS 上で snapshot が実験的位置づけのままか (v23.4.0 実験解除が 22 系に含まれるか未確認)。
- **low/未検証**:
  1. 起動時間・実行時間の実測比較 (第三者ブログは一次資料でなく不採択)。LunaLabs での判断には同一 HW 実測が必要。
  2. Jest 30.5.2 の「TS 型ストリップ fallback」(releases 本文の1行) の詳細な規則・対象範囲。
  3. node:test のモジュールモック (`--experimental-test-module-mocks`) の現行 Node 26 での安定性表記の遷移詳細。
  4. node:test 単体に対する GitHub Advisory (本クエリでは未確認)。
  5. LunaLabs 側の既存テスト資産の有無・対象範囲 (Supervisor 情報待ち)。
  6. Vitest v5 の typecheck pool・native module runner の完成度 (02 の未検証事項を継承)。

## 次アクション

1. [提案] 採否確定後、LunaLabs のツール群 1 本で `vitest@5.0.3` + `@vitest/coverage-v8` を試験導入し、同一 HW で Jest 30.5.2 と node:test (Node 24.19.0) の起動時間・実行時間を実測して表 A の「起動時間」欄を埋める。
2. [提案] CI 連携の具体化: junit reporter + `--shard` + `--merge-reports` の雛形を作り、GitHub Actions 上でしきい値 (`--coverage.thresholds`) と blob merge の動作を確認する。
3. [提案] browser モード要否の判定 (webui のコンポーネントテストを実ブラウザで必要とするか)。採用する場合は `@vitest/browser` + playwright を試験導入し、browser API は localhost 限定とする運用規程を AGENTS 系ドキュメントに追記 (CVE 対応)。
4. [要確認] Jest を使うべきかどうかの最終判断は Supervisor。既存テスト資産が Jest で書かれている場合は Vitest への移行パス (docs/guide/migration/jest) の成本も併せて評価する。
5. [未検証事項の消化] 上記「未検証事項」1〜4 を順に潰す。特に 1 (実測) は採否の決め手になる。
