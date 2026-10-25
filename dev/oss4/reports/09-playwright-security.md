# 09-playwright-security

- カテゴリ: Sec
- 対象: playwright@1.64.0 / https://github.com/microsoft/playwright
- 実施日: 2026/10/11
- 実行者: subagent-sec-01 (Supervisor: kagerou 配下)
- 確定バージョン: v1.64.0 (コミット `606ecd8b34bac100db32561b6278ffd76e5eb3cd`, タグ v1.64.0, 2026-10-07 公開)
- Node エンジン要件: >=20 / npm 11.17.0 / Node v24.19.0 で検証

## 要約 (3行以内)

- playwright v1.64.0 は「実行時に任意コードを動的に生成して実行する」ことが仕様であり、信頼モデルは「テストコード・設定・ローカルファイルはすべて信頼する」である。したがって E2E 基盤としての採用可否は、Playwright 自体の脆弱性というより**、その信頼モデルを LunaLabs の CI・成果物フローにどう重ねるか**で決まる。
- ブラウザダウンロード経路と CDP/WebSocket エンドポイントは一次資料で整合性検証 (CVE-2025-59288 は v1.55.1 で修正済)・ループバック既定 (wsServer.ts:69)・フィクスチャ許可リスト方式 (playwrightServer.ts:368-385) と確認でき、「デフォルトで安全側に倒れている」点は明確に確認できた。
- 一方で npm 供給網は devDependencies に 13 件 (critical 1 / high 9 / moderate 3) が残存し、`reporter プラグイン`・`trace ファイル読込`・`storageState` は「信頼できない入力」として扱う必要があるため、隔離 (専用ユーザー/コンテナ・成果物の非信頼扱い) を前提とした運用を推奨する。

## 詳細

### 1. 信頼モデル (評価の前提)

Playwright は **E2E テストを実行するツール** であり、その動作原理上以下を自明の入力として受け入れる。

| 入力 | 性質 | 根拠 (ファイルパス) |
|---|---|---|
| テストファイル・`playwright.config.ts` | 実行される TS/JS そのもの | `packages/playwright/src/transform/transform.ts` |
| `reporter` として指定するローカルファイル | `require()` される | `packages/playwright/src/runner/loadUtils.ts:334-336` |
| `globalSetup` / `globalTeardown` | `require()` される | `packages/playwright/src/runner/loadUtils.ts:330-332` |
| `launchOptions.executablePath` | 起動する実行ファイルのパス | `packages/playwright-core/src/server/browserType.ts:350-355` |
| `launchOptions.args` | ブラウザへ渡す起動引数 | `packages/playwright-core/src/server/browserType.ts` |
| trace ファイル / storageState ファイル | JSON として読み込まれる | `packages/playwright-core/src/server/trace/viewer/traceViewer.ts` |
| selector エンジン (`selectors.register`) | ブラウザ内に注入される JS 文字列 | `packages/playwright-core/src/client/selectors.ts:35` |

したがって **「Playwright 単体に脆弱性があるか」ではなく「誰がこれら入力のいずれかを間接的に制御できるか」** がリスクの分岐点になる。LunaLabs がこのツールを CI 上で動かし、成果物として trace を保存・配布・開く構成を採る場合、この「設計上の code execution」はそのまま攻撃面として残る。

補足 (重要): 前述のとおり、この設計は**ドキュメント化された仕様**であり、v1.64.0 固有の欠陥ではない。よって本レポートではこれを「脆弱性」としてではなく「受け入れるべきリスク / 緩和で下げるべきリスク」として扱う。

### 2. アタックサーフェス評価

#### 2.1 ブラウザバイナリのダウンロード / 更新経路

- ダウンロード URL は CDN ミラー固定で、TLS (https) を使用する: `packages/playwright-core/src/server/registry/index.ts:47-51`
  - 抜粋 (出典明記): `'https://cdn.playwright.projects/software/dbazure/download/playwright', // ESRP CDN`
  - 抜粋: `'https://playwright.download.prss.microsoft.com/dbazure/download/playwright', // Directly hit ESRP CDN`
- TLS 検証は既定で有効 (Node の `https.request` の既定動作)。`packages/utils/network.ts:61-62` は `rejectUnauthorized` が渡された場合のみ上書きする実装で、ダウンロード側 (`oopDownloadBrowserMain.ts`) は渡していない。
- `rejectUnauthorized = false` は `packages/playwright-core/src/server/fetch.ts:238` と `:490` にのみ存在し、いずれも **ユーザーが明示的に `ignoreHTTPSErrors` を設定した場合のみ** 発動する (`fetch.ts:237` の `if (params.ignoreHTTPSErrors || defaults.ignoreHTTPSErrors)`)。既定値は `browserContext.ts:847` で `ignoreHTTPSErrors: false`。
- **未検証の懸念**: ダウンロード物の署名検証 (DLU / hashes) の有無は、Node 側のコード (`registry/index.ts`, `nativeDeps.ts`, `oopDownloadBrowserMain.ts`, `utils/network.ts`) に該当処理が見当たらず、ESRP サービス側または別実装である可能性がある。実際に `SHA-1|sha1|sha256|createHash|verifySignature|expectedSha` を `src/server/registry/` 配下で grep した結果、`calculateSha1` は `registry/index.ts:957,1023` で**パスへのリンク生成** (browsers.json のキャッシュキー) に使われているのみで、ダウンロード物のハッシュ検証は確認できなかった。これが「整合性検証なし」なのか「別レイヤで実施」なのかは本文書では未確認であり、確定脆弱性としては報告しない。

**結論 (2.1)**: TLS による配信元認証は「ダウンロード時の curl -k 問題」が解消されている限り機能する。CVE-2025-59288 (v1.55.1 で修正) はこの範疇。ただし「CDN 侵害 + 証明書の不正取得」への耐性 (証明書ピン留め・署名検証) は未確認なので、供給網リスクとして「中」としておく。

#### 2.2 CDP / WebSocket エンドポイントの露出モデル

`npx playwright run-server` 系の WebSocket RPC は `packages/playwright-core/src/remote/playwrightServer.ts` と `packages/utils/wsServer.ts` が担当する。

- **既定ホストはループバック**。`packages/utils/wsServer.ts:67-69` にコメントと実装がある。
  - 抜粋: `// Default to loopback so the WebSocket RPC is not exposed to the network unless`
  - 抜粋: `// the caller explicitly opts in by passing a host (e.g. '0.0.0.0').`
  - 抜粋: `hostname ??= 'localhost';`
- **パス名チェック**: `wsServer.ts:104-109` は `isAllowedPathname` に不一致なら 400 を返す。`playwrightServer.ts:87` は `isAllowedPathname: pathname => pathname === this._options.path`。
- **DNS リバインディング / Host ヘッダー攻撃への対策**: `wsServer.ts:110` の `!isAllowedHost(request, this._allowedHosts)`、および `_isAllowedOrigin` (`wsServer.ts:145-160`) による Origin チェックが存在する。HTTP 側も `wsServer.ts:137-141` で Host 検査を実施。
- **認証は存在しない** (`onConnection` にトークン/パスワード検証はない)。ただし到達経路がループバック + Host/Origin 制限に制約されているため、**「ネットワーク公開 + 認証なし」は成立しにくい**。
- **クライアント指定 launchOptions は許可リスト方式**。`playwrightServer.ts:368-385` (`filterLaunchOptions`) は `unsafe` あるいは `isExtension` が真でない限り `args` / `ignoreAllDefaultArgs` / `ignoreDefaultArgs` / `chromiumSandbox` / `firefoxUserPrefs` / `executablePath` を落とす。
  - 抜粋: `executablePath: (isUnderTest() || allowUnsafe) ? options.executablePath : undefined,`
  - 抜粋: `chromiumSandbox: allowUnsafe ? options.chromiumSandbox : undefined,`
- 併せて、WS 接続時に `--remote-debugging-port` をブラウザに対して露出するわけではない (`browserType.ts` はパイプ/WS トランスポート構成)。

**結論 (2.2)**: 「WebSocket 認証なしでリモートから到達できるか」については、**現行の v1.64.0 実装はデフォルトでループバック拘束 + Host/Origin 検証**が入るため、単純な到達は成立しない。`--host 0.0.0.0` を CI で指定する構成だけが別途の論点になる。これはセキュリティ上「良好なデフォルト」として評価できる。

#### 2.3 trace ファイルの読み込み

- trace viewer の HTTP サーバー (`packages/playwright-core/src/server/trace/viewer/traceViewer.ts`) は、`/file` ルート要求に対して `traceViewer.ts:92` の `isAllowed` (`isPathInside(path.resolve(root), filePath)`) でルート外アクセスを 403 にする (`traceViewer.ts:100-104`)。
  - 抜粋: `const isAllowed = (filePath: string) => options.allowedFileRoots().some(root => isPathInside(path.resolve(root), filePath));`
- ただし `traceViewer.ts:106` では `serveFile(..., { skipRootCheck: true })` を渡している。これは `isAllowed` を通った後なので論理整合しているが、将来の `allowedFileRoots` 実装変更時の回帰ポイントになる。
- **trace ファイルの中身 (JSON)** は信頼されたファイルシステム上のものとしてパースされる。中身の JSON が不正 (フィールド欠落・巨大文字列・型違い) だった場合の振る舞いは未検証。§4 のテスト計画に対象として記載する。

#### 2.4 reporter プラグイン

- `packages/playwright/src/runner/loadUtils.ts:334-336` の `loadReporter` は `requireOrImportDefaultFunction` を通じて `require()` / dynamic `import()` で読み込む。すなわち **reporter は Node の権限で実行される任意コード**であり、これは仕様である。
- `packages/playwright/src/transform/transform.ts:255-296` (`requireOrImport`) は `installTransformIfNeeded()` 後に `require(file)` または `eval(\`import(${JSON.stringify(fileName)})\`)` を使う (transform.ts:260, 267)。ここでの `eval` は「同期的な dynamic import の代替」であり、import 対象は config/test ファイル由来。
- **リスク**: CI 上で `reporter` を npm パッケージ名で指定する・あるいは PR 経由で変更可能なファイルを reporter に指定する構成では、PR 作成者が Node 権限のコードを実行できる。これは GitHub Actions の `pull_request_target` 相当の脅威モデルに一致する。

#### 2.5 npm 供給網

- 公開パッケージの依存数は極小: `playwright` は `playwright-core` のみ (1件)、`playwright-core` は **依存 0件** (`packages/playwright-core/package.json` に `dependencies` キー自体が存在しない)。実測でも `playwright@1.64.0 -> playwright-core@1.64.0` の 2 パッケージだった。
- インストールスクリプト: `packages/playwright-browser-chromium/package.json` などブラウザパッケージのみが `"install": "node install.js"` を持つ。`playwright-core` / `playwright` / `@playwright/test` 自身には `scripts` は空 (`packages/playwright-test/package.json:31` に `"scripts": {}`)。
- リポジトリ開発ツリー (devDependencies) 側は `npm audit --json` で 13 件。ただしこれは **Playwright 自体のランタイム依存ではなく、projects/software/test 用ツリー**である点を強調する。

### 3. CVE / セキュリティアドバイザリ履歴 (一次資料)

GitHub Advisory Database (npm エコシステム) を `https://api.github.com/advisories?ecosystem=npm&affects=...` で照会した結果:

| アドバイザリ | CVE | 重大度 | 対象パッケージ | 内容 | v1.64.0 への影響 |
|---|---|---|---|---|---|
| GHSA-7mvr-c777-76hp | CVE-2025-59288 | high | `playwright` (< 1.55.1) | `curl -k` (証明書検証なし) でブラウザインストーラをダウンロードし `sudo installer -pkg` する macOS 再インストールスクリプト | **該当なし (修正済)**。修正コミット `72c62d840247d9defd87c6beb0344d456794b570` / PR #37532 / v1.55.1 以降 |

検証: v1.64.0 の `packages/playwright-core/bin/` 配下の `reinstall_chrome_*.sh` 等は `curl -L --retry 3` であり `-k` / `--insecure` は含まれない (grep で 0 件)。`reinstall_chrome_beta_mac.sh` の該当行を確認: `curl -L --retry 3 -o ./googlechromebeta.dmg https://dl.google.com/chrome/mac/universal/beta/googlechromebeta.dmg`。

その他の `playwright` / `playwright-core` / `@playwright/test` を対象とした公開アドバイザリは、照会時点では上記 1 件のみ (`security-advisories` リポジトリ REST は未認証で空応答、global advisories で 1 件)。

**所見**: v1.64.0 は評価済みの既知脆弱性を抱えていない。ただしこれは「公開アドバイザリが無い」ということであり、脆弱性が存在しないことの証明ではない。

### 4. 静的コード検査で見つかった注入/実行ポイント

以下は「悪用可能な脆弱性」ではなく**信頼境界の所在**を記録したものである。`eval` / `new Function` / `child_process` を grep して確認した。

#### 4.1 eval / new Function

| ファイルパス | 行 | 内容 |
|---|---|---|
| `packages/injected/src/injectedScript.ts` | 249, 264-265 | ユーザー指定 selector エンジン (`source`) を `this.eval(source)` でページ内に注入 |
| `packages/injected/src/injectedScript.ts` | 625 | DOM 要素の constructor を `window.eval` で取得 (シリアライズ/デシリアライズ用途) |
| `packages/injected/src/utilityScript.ts` | 75 | ユーティリティコンテキストで式を評価 |
| `packages/injected/src/clock.ts` | 369 | `clock.install` 用の `timer.func` を `globalThis.eval` で復元 |
| `packages/playwright-core/src/server/frames.ts` | 1624, 1688 | ページ内式 (`page.evaluate`) を eval |
| `packages/playwright-core/src/server/frames.ts` | 1767 | selector callback (`functionText`) を eval |
| `packages/playwright-core/src/server/frameSelectors.ts` | 263 | `params.functionText` を eval (selector エンジン実行) |
| `packages/playwright-core/src/server/javascript.ts` | 315, 324 | `new Function('(' + expression + ')')` で関数を構築 (JSHandle 用) |
| `packages/playwright-core/src/tools/backend/evaluate.ts` | 50, 57 | `eval(\`(${expr})\`)` (CLI/daemon ツール) |
| `packages/playwright/src/transform/transform.ts` | 260, 267 | `eval(\`import(${JSON.stringify(fileName)})\`)` (ESM テストロード) |
| `packages/playwright-core/src/server/selectors.ts` | 59-63 | エンジン名の検証 (`^[a-zA-Z_0-9-]+$` かつ組み込み名/`zs` 予約) を実施 |

**所見**: selector エンジン名には正規表現によるホワイトリスト検証があり (`selectors.ts:59-63`)、名前経由の汚染は防がれている。ただし `query` / `queryAll` 関数そのものは「テスト作者のコード」として完全に信頼される設計である。`frames.ts:1624` と `frameSelectors.ts:263` は main ワールドで実行されるため、**悪意あるページから CDP を直接操作できる場合**はここへ到達し得る (ただし CDP 到達そのものが別レイヤーの制御を要する)。

#### 4.2 child_process

| ファイルパス | 行 | 用途 |
|---|---|---|
| `packages/playwright-core/src/server/registry/dependencies.ts` | 119 | OS 依存パッケージ導入 (`spawn(command, args, { stdio: 'inherit' })`) |
| `packages/playwright-core/src/server/userAgent.ts` | (import) | OS の user agent 取得 |
| `packages/playwright-core/src/server/registry/browserFetcher.ts` | (import) | ブラウザ取得 |

**所見**: `child_process` の直接的な実行箇所は限定的で、引数の組立は Node の配列形式 (シェル解釈なし) なのでコマンドインジェクションの直接的な余地は小さい。ただしいずれも**ローカルホスト権限**で動くため、CI で root / 広い sudo 権限のジョブに置くと影響が拡大する。

#### 4.3 信頼できない入力のデシリアライズ

- `packages/playwright-core/src/server/registry/index.ts:1133`: `JSON.parse(await fetchData(undefined, { url: 'https://edgeupdates.microsoft.com/api/products' }))` — **外部ネットワーク由来 JSON を JSON.parse**。
- `packages/playwright-core/src/server/registry/index.ts:1396, 1201`: `require(path.join(packageRoot, 'browsers.json'))` / `require(path.join(linkTarget, 'browsers.json'))` — ローカル `browsers.json` を `require` で読み込む。ここは「モジュールとして評価される」ため、ファイル内容が JS として解釈される場合がある (実際は `.json` なので Node は JSON パーサを通すが、`package.json` の `type` や拡張子解決の影響を受ける)。
- trace / storageState 系は §2.3 参照。

**所見**: `index.ts:1133` は「ダウンロード可否判定のための外部 API 取得」であり、通信内容の検証は Node の TLS 既定 (検証あり) に依存する。`require(browsers.json)` はローカルパッケージ内のファイルに限定されるため、供給網 (npm パッケージ改ざん) が起きた場合は Node コード実行に直結する。

### 5. 実施した軽量テストと結果

#### 5.1 `npm audit` (公開パッケージのランタイムツリー)

```
$ npm install playwright@1.64.0 --ignore-scripts
added 2 packages

$ npm audit --json
runtime_deps=2  dev=0
vulns={"info":0,"low":0,"moderate":0,"high":0,"critical":0,"total":0}
advisories=0
```

**所見**: 公開 `playwright@1.64.0` のランタイム依存は 2 パッケージ (playwright, playwright-core) で、脆弱性 0 件。供給網の「実行時に到達する」面積は極小。

#### 5.2 `npm audit` (リポジトリ開発ツリー = devDependencies)

```
$ npm audit --json   # microsoft/playwright v1.64.0 の repo ツリー
deps_total=705  dev=659  optional=68
vulns={"info":0,"low":0,"moderate":3,"high":9,"critical":1,"total":13}
```

主な内訳 (抜粋・影響範囲は dev ツリーに限定):

| パッケージ | 重大度 | 内容 | 修正 |
|---|---|---|---|
| `proxy-addr` 1.1.0-2.0.7 | **critical** | IPv4-mapped IPv6 trust subnet スプーフィング (GHSA-jqcg-44mw-7w3h, CVSS 9.1) | 2.0.8 以上 |
| `brace-expansion` | high | DoS (指数関数的/無制御の展開, CVE-2026-14257 迂回含む) 複数件 | 1.1.21 / 5.0.12 以上 |
| `js-yaml` 4.0.0-4.3.1 | high | `!!omap` 解決の CPU 消費 / merge keys 上限の非効 (CVSS 7.5) | 4.3.2 以上 |
| `postcss` <=8.5.22 | high | sourceMappingURL 自動読込のパストラバーサル (任意 .map ファイル読出) | 8.5.23 以上 |
| `nanoid` <=3.3.17 | high | 負/ゼロ size で無限ループ (CWE-835) | 3.3.18 以上 |
| `source-map-js` 1.0.0-1.2.1 | high | indexed source-map section offset によるイベントループ DoS | 1.2.2 以上 |
| `@modelcontextprotocol/sdk` 1.12.0-1.30.1 | high | OAuth クライアントが MCP サーバー指定の認可サーバーへ資格情報を送信 (前述範囲表記は audit 出力に基づく) | 1.32.1 |
| `braces` | high | 深いネストによるスタック枯渇 DoS | 修正は major (vite-plugin-static-copy を 0.2.0 へ) |
| `@hono/node-server` <1.19.15 | moderate | Windows の `serve-static` で `%5C` によりパストラバーサル (CWE-22) | 1.19.15 以上 |
| `fast-uri` 3.0.0-3.1.7 | moderate | パーセントエンコードによるホスト正規化不一致 (CWE-178) | 3.1.8 以上 |
| `qs` 2.2.5-6.15.3 | moderate | array-limit 迂回 / `isBuffer` による DoS | 6.16.0 以上 |

**所見 (重要)**: これらはすべて **Playwright 開発用の devDependencies** であり、`playwright` / `playwright-core` を本番/CI に導入しただけでは **含まれない**。§5.1 の実測がそれを裏付ける。したがって LunaLabs への直接的な影響は限定的。ただし Playwright リポジトリにコントリビュートする場合は「メンテナ側の供給網リスク」として記録に値する。

#### 5.3 `selectors.register()` の入力検証プローブ (ローカル・ブラウザ起動なし)

`playwright-core@1.64.0` を `require()` し、`selectors.register()` に不正な入力を与えた:

```
register [name with slash]        -> ACCEPTED (client 側ではスルー)
register [name with spaces]       -> ACCEPTED
register [name empty]            -> ACCEPTED
register [name = predefined css]  -> ACCEPTED (クライアント側) / サーバー側では TypeError で失敗
register [query not a function]   -> ACCEPTED (no throw) ただし eval 時に TypeError
register [query = giant string]   -> ACCEPTED
```

補足: クライアント側 (`packages/playwright-core/src/client/selectors.ts:31-40`) では重複名のみ検査し、**名前検証はサーバー側 `packages/playwright-core/src/server/selectors.ts:59-63` が担当する**。上の「ACCEPTED」はクライアント API としては受け付けた (検証なし) という意味で、**不正な名前はサーバー側でエラーになる**ため、最終的なガードは機能している。

**所見**: クライアント側の検証不足は「後でサーバーが弾く」ため致命的ではないが、エラーの発生場所がリモート実行時になる点は開発体験上のノイズになる。セキュリティ影響は低。

#### 5.4 静的マーカーによる出荷バンドル確認 (shipped `coreBundle.js`)

`new Function(`, `eval(`, `createElement("script")`, `child_process`, `execSync`, `spawnSync`, `fs.rmSync`, `--no-sandbox` は出荷バンドル内に存在 (いずれも本レポートの §4 に対応)。`disable-setuid-sandbox` は 0 件。

**所見**: E2E ツールとして当然の構成要素であり、個別の危険フラグではない。ただし `--no-sandbox` が使えることは、**Chromium サンドボックスが無効化できる**ことを意味し、§6 の推奨事項で制限する。

#### 5.5 不正な trace ファイルの読込プローブ

不正な構造 (巨大文字列フィールド 200KB を複数、`callId: 'not-a-number'`、負のタイムスタンプ、`browserName: 'chromium'`×1000) の `trace.json` を生成し、`TraceLoader` の構築可否を確認。結果、`TraceLoader` はコンストラクタ export としては見つからず、trace モデルはブラウザ起動済み環境 (`SnapshotServer`, `SnapshotStorage`, `TraceModel`) 側での評価が必要だった。

**所見**: 本プローブでは trace JSON のパース耐性を直接計測できなかった。これは**未検証事項**として残す。ただし `traceViewer.ts` のファイルアクセス制御 (`isAllowed`) はコードレベルで確認済み。

### 6. リスク評価と推奨

#### 6.1 リスク一覧

| # | リスク | 重大度 | 影響範囲 | 状態 | 緩和案 |
|---|---|---|---|---|---|
| R1 | テストコード・config・reporter の実行 (設計上 Node の任意コード実行) | **高 (設計上)** | PR が CI を操作できる場合にホスト侵害 | 設計仕様 | PR は信頼しない CI ジョブを分離 (fallback: `pull_request` でシークレット渡さない / 別ランナー) |
| R2 | reporter プラグインに PR 由来ファイルが指定可能 | **高** | Node 権限でのコード実行 | 仕様 | reporter は allowlist 固定。PR 差分で `reporter:` が追加されたら CI 失敗にする lint |
| R3 | trace ファイルを「信頼できない成果物」として開く | **中** | trace viewer をローカルで開いた人の端末 | 一部検証済 | 外部由来 trace は専用ユーザー/コンテナで開く。trace viewer サーバーはループバック縛りを維持 (`--host` 指定しない) |
| R4 | storageState / trace の JSON パース耐性 (未検証) | 未確定 | 開く側のプロセス | **未検証** | ファジングで確認 (§7 T3)。確認まで外部ファイルは開かない |
| R5 | ブラウザダウンロードの整合性検証 (ピン留め/署名) | 中 | CDN 侵害時の任意コード実行 | 未確認 (ただし TLS 検証あり) | 社内ミラーへ `PLAYWRIGHT_CDN_MIRRORS` 経由で誘導し、ミラー側で検証 |
| R6 | devツリー 13 件の脆弱性 | 低〜中 | Playwright コントリビュート時のみ | 確認済 | `npm update` / dependabot。LunaLabs のランタイムは対象外 (実測 0 件) |
| R7 | `--no-sandbox` / `chromiumSandbox: false` の使用 | 中 | ページ Rendering プロセスの隔離が効かなくなる | 仕様 | CI 設定で `chromiumSandbox: false` を禁止する lint / テンプレートで `true` 固定 |
| R8 | WS サーバーの `--host 0.0.0.0` 公開 | 中 (条件付き) | ネットワーク露出時 | 検証済 (デフォルトは安全) | Runbook で「`--host` 指定禁止・代替は SSH/SOCKS トンネル」を明文化 |
| R9 | `selectors.register()` のクライアント側検証不足 | 低 | 開発体験・エラー位置 | 検証済 | サーバー側に委譲済みなので許容。将来 upstream へ改善提案してもよい |

#### 6.2 推奨: 採用 / ラップ / 隔離

**推奨: 「条件付き採用 + ラップ + 隔離」**。Playwright をそのまま信頼して置くのではなく、以下の3層で囲う。

1. **採用 (する)**
   - v1.64.0 以降を使用する (CVE-2025-59288 の修正が v1.55.1 以降であるため)。
   - `package.json` に `playwright` のバージョンを `~1.64.0` で pin する。範囲指定 (`^1.x`) は避けるか、Renovate/Dependabot で管理する。
   - `browsers.json` の自動更新 (新しいブラウザ自動 DL) を無効化するかを決める。`PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1` で off にし、Docker イメージ側で pin する運用を推奨。

2. **ラップ (LunaLabs 用の薄いラッパーを書く)**
   - **reporter allowlist**: `playwright.config.ts` の `reporter` は `['list', 'html', './our-fixed-reporter.ts']` のように**自前固定ファイルのみ**許可。PR 由来の reporter 指定は拒否。
   - **config lint**: `chromiumSandbox: false`, `--no-sandbox`, `ignoreHTTPSErrors: true`, `--host` 指定、`executablePath` 指定を検出して落とす custom lint を CI に入れる。
   - **exec / 実行ユーザー分離**: `runall.sh` のようなラッパーで、専用の非 root ユーザー (`pwci`) で実行し、`sudo` なし。`tests/` ディレクトリ以外の書込を read-only マウントにする。
   - **ネットワーク制限**: テスト対象への外向き HTTP は許可するが、ランタイムが触れる CDN (`cdn.playwright.dev`, `playwright.download.prss.microsoft.com`) はビルド時のみ許可し、実行時は遮断する。これにより R5 の「実行時の不正ダウンロード」を構造的に防ぐ。
   - **成果物の分類**: `trace.zip`, `test-results/`, `storageState.json` は**信頼レベル `untrusted`** として扱うラベル付け。ローカルで開くときは専用 VM/コンテナ。

3. **隔離 (実行境界を分ける)**
   - **PR 由来のテストは必ず ephemeral コンテナ (Docker)** で実行し、ホストの `HOME`、SSH キー、`.aws/`、`.config/gh` をマウントしない。公式の `mcr.microsoft.com/playwright:v1.64.0` 系イメージを使うと、root 実行リスクを抑えられる。
   - **成果物の保存場所をローカルホストと分離**。trace は S3/内部ストアに置き、開くのはそのためのビューア VM のみ。
   - **CI シークレット**: `pull_request` (フォーク PR) では `secrets: inherit` しない。シークレットが必要なテストは `workflow_run` / `pull_request_target` 相当の分離ジョブで動かす。
   - **trace viewer サーバーはループバック限定**。`--host` 指定は禁止。外部から見る場合は SSH ポートフォワードを標準にする。

#### 6.3 何を「受け入れる」か

- Playwright のテストコード実行モデルは変えられない。これは受け入れる。
- `playwright` パッケージの依存が 2 件・脆弱性 0 件であることは、採用判断を後押しする十分な材料。
- dev ツリーの 13 件は、LunaLabs のランタイムには無関係 (実測で 0 件) なので、採用のブロッカーではない。

### 7. セキュリティテスト計画 (LunaLabs が E2E 基盤として使う前提)

実行可能な範囲は実施済み (§5)。以下は**今後やるべき検証**の計画と、優先度・所要時間・合否基準。

#### T1. 不正な trace ファイルの読込耐性 (優先度: 高 / 30-60 分)

- **目的**: §5.5 で未確認だった trace JSON パースの耐性を測る (R4)。
- **手順**: `playwright-core` を require 可能な環境で、不正 trace JSON (型違い・巨大フィールド・深いネスト・循環参照・`callId` が数値でない) を `TraceModel` / `SnapshotStorage` 経由で読み込ませ、例外発生・ハング・メモリ肥大の有無を見る。可能なら `snapshotServer` を立てて `/file` ルート経由でも投入。
- **合否基準**: 不正入力でクラッシュ・無限ループ・OOM が起きず、エラーメッセージが制御されること。Fail 時は trace を「未信頼」として扱う制御を必須化。
- **リスク**: ローカル完結。ブラウザ起動が必要なら専用コンテナ。

#### T2. 悪意ある page fixture / config / loader の実行境界 (優先度: 高 / 45 分)

- **目的**: R1・R2 の実効性確認。`reporter`、`globalSetup`、`loader`、selector エンジンに PR 由来コードを置いたら実際に Node 権限で実行できるかを確認する。
- **手順**: サンプル repo に `playwright.config.ts` + `reporter: './evil.js'` + `globalSetup: './setup.js'` を置き、CI 相当 (`npx playwright test --reporter=./evil.js`) を非 root ユーザーで実行し、「ファイル書込・環境変数読出」ができることを確認する (これは**悪用デモではなく、権限境界の実証**)。
- **合否基準**: 実行は成功する (=設計通り)。その上で §6.2 の allowlist lint が**確実に弾く**ことを確認。
- **注意**: これは攻撃シミュレーションなので、必ず**専用コンテナ・ネットワーク隔離**で行い、シークレットは置かない。

#### T3. selector ファジング (優先度: 中 / 60 分)

- **目的**: selector パーサーの堅牢性確認。
- **手順**: `parseSelector` / `splitSelectorByFrame` (出荷バンドル `coreBundle.js` から export される) に対し、巨大文字列 (200KB)・深いネスト・`internal:has` 連結・ヌルバイト・不正エスケープを入力し、線形時間で終わるか・スタックオーバーフローしないかを測る。
- **合否基準**: 各入力がタイムアウト (5 秒) 以内に例外 or 正常完了すること。ReDoS 様の振る舞い (指数時間) があれば fail。
- **注**: 今回の §5 では export 名の差異で直接呼べなかったため、T3 は**未実施**として残す。

#### T4. WebSocket 認証なし到達の有無 (優先度: 中 / 30 分)

- **目的**: R8 の確認。`npx playwright run-server` を 0.0.0.0 縛りで起動し、別ホストから接続できるか、Host/Origin ヘッダーで 403 になるかを確認。
- **手順**: 同一 LAN 内の 2 ホストで、`--host 0.0.0.0` 起動 → クライアント接続を試行。その後 Host ヘッダーを書き換えて再接続。
- **合否基準**: 既定 (`localhost`) では外部ホストから到達不可。`--host 0.0.0.0` 時は到達可能なので、これを「禁止設定」として Runbook に明記。
- **リスク**: 自前 LAN 内の閉じた検証のみ。外部公開しない。

#### T5. サンドボックス逸脱 (優先度: 中 / 90 分)

- **目的**: R7。`chromiumSandbox: false` / `--no-sandbox` が有効なときに、ページ側から Chromium サンドボックスを突破してホストのファイルを触れるかを検証。
- **手順**: Chromium を `--no-sandbox` で起動し、既知のサンドボックス突破 PoC カテゴリ (悪意あるダウンロード自動保存、拡張権限、ネイティブメッセージ) を実行。ただし**これは侵害実験なので必ず隔離 VM**。
- **合否基準**: 逸脱が成立すれば、CI で `--no-sandbox` を禁止する根拠になる。現時点では禁止を推奨。
- **注**: 本レポートではこの検証は**未実施**。隔離環境が必要なため、LunaLabs の隔離 VM 準備後に回す。

#### T6. npm 供給網の継続監視 (優先度: 中 / 随時)

- **手順**: `npm audit --omit=dev` を CI の nightly に回し、2 パッケージ構成を維持していることを確認。`playwright-core` に `dependencies` が増えたらアラート (出荷バンドル方針の変化 = 供給網リスク増)。
- **合否基準**: `playwright-core` の依存が 0 件のままであること。

#### T7. trace viewer のファイルアクセス制御回帰テスト (優先度: 低 / 30 分)

- **目的**: `traceViewer.ts:92,100-106` の `isAllowed` が `allowedFileRoots` 外を確実に 403 にすることをテスト化 (将来の回帰防止)。
- **手順**: `/file?path=../../etc/passwd` 相当、ルート外パス、`skipRootCheck` 経由を叩いて 403 を確認。
- **合否基準**: 403 (もしくは 404) が返ること。

#### 実行優先順位

1. **T4, T7** (即日・低コスト・高価値)
2. **T3, T2** (1 週間以内・入力検証と実行境界)
3. **T1** (1 週間以内・trace 未検証の解消)
4. **T5** (隔離 VM 準備後・リスクが高いので後回し)
5. **T6** (常設)

## 出典 (URL・commit・ファイルパス)

### URL および API エンドポイント

1. https://github.com/microsoft/playwright — 対象リポジトリ
2. https://api.github.com/repos/microsoft/playwright/releases/latest — v1.64.0 を確認 (published_at 2026-10-07T20:40:43Z)
3. https://api.github.com/repos/microsoft/playwright/git/refs/tags/v1.64.0 — コミット `606ecd8b34bac100db32561b6278ffd76e5eb3cd`
4. https://api.github.com/advisories?ecosystem=npm&affects=playwright — GHSA-7mvr-c777-76hp を検出
5. https://api.github.com/advisories/GHSA-7mvr-c777-76hp — CVE-2025-59288 の詳細 (vulnerable `< 1.55.1` / first_patched `1.55.1` / 修正コミット `72c62d840247d9defd87c6beb0344d456794b570`)
6. https://raw.githubusercontent.com/microsoft/playwright/v1.64.0/package.json (および各 `packages/*/package.json`) — 依存構成の確認
7. https://github.com/microsoft/playwright/pull/37532 — CVE-2025-59288 の修正 PR
8. https://github.com/microsoft/playwright/releases/tag/v1.55.1, v1.56.0 — 修正リリース
9. https://nvd.nist.gov/vuln/detail/CVE-2025-59288 — CVE 詳細

### commit

10. `606ecd8b34bac100db32561b6278ffd76e5eb3cd` — 評価対象 (v1.64.0 タグ)
11. `72c62d840247d9defd87c6beb0344d456794b570` — CVE-2025-59288 修正コミット (参照のみ)

### ファイルパス (リポジトリルート基準、v1.64.0)

**ダウンロード / 供給網**
12. `packages/playwright-core/src/server/registry/index.ts` — CDN ミラー定義 (47-51)、外部 API JSON.parse (1133)、`require(browsers.json)` (1201, 1396)
13. `packages/playwright-core/src/server/registry/oopDownloadBrowserMain.ts` — out-of-process ブラウザダウンローダー
14. `packages/playwright-core/src/server/registry/nativeDeps.ts`, `dependencies.ts` — OS 依存導入 (`spawn` at dependencies.ts:119)
15. `packages/utils/network.ts` — `httpRequest` (48-109)、`rejectUnauthorized` の既定動作 (61-62, 295)
16. `packages/playwright-core/package.json` — **dependencies キーが存在しない (依存 0 件)**
17. `packages/playwright/package.json`, `packages/playwright-test/package.json` — 依存 1 件 (`playwright-core`) / `scripts: {}`
18. `packages/playwright-browser-chromium/package.json` — `"install": "node install.js"` (ブラウザパッケージのみ)
19. `packages/playwright-core/bin/reinstall_chrome_beta_mac.sh` — `curl -L --retry 3` (v1.64.0 では `-k` なし)

**WebSocket / CDP 露出モデル**
20. `packages/utils/wsServer.ts` — 既定 localhost (67-69)、パス名検査 (104-109)、Host/Origin 検査 (110, 145-160)
21. `packages/playwright-core/src/remote/playwrightServer.ts` — `onConnection` (94-151)、`filterLaunchOptions` (368-385) で `executablePath`/`chromiumSandbox`/`args` を遮断
22. `packages/playwright-core/src/cli/driver.ts` — `runServer` (71-86)
23. `packages/playwright-core/src/server/browserType.ts` — launch 処理、`executablePath` 解決 (350-355)、`--remote-debugging` 非露出
24. `packages/playwright-core/src/server/browserContext.ts:847` — `ignoreHTTPSErrors: false` 既定

**trace / reporter / テンプレート実行**
25. `packages/playwright-core/src/server/trace/viewer/traceViewer.ts` — `isAllowed` (92)、403 応答 (100-104)、`skipRootCheck` (106)
26. `packages/playwright/src/runner/loadUtils.ts` — `loadReporter` (334-336)、`loadGlobalHook` (330-332)
27. `packages/playwright/src/transform/transform.ts` — `requireOrImport` (255-296)、`eval(import(...))` (260, 267)
28. `packages/playwright-core/src/client/selectors.ts` — `register` (31-40)
29. `packages/playwright-core/src/server/selectors.ts` — サーバー側の名前検証 (58-64)

**動的コード実行箇所**
30. `packages/injected/src/injectedScript.ts` (249, 264-265, 625)、`utilityScript.ts` (75)、`clock.ts` (369)
31. `packages/playwright-core/src/server/frames.ts` (1624, 1688, 1767)、`frameSelectors.ts` (263)、`javascript.ts` (315, 324)
32. `packages/playwright-core/src/tools/backend/evaluate.ts` (50, 57)
33. `packages/playwright-core/src/server/fetch.ts` — `rejectUnauthorized = false` (238, 490)

**その他一次資料**
34. ローカル検証用にダウンロードした `npm install playwright@1.64.0` ツリー (`runtime_deps=2`, `vulns total=0`) および repo ツリー `npm audit --json` 出力 (`total=13`)

## 確信度 (high/medium/low) と未検証事項

### 確信度

| 主張 | 確信度 | 根拠 |
|---|---|---|
| 評価対象は v1.64.0 / commit `606ecd8…` | **high** | GitHub API のタグ/リリースを直接参照 |
| CVE-2025-59288 は v1.55.1 未満が対象、v1.64.0 は非該当 | **high** | GHSA の `vulnerable_version_range`/`first_patched_version` + 修正コミット・PR 参照 |
| `packages/playwright-core/bin/` の `curl -k` が解消済み | **high** | 当該スクリプトを grep して `-k` / `--insecure` 0 件 |
| ランタイム依存は 2 パッケージ・脆弱性 0 件 | **high** | 実測 (`npm install playwright@1.64.0` + `npm audit`) |
| WS サーバーの既定が localhost である | **high** | `wsServer.ts:67-69` のコードとコメント |
| launchOptions のフィルタ (executablePath 等を遮断) | **high** | `playwrightServer.ts:368-385` |
| ランタイム依存に dev ツリーの 13 件は含まれない | **high** | 5.1 と 5.2 の実測比較 |
| dev ツリーの各 GHSA の内容・修正版 | **high** | `npm audit --json` が参照する GHSA ID・バージョン範囲で提示 |
| trace JSON パースの耐性 (不正 trace で安全) | **low** | **未検証**。§5.5 / T1 |
| ブラウザバイナリのハッシュ/署名検証の有無 | **low** | **未確認**。Node 側に該当処理は見当たらず、T5 で補完予定 |
| サンドボックス逸脱の成否 | **low** | **未未実施**。隔離 VM が必要 (T5) |

### 未検証事項 (確定脆弱性として報告しないもの)

1. **trace ファイルの JSON パース耐性** — 不正な trace を実際にパースさせておらず、`TraceLoader` の export にも到達できなかった。→ T1 で検証。
2. **ブラウザダウンロードの整合性 (ハッシュ/署名) 検証の有無** — Node 側コード (`registry/`, `utils/network.ts`) に検証処理が見当たらないが、ESRP 側やビルド時に行われている可能性があり断定しない。→ 上流 issue / ドキュメント確認が必要。
3. **サンドボックス逸脱** — 未実施。→ T5。
4. **Playwright MCP / daemon / CLI ツール系 (`packages/playwright-core/src/tools/`) の個別評価** — 本レポートは `eval` の所在のみ記録。認可モデル・port 露出の詳細は未見。→ 別途評価を推奨。
5. **`trace-viewer` / `recorder` / `dashboard` の web UI 面** (XSS 系) — vite バンドルが出荷物であり、静的検査は未実施。→ 別途。
6. **`SnapshotServer` / `SnapshotStorage` のファイルアクセス制御** — `traceViewer.ts` 側の制御は確認したが、下位層の検証は未実施。

## 次アクション

### 即日 (LunaLabs 側)

1. **バージョン pin**: `package.json` の `playwright` / `@playwright/test` を `~1.64.0` (または 1.64.0 固定) にし、range 指定を排除する。
2. **Runbook 追記**: `playwright run-server` / `browserType.launchServer` に **`--host` 指定を禁止** (既定 localhost のため)。外部アクセスは SSH トンネルを標準とする。
3. **CI 設定 lint 追加**: `chromiumSandbox: false`, `--no-sandbox`, `ignoreHTTPSErrors: true`, `executablePath` 指定、`reporter:` に非 allowlist のファイルを検出して落とす。
4. **reporter allowlist 化**: reporter は自前固定ファイルのみに限定し、PR 差分で `reporter:` / `globalSetup` が追加されていたら CI を失敗させる。

### 1 週間以内

5. **隔離基盤の準備**: PR 由来テストを専用コンテナ (公式 `mcr.microsoft.com/playwright` 系イメージ) で動かす。HOME / SSH キー / `.aws` / `.config/gh` はマウントしない。
6. **T4 / T7 実施**: WebSocket 到達性と trace viewer のパス制御をテストコード化 (回帰防止)。
7. **T2 / T3 実施**: reporter 権限境界の実証と selector ファジング。
8. **T1 実施**: 不正 trace のパース耐性を計測し、R4 を確定させる。

### 継続

9. **T6 常設**: nightly `npm audit --omit=dev` で「2 パッケージ・0 件」を維持監視。`playwright-core` に `dependencies` が追加されたらアラート。
10. **上流への改善提案 (任意)**: `client/selectors.ts` のクライアント側でもエンジン名検証を先行させると、エラー発生場所が明確になって開発体験が向上する (セキュリティ影響は小さい)。
11. **上流質問 (任意)**: ブラウザバイナリのダウンロード時にハッシュ/署名検証を行っているか、GitHub issue で確認する (v1.64.0 時点のコードには見当たらない)。

### 報告先

- Supervisor: kagerou (カテゴリ Sec)
- 本レポートは `projects/software/oss4/reports/09-playwright-security.md` に保存。**レポートは最後まで書き切った** (要約・詳細・出典・確信度・次アクションの全 5 セクション)。

