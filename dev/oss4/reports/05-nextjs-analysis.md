# 05-nextjs-analysis

- カテゴリ: A
- 対象: next.js (vercel/next.js) — 解析ツリー: canary @ bdcfe429d8c80cf54115fbaba56b6a81bbad9395 (`v16.5.0-canary.7`) / 参照 stable: `v16.4.0` / 運用対象: `v14.2.35`
- URL: https://github.com/vercel/next.js
- 実施日: 2026/10/11 (JST) / 収集は 2026/10/10 15:50–16:15 UTC 頃
- 実行者: yoinagi (v1) — Supervisor [kagerou] のサブエージェント (カテゴリ A)

## 要約 (3行以内)

Next.js 16.5.0-canary を `--depth 1 --filter=blob:none` で clone し、モノレポ構成・RSC/Flight・Server Actions・standalone 出力・キャッシュ階層・イメージオプティマイザを一次資料で確認した。
LICENSE は `license.md` 実物で MIT (Copyright (c) 2025 Vercel, Inc.)。LunaLabs の運用版 14.2.35 は GHSA の脆弱バージョン範囲に該当する案件が複数あり、standalone 運用かつ Linux ホストのため一部は条件付きで影響限定と判断した。

## 詳細

### 1. バージョン特定とライセンス (事実)

| 項目 | 値 | 根拠 |
|---|---|---|
| 取得ツリー | canary、commit `bdcfe429d8c80cf54115fbaba56b6a81bbad9395` | `.git/refs/heads/canary`、`.git/packed-refs` (`refs/remotes/origin/canary`) |
| packages/next の version | `16.5.0-canary.7` | `packages/next/package.json` L3 |
| 最新 stable タグ | `v16.4.0` (commit `e273d5b2e869d0be06c0e86f788e1594f9dd40cf`) | GitHub Tags API |
| 14.2 系の最大 patch | `v14.2.35` (commit `ffd69e61f5e11b31e93bfd7cb2a48e545f50e6fa`) | Tags API / matching-refs (`v14.2.3` 接頭辞で 14.2.30〜35 までを確認、`v14.2.4`/`v14.2.5`/`v14.2.6` 接頭辞は安定版 1 件のみで 14.2.40 以降は不存在) |
| LICENSE | MIT / `Copyright (c) 2025 Vercel, Inc.` / `"license": "MIT"` | リポジトリ根 `license.md`、`packages/next/package.json` L6 |

clone は `git clone --depth 1 --filter=blob:none` (作業ディレクトリ `C:\Users\neko-\AppData\Local\Temp\opencode\nextjs`)。shallow clone のため履歴検索は行っていない。

### 2. モノレポ構成 (事実)

```text
packages/  next, create-next-app, next-swc, next-rspack, next-mdx, next-env,
           next-bundle-analyzer, next-codemod, next-playwright, font,
           eslint-config-next, eslint-plugin-next, eslint-plugin-internal,
           next-plugin-storybook, next-polyfill-module, next-polyfill-nomodule,
           next-routing, react-refresh-utils, third-parties, devlow-bench
crates/    Rust (SWC 由来),  turbopack/, turbo/, rspack/, patches/
apps/, examples/, docs/, errors/, test/, evals/, bench/
```

`packages/next/src/` の主要ディレクトリ: `client/`, `server/`, `pages/`, `build/`, `export/`, `api/`, `compiled/` ( vendored npm 依存を同梱 )、`cli/`, `bin/`, `shared/`, `telemetry/`, `trace/`。

補足 (事実): `license.md` はルート直下。`packages/` 配下の各パッケージは `license: MIT` を個別に宣言。

### 3. 主要モジュールの対応付け (事実: パスは実ファイル)

| 機能 | 主なファイル |
|---|---|
| App Router 描画 | `packages/next/src/server/app-render/` (`app-render.tsx`、`flight-render-result.ts`、`use-flight-response.tsx`、`walk-tree-with-flight-router-state.tsx`、`strip-flight-headers.ts`、`parse-and-validate-flight-router-state.tsx`、`action-handler.ts`、`module-loading/`、`metadata-inserting/`、`segment-config/`) |
| Pages Router | `packages/next/src/pages/`、`server/route-definitions/pages-route-definition.ts` ほか |
| Server Actions | `packages/next/src/server/app-render/action-handler.ts` (1482 行) |
| RSC / Flight トランスポート | `packages/next/src/compiled/react-server-dom-webpack/`、`compiled/react-server-dom-turbopack/` (および `-experimental`) |
| Client runtime (App Router) | `packages/next/src/client/app-dir/`、`client/components/router-reducer/`、`client/flight-data-helpers.ts` |
| ビルド (Webpack) | `packages/next/src/build/`、`build/webpack/`、`build/webpack-build/`、`build/webpack-config-rules/` |
| ビルド (Turbopack) | `packages/next/src/build/turbopack-build/`、`build/adapter/`、`build/swc/` (Rust 側は `crates/`, `turbopack/`) |
| Middleware | `packages/next/src/server/web/` (exports=NextRequest/NextResponse、sandbox、spec-extension)、`build/webpack/plugins/middleware-plugin.ts` |
| イメージオプティマイザ | `packages/next/src/server/image-optimizer/` (transform.ts, get-image-size.ts, detect-content-type.ts, extract-etag.ts, get-max-age.ts, image-type.ts, get-previously-cached-image-or-null.ts) |
| next.config | `packages/next/src/server/config-shared.ts` (`NextConfigComplete`, `defaultConfig`)、`server/config.ts` |
| サーバ基盤 | `packages/next/src/server/base-server.ts` (約 121 KB)、`server/lib/router-server.ts`、`server/lib/start-server.ts` |
| キャッシュ | `server/response-cache/` (Full Route Cache)、`server/lib/incremental-cache/` (Data Cache)、`server/use-cache/` (`'use cache'` / Cache Components)、`server/lib/route-cache-key.ts` |
| 開発時 MCP | `packages/next/src/server/mcp/` |

Static export は `server/export/` (worker.ts で並列 export)。`@next/env` や `next-env` も workspace パッケージとして同梱。

### 4. standalone 出力の構成 (事実 / 一部推測)

生成処理は `packages/next/src/build/index.ts` の `writeStandaloneDirectory()` (L851〜)。`copyTracedFiles()` の引数から、出力物の構成は以下の通り (事実: 呼び出し論拠)。

```text
.next/standalone/
  <outputFileTracingRoot からの相対パス>/      # アプリのappDir相当
    package.json (next build に必要なもの)
    next.config.js
    .env / .env.production
    public/
    .next/
      BUILD_ID
      required-server-files.json  (SERVER_FILES_MANIFEST)
      server/  (app/, pages/, chunks/, middleware.js, route-cache/, ...)
      static/
  node_modules/  (copyTracedFiles が解決したトレース分のみ)
```

- `.next/standalone/.next/required-server-files.json` (`SERVER_FILES_MANIFEST + '.json'`) が必須ファイル一覧 (L885–888)。
- middleware がある場合は `.next/standalone/**/server/middleware.js` もコピー (L909–923)。
- `.next/server/pages` と `.next/server/route-cache` も再帰コピー (L925–958)。`route-cache` は prerender 済みページを持ち運べることを意味する。
- 起動は standalone 出力先の `server.js` を `node server.js` (Next.js 側の起動スクリプトは `packages/next/src/server/lib/start-server.ts`、実體は `packages/next/dist/server/...`)。
- 推測: standalone の `node_modules` にはフル依存は入らず、`copyTracedFiles` (nft) が解決した依存のみが入る。→ Raspberry Pi への「持ち出しビルド」が成立する根拠。**未検証**: standalone にネイティブバイナリ (`@next/swc-linux-arm64-gnu` 等) が含まれるか。未確認点として後述。

### 5. ルーティングとキャッシュ (事実 + ラベル付き推測)

Next.js 16 のキャッシュは 4 層に分かれ、16 から `cacheComponents` が既定 false (`config-shared.ts` `defaultConfig` L2335) で `'use cache'` ディレクティブと `cacheLife` プロファイル (`defaultConfig.cacheLife`, L2336–2372) で制御される。

| 層 | 実装 | デフォルト/キー |
|---|---|---|
| Router Cache (client) | `client/components/router-reducer/`、`create-router-cache-key.ts` | 動的セグメントは `` `${segment[0]}|${segment[1]}|${segment[2]}` `` (param\|value\|type) をキーにする |
| Full Route Cache | `server/response-cache/` (`ResponseCache`, `toResponseCacheEntry`) | RouteKind + ソースルート (`server/lib/route-cache-key.ts` `getResponseCacheOwner`)。`ROUTE_CACHE_DIRECTORY = 'route-cache'`。TTL は `NEXT_PRIVATE_RESPONSE_CACHE_TTL` (既定 10 秒、minimal mode) |
| Data Cache (fetch) | `server/lib/incremental-cache/` (`IncrementalCache`, `CacheHandler`) | `cacheHandler` (`NEXT_CACHE_HANDLER_PATH`)、`cacheMaxMemorySize` 既定 50 MB (`defaultConfig` L2294) |
| ISR / 再生成 | prerender は `server/app-render/` の `postponed`/`resume-data-cache` (+ `staticPageGenerationTimeout` 既定 60、`expireTime` 既定 31536000 = 1 年) | `revalidateTag`/`revalidatePath`/`unstable_cache` は `server/app-render/action-handler.ts` の `executeRevalidates` (L1512) で render 前に適用 |

クールな点 (事実): Server Action が render フェーズに入る直前 (`requestStore.phase = 'render'`) に `synchronizeMutableCookies()` (L1503) と `executeRevalidates()` (L1512) を呼び、Action の副作用を前提通りにレンダリングへ反映している。

推測 (要検証): LunaLabs が 14.2.35 を使う場合、上の `'use cache'` / `cacheComponents` / `cacheLife` は存在しない。14.2 系列で「キャッシュ」に相当するのは `fetch` の Data Cache (`unstable_cache`、`incremental-cache`) と Pages/App の ISR および Full Route Cache で、`next.config.js` で `fetchCache`、`experimental.isrFlushToDisk` 等の制御が必要。→ 16 の文脈で語るとズレるので注意。

### 6. リバースエンジニアリング

#### 6.1 RSC のワイヤフォーマット (Flight) (事実)

Flight ストリームの実体は Next.js ではなく、同梱した React の `react-server-dom-webpack` / `react-server-dom-turbopack` (実験版も) である (`packages/next/src/compiled/react-server-dom-webpack/`, `compiled/react-server-dom-turbopack/`)。Next.js 側の責務はトランスポート (HTTP 層) とストリームの取扱い。

要点 (事実):
- RSC レスポンスの Content-Type は `text/x-component` (`client/components/app-router-headers.ts` L16 `RSC_CONTENT_TYPE_HEADER`)。クライアントは `RSC` リクエストヘッダ (`RSC_HEADER`) を付ける (L1)。
- App Router クライアントは RSC ペイロードを `RSC_HEADER` + `x-nextjs-...` 群で運ぶ。`:route` はナビゲーション用のフェッチ、`?` `_rsc` クエリ (`NEXT_RSC_UNION_QUERY`, L32) はキャッシュバスター兼 union 管理。
- Flight ヘッダ群 (`FLIGHT_HEADERS`, L24–30): `rsc`, `next-router-state-tree`, `next-router-prefetch`, `next-hmr-refresh`, `next-router-segment-prefetch`。
- サーバ側は `strip-flight-headers.ts` でこれらを落とし、`walk-tree-with-flight-router-state.tsx` でツリーを部分再描画、`parse-and-validate-flight-router-state.tsx` でルータ状態を検証する。**検証がある場所がセキュリティ境界** (Router State Tree はクライアント入力)。
- `flight-render-result.ts` は `FlightRenderResult` が `contentType: 'text/x-component'` 固定 (L15) で、HTML と誤解釈されないようにしている (L6 コメント)。

Flight の行形式 (テキストプロトコル) の一次資料は同梱 React 内 (`react-server-dom-webpack` の `flightClient`/`flightServer` 実装)。**未検証**: 本調査では行フォーマットのトークン (`0:`/`1:`/`2:` や `$` 参照、`T` テキストチャンクなど) を同梱コードから読んで確認する時間が取れなかった。RSC フォーマット仕様の正確な文法は React 公式 RFC / `react-server-dom-webpack` 実装を参照されたい。

#### 6.2 Server Actions の POST プロトコル (事実: 16 canary の実装)

`packages/next/src/server/app-render/action-handler.ts` から読み取れる四点。

1. **トリガヘッダは小文字 `next-action`** — `ACTION_HEADER = 'next-action'` (`client/components/app-router-headers.ts` L2)。欠落時は `InvariantError("Missing 'next-action' header.")` (L1528)。14.2.35 では `ACTION = 'Next-Action'` と大文字 (`v14.2.35/packages/next/src/client/components/app-router-headers.ts`)。HTTP ヘッダ名は case-insensitive なので送信自体は同一だが、Next.js 内部の照合・サニタイズの差異は意識すべき。
2. **Action ID はサーバモジュールマップ (server-reference-manifest) 由来** — `getActionModIdOrError()` (L1522) は `serverModuleMap[actionId]` を引き、未定義ならエラー (`getActionNotFoundError` / `getInvalidServerReferenceIdError`, L1541–1543)。不正 ID は `mightBeServerReferenceId()` で弾く (L1534–1541)。コメントどおり「未知 ID はデプロイずれか不正 POST」として扱う。
3. **MPA フォールバック (JS なし) の FormData 事前検証** — `areAllActionIdsValid()` (L1558)。`$ACTION_` prefix (L1549) のフィールドだけを走査し、`$ACTION_ID_` は `isInvalidActionIdFieldName()`、`$ACTION_REF_` は「最大 2 件」(`<form action>` と `<input type=submit>` 由来) を超えたら false (L1580–1585)、記述子は `{"id":"` 始まりを必須 (L1613) とし、React の `decodeAction` と同じ規則を Next.js 側で先に検証する。**セキュリティ的に対策が二重化されている点が重要** (不正 ID を React デコーダに渡す前に落とす)。
4. **結果の返し方** — ActionResult は `FlightRenderResult` (Content-Type `text/x-component`) で返し、`x-action-revalidated` と `x-nextjs-action-not-found` (client/components/app-router-headers.ts L39, L44)、`next-action` ヘッダは後続処理で除去 (L474 コメント)。

#### 6.3 ビルドマニフェスト構造 (事実: 生成コードとプラグイン)

`build/index.ts` 系が `distDir` に書く主要マニフェスト (ファイル名は定数、実ファイル名は `build/manifests/formatter/format-manifest.ts` と `build/index.ts` の書込呼び出しから確認):

| マニフェスト | 用途 | 参照 |
|---|---|---|
| `app-build-manifest` | App の ルート/ページごとの JS/CSS チャンク対応 | `build/index.ts` |
| `build-manifest` | ページ→チャンク群 | 〃 |
| `pages-manifest` | Pages Router のページ→server/browser | 〃 |
| `middleware-manifest` | Edge 関数定義、`version: 3` | `build/webpack/plugins/middleware-plugin.ts` L59–64 (`sortedMiddleware`, `middleware{}`, `functions{}`) |
| `server-reference-manifest` | Server Action / Server Component の ID→モジュール解決表 | `action-handler.ts` の `ServerModuleMap` |
| `functions-config-manifest` | edge/node の functions 割当 | `build/index.ts` |
| `images-manifest` | `{ version: 1, images }` | `build/index.ts` L845–848 |
| `required-server-files` | standalone 用の必須ファイル一覧 | `build/index.ts` L2055–2057 |
| `react-loadable-manifest` | dynamic import 事前ロード情報 | `build/index.ts` |
| `route` 系 | `routes-manifest` (rewrites/redirects/headers 解決順) | `build/generate-routes-manifest.ts` |

マニフェスト writer は `build/manifests/formatter/format-manifest.ts` に集約 (JSON 書出の共通整形)。**推測 (要検証)**: 各マニフェストのスキーマ全文は未読。`format-manifest.ts` は本調査では存在パス確認のみ。

### 7. 評価

#### 7.1 保守状況 (事実 + 推測)

- canary は 1 日複数回リリース (canary.0→7 が 2026/10/07〜10/09 に発行)。stable `v16.4.0` が最新。
- リリースノートに Corepack/Turborepo/React/SWC のバージョン追従が毎回あり (例: canary.3 で "Upgrade Rust toolchain nightly-2026-10-04", "Bump to swc v81")。= 活発にメンテナンスされている (推測: Vercel 社主導で専任チームが運用)。
- Next.js 16 系で `releases/lts/*` 固定 ref 運用に移行 (canary.6 "Replace versioned release branches with fixed `releases/lts/*` refs")。= 安定版系列の保守期間がブランチ運用で明示化 (推測)。
- CVE 対応も高頻度で、2026/07 と 2026/09 にまとまったセキュリティリリース (下記)。

#### 7.2 LunaLabs 用途適性

| 観点 | 評価 | 根拠 |
|---|---|---|
| ライセンス | 適合 (MIT) | `license.md` 実物 |
| Raspberry Pi 実運用 | 適合。standalone 出力で「必要最小 node_modules」配布が可能 | `build/index.ts` `writeStandaloneDirectory()` |
| alice-webui unit 化 | 適合。standalone の `server.js` を systemd unit の ExecStart に | 同上 (運用形は推測) |
| App Router (RSC) を使うか | **不適ではなく過剰の可能性**。RSC は Node サーバ前提で SSR を要し、管理 UI (内部数ユーザー) には CSR/SSG で足りる | 設計判断 (提案ではない) |
| Server Actions | **有用**。フォーム主体の管理 UI (設定変更/トグル) に向く。ただし SSRF 系 CVE の温床になり得る (下記) | `action-handler.ts` + GHSA |
| 16 への即アップグレード | 非推奨。14.2.35 からの major 差分 (`'use cache'`, `cacheComponents`, Turbopack 既定, Proxy リネーム等) が大きく、工数が見合わない | `config-shared.ts` experimental 群の変遷から推測 |
| 代替: Vite + React SPA | **推奨候補**。管理 UI (社内・認証済み) なら SSR 不要。RPi 上はビルド済み静的ファイルを nginx/Caddy が serve するだけで Node プロセス不要 | 推論 |
| 代替: Astro | 部分的に有効。Islands アーキテクチャ + MD/コンテンツ向けだが管理 UI の動的フォーム向きではない | 推論 |

統合工数の目安 (提案/推測):
- 現状維持 (14.2.35 + standalone): **低**。変更なし。
- 15.5.x / 16.x へ更新: **中〜高**。`middleware.ts`→`proxy.ts` 等の非推奨置換、`next/legacy/image` 廃止、`images.domains`→`remotePatterns`、`experimental.ppr` 等フラグの名前変更、キャッシュ既定値の反転。目視 1〜2 週間 (テスト込み)。
- Vite+React SPA へ全面移行: **高** (初期は高い) が、Node サーバ・RSC/Flight・Turbopack の保守負担と CVE 露出面が消える。記事・ダッシュボード系の構成なら中程度で済む可能性。

#### 7.3 クリーンルームリライト可能モジュール (提案)

優先度 1: **イメージ最適化の ETag / Cache-Control 解析**
- 対象: `packages/next/src/server/image-optimizer/extract-etag.ts` (29 行) と `get-max-age.ts` (32 行)。
- 仕様: `getHash()` は `sha256` → `base64url` (URL-safe) ダイジェスト。`extractEtag(etag, imageBuffer)` は上流 ETag があればそれを base64url 化 (キャッシュファイル名に使うため)、なければ画像バッファのハッシュ。`getMaxAge(str)` は `cache-control` をパースして `s-maxage` → `max-age` の順で採用、引用符を除去して `parseInt`、失敗時 0。
- 再実装の利点: Next.js 本体に依存せず、Cloudflare/nginx/Rust 製プロキシ (CometOS 側の HTTP スタック) でも同じ ETag 規則を再現できる。`extract-etag.ts` は 28 行、`get-max-age.ts` は 31 行と小さく、仕様 (sha256+base64url / s-maxage>max-age / 引用符除去 / 既定 0) を読むだけで完全に再実装可能。
- 推奨手順: ① 元ファイルを「仕様メモ」に落とす (引用は短く) → ② テストベクタ (空ヘッダ、`s-maxage=60, max-age=0`、引用符付き `max-age="120"`、上流 ETag あり/なし) を自作 → ③ 別言語 (Rust/Go) で実装 → ④ 元ファイルとの差分確認は行わず、テストのみで照合。
- 注意: 警告ヘッダや strong/weak ETag (`W/"..."`) の扱いは Next.js 実装には含まれない。CloudFormation 的な互換は不要。

優先度 2: **`create-router-cache-key.ts` (11 行)**
- 対象: `packages/next/src/client/components/router-reducer/create-router-cache-key.ts`。
- 仕様: セグメントが配列 (動的セグメント) なら `` `${param}|${value}|${cacheType}` `` を返し、文字列ならそのまま。React の Flight ツリーのキャッシュキー規則。
- 用途: RSC/Router Cache のインメモリ LRU を自作する際のキー設計参考。ただし Next.js の内部キーに依存するため、単体再実装の価値は限定的 (優先度 1 を推奨)。

優先度 3: **`parse-and-validate-flight-router-state.tsx` 相当の検証ロジック**
- Router State Tree はクライアント送信ヘッダ (`next-router-state-tree`) 由来で、**信頼できない入力**。Next.js は同ファイルで検証する。LunaLabs が同等の「クライアント指定ツリー/セグメントを信頼する」設計をするなら、ここは必ず独自実装すべき (Next.js 流用ではなく原則として)。
- 規模が大きい (TSX・React 依存) ため、今回は「設計原則」として提案に留める。

### 8. 既知の脆弱性パターン (一次資料で確認できた範囲)

以下は GitHub Security Advisory API (`/repos/vercel/next.js/security-advisories`) から2026/10/10 時点で取得した **published** なもの。`14.2.35` が範囲内かを明記。

| GHSA / CVE | 内容 | 影響範囲 (npm) | 14.2.35 該当 | CVSS v4 | 想定される攻撃 |
|---|---|---|---|---|---|
| GHSA-6gpp-xcg3-4w24 / CVE-2026-64642 | Middleware/Proxy バイパス (Turbopack + i18n locales 単一) | `>= 16.0.0 < 16.2.11` | **該当なし** | 8.3 (high) | middleware 認証の迂回。CWE-285 |
| GHSA-p9j2-gv94-2wf4 / CVE-2026-64645 | `rewrites()`/`redirects()` の destination hostname を動的セグメントから作ると SSRF / Open Redirect | `>= 12.0.0 < 15.5.21`、`>= 16.0.0 < 16.2.11` | **該当 (範囲内)** | 8.3 (high) | SSRF (CWE-918)。回避: hostname 部分を `(?<region>[a-z0-9-]+)` 等に制限 |
| GHSA-89xv-2m56-2m9x / CVE-2026-64649 | Server Actions の forward/redirect で Host 系ヘッダ由来の SSRF | `>= 14.1.1 < 15.5.21`、`>= 16.0.0 < 16.2.11` | **該当 (範囲内)** | 8.3 (high) | SSRF + middleware/proxy 認証の内部値取得。**`next start`/standalone は 14.2 以降 Host を固定** (advisory 本文)。回避策: `__NEXT_PRIVATE_ORIGIN` を設定 |
| GHSA-68g3-v927-f742 / CVE-2026-64648 | リクエストボディ付き fetch のレスポンスキャッシュ混同 (別 body のキャッシュを返す) | `>= 13.0.0 < 15.5.21`、`>= 16.0.0 < 16.2.11` | **該当 (範囲内)** | 6.0 (medium) | 他ユーザの POST レスポンス機密漏洩。Pages Router は対象外 |
| GHSA-4c39-4ccg-62r3 / CVE-2026-64646 | Server Action の無制限ペイロード (Edge runtime) | `>= 13.0.0 < 15.5.21`、`>= 16.0.0 < 16.2.11` | **該当 (条件付き)** | 6.3 (medium) | メモリ逼迫 DoS。回避: 5 MiB 上限をプロキシで |
| GHSA-2xp9-vwfh-vxw4 (CVE なし) | 画像最適化の AVIF を `sharp`/`libheif` 経由で処理する際の RCE。対策として AVIF 最適化は無効化 | `>= 10.0.0 < 15.5.24`、`< 16.3.3` | **該当 (範囲内)** | 9.5 (critical) | 未認証 RCE。Next.js 側は最適化無効化で対処 |
| GHSA-p293-qw3h-jr36 / CVE-2026-75604 | Windows ファイルシステム上でのパストラバーサル RCE | `>= 13.4 < 15.5.24`、`>= 16.0 < 16.3.3` | **該当 (範囲内)** | 9.0/9.5 (critical) | 未認証 RCE。**Windows ホスト限定**、Linux (RPi) は対象外 |
| GHSA-mcj8-r9mp-w47p / CVE-2026-94484 | ルートの catch-all + SSG/ISR によるキャッシュポイズニング (cross-user 内容置換・持続 DoS) | `>= 16.0.0`、`>= 15.0.0` | **該当なし (14.2 は対象外)** | 6.3 (medium) | 単一の細工リクエストで応答キャッシュ汚染 |
| GHSA-4jqv-mc3x-m676 / CVE-2026-94543 | self-hosted Pages Router の SSG/ISR キャッシュ poisoning (別ルートの内容で置換) | `>= 15.0.0`、`>= 16.0.0` | **該当なし** | 6.3 (medium) | Vercel 配下は対象外 |
| GHSA-39w2-rjm5-chcv / CVE-2026-94486 | `next dev` の MCP エンドポイントでオリジン未検証の情報漏洩 | `>= 16.0.0` | **該当なし** | 2.3 (low) | 開発サーバのみ。`next dev` を使う場合のみ |
| GHSA-cjq9-62q9-8jv4 / CVE-2026-94483 | 画像最適化の SSRF (allow-list 内 remotePatterns を用いたプライベート IP 到達) | `>= 16.0.0 < 16.3.?` | **該当なし** | 8.3 (high) | `images.remotePatterns` 設定時のみ |
| GHSA-f87g-xv8r-7p7x / CVE-2026-94485 | metadata image ルートで `dynamicParams` を無視して情報漏洩 (webpack ビルド) | `>= 16.0.0` | **該当なし** | 6.3 (medium) | opengraph-image / twitter-image |
| GHSA-vcvr-r3jv-pc5j / CVE-2026-94545 | Node `ImageResponse` (`next/og`) の RCE (SVG 由来) | `>= 16.2.0 < 16.3.6` | **該当なし** | 9.5 (critical) | 攻撃者制御値を SVG に渡す場合 |
| GHSA-h694-7cp9-m8p3 / CVE-2026-103004 | `'use cache'` 入れ子の root param 誤キーイングで別 param 値の内容が漏洩 | `16.3.0` | **該当なし** | 6.3 (medium) | Cache Components 有効時のみ |
| GHSA-3w37-wq28-93x7 / CVE-2026-94544 | Draft Mode と `use cache` fill の共有で未公開内容が通常レスポンス/永続化ページに混入 | `16.3.0` | **該当なし** | 6.3 (medium) | Draft Mode preview + Cache Components |

**LunaLabs (14.2.35, self-hosted standalone, Linux) への読み替え**
- 影響あり得るもの: **CVE-2026-64645 (SSRF via rewrites)**, **CVE-2026-64649 (SSRF via Server Actions Host)**, **CVE-2026-64648 (fetch body キャッシュ混同)**, **CVE-2026-75604 (Windows 限定なので RPi 上は該当外、ただし Windows 開発機上で動かす場合は該当)**, **GHSA-2xp9-vwfh-vxw4 (AVIF 画像最適化 RCE)**。
- 影響なし (バージョン範囲外): middleware bypass (Turbopack+i18n)、cache poisoning (SSG/ISR)、MCP 情報漏洩、metadata image、next/og、`'use cache'` 系。これらは 15/16 系の機能・既定値に依存。
- ただし **14.2.35 は既にメンテナンス終了版**であり、上記 5 件の修正版 (15.5.21 / 15.5.24) は 14.2 系には提供されていない。→ 14.2 のまま据え置く運用は容認できない (判断はユーザー側)。

推測 (要検証):
- LunaLabs の WebUI が `rewrites()`/`redirects()` を使っていなければ 64645 は実質無影響。
- Server Actions を使っていなければ 64649 / 64646 は対象外。
- `images.remotePatterns` / `_next/image` を使っていなければ AVIF/SSRF 系は対象外。
- standalone 運用なら Host 固定されるため 64649 は緩和される (advisory 本文のとおり) が、**上流プロキシが Host を上書きしない**前提の確認が必要。

### 9. 出典 (URL・commit・ファイルパス)

1. ローカル clone: `C:\Users\neko-\AppData\Local\Temp\opencode\nextjs` — commit `bdcfe429d8c80cf54115fbaba56b6a81bbad9395` (refs/heads/canary、`packages/next/package.json` version `16.5.0-canary.7`)
2. リポジトリ根 `license.md` — MIT License (MIT), Copyright (c) 2025 Vercel, Inc. (`packages/next/package.json` L6 `"license": "MIT"`)
3. `packages/next/src/client/components/app-router-headers.ts` (L1–L44) — RSC/Action/Flight ヘッダ定義、`text/x-component`
4. `packages/next/src/server/app-render/action-handler.ts` (L474, L1490–1606, L1522–1547, L1549–1636) — Server Action POST プロトコル、ID 事前検証、revalidate 適用
5. `packages/next/src/build/index.ts` (L845–964 画像マニフェスト / standalone 書出、L2055–2057 required-server-files、L2218, L4746, L4783–4785) — standalone 出力構造
6. `packages/next/src/build/webpack/plugins/middleware-plugin.ts` (L44–64, L76) — `MiddlewareManifest` version 3 構造
7. `packages/next/src/server/config-shared.ts` (L2281–2400 `defaultConfig`) — `cacheMaxMemorySize` 50MB, `cacheComponents: false`, `cacheLife` プロファイル, `output`/standalone
8. `packages/next/src/server/image-optimizer/extract-etag.ts` (29 行) および `get-max-age.ts` (32 行) と `transform.ts` (L105, L180–183 AVIF パス) — 画像最適化 ETag/Cache-Control/AVIF
9. `packages/next/src/client/components/router-reducer/create-router-cache-key.ts` (11 行) — Router Cache キー規則
10. `packages/next/src/server/app-render/flight-render-result.ts` (L8–19) — FlightRenderResult の `text/x-component` 固定
11. `packages/next/src/server/lib/router-server.ts` (L465, L519, L671) — middleware 実行フロー
12. `packages/next/src/server/lib/route-cache-key.ts` (L13–35) — ResponseCacheOwner / ROUTE_CACHE_DIRECTORY
13. `packages/next/src/server/response-cache/index.ts` (L24–60) — response cache TTL / minimal mode
14. GitHub API: https://api.github.com/repos/vercel/next.js/releases (canary.0〜7)、https://api.github.com/repos/vercel/next.js/tags (`v16.4.0`)、https://api.github.com/repos/vercel/next.js/git/matching-refs/tags/v14.2. (`v14.2.35` が 14.2 系最大)
15. GitHub Security Advisory API: https://api.github.com/repos/vercel/next.js/security-advisories — GHSA-6gpp-xcg3-4w24 (CVE-2026-64642), GHSA-p9j2-gv94-2wf4 (CVE-2026-64645), GHSA-89xv-2m56-2m9x (CVE-2026-64649), GHSA-68g3-v927-f742 (CVE-2026-64648), GHSA-4c39-4ccg-62r3 (CVE-2026-64646), GHSA-p293-qw3h-jr36 (CVE-2026-75604), GHSA-2xp9-vwfh-vxw4 (AVIF/sharp), GHSA-mcj8-r9mp-w47p (CVE-2026-94484), GHSA-4jqv-mc3x-m676 (CVE-2026-94543), GHSA-39w2-rjm5-chcv (CVE-2026-94486), GHSA-cjq9-62q9-8jv4 (CVE-2026-94483), GHSA-f87g-xv8r-7p7x (CVE-2026-94485), GHSA-vcvr-r3jv-pc5j (CVE-2026-94545), GHSA-h694-7cp9-m8p3 (CVE-2026-103004), GHSA-3w37-wq28-93x7 (CVE-2026-94544)
16. 14.2.35 時点のヘッダ名比較: https://raw.githubusercontent.com/vercel/next.js/v14.2.35/packages/next/src/client/components/app-router-headers.ts — `ACTION = 'Next-Action'` (大文字)

※ 対象コードの列挙は出典明記の短い抜粋 (識別子名・数行) に限定し、ファイル全体の複製は行っていない。

## 確信度 (high/medium/low) と未検証事項

**high**
- LICENSE が MIT であること (`license.md` 実物)
- モノレポ構成、各モジュールのファイルパス、マニフェスト生成箇所、standalone 書出処理の構造
- Server Action の `next-action` ヘッダ名と FormData 事前検証ロジック、Router Cache キー規則
- CVE 一覧と各脆弱バージョン範囲 (GitHub Security Advisory API 原文)

**medium**
- 14.2.35 が CVE-2026-64645 / 64649 / 64648 / 64646 / CVE-2026-75604 / GHSA-2xp9-vwfh-vxw4 の影響範囲内であること — advisory の range は ">= 13.4 < 15.5.24" 等の包含表記で、14.2.x が明示的に個別テストされたかは不明。ただし範囲内であることは読み取れる。
- "Vercel 上では middleware bypass 系は無影響" 等の advisory 本文 (Vercel 側の問題管理方法は未確認)

**low**
- standalone 出力に `@next/swc-linux-arm64-gnu` 等の ARM ネイティブバイナリが含まれるか (未確認。LunaLabs の RPi 配布方式に直結)
- LunaLabs が具体的に `rewrites()`/`redirects()`/Server Actions/`images.remotePatterns` を使っているか (コード未閲覧)

**未検証事項**
1. Flight の行フォーマット詳細 (token/参照形式) — 同梱 `react-server-dom-webpack/flightServer` 実装を未精読
2. 各マニフェスト (app-build-manifest 等) の JSON スキーマ全文
3. standalone 出力の ARM64 ネイティブモジュール含有有無
4. Turbopack 既定化の 16.x における Pages Router 挙動差分
5. LunaLabs の `next.config.js` / `middleware.ts` / Server Actions 使用実態
6. 15.5.21/15.5.24 の修正コミット内容 (リリース PR 単位では未確認)
7. `alias` 解決 (`server/lib/router-server.ts` の middleware invoke 条件) の全条件

## 次アクション

1. (即時・ユーザー判断) LunaLabs の WebUI バージョンを **15.5.24 以上 (15.5.x LTS) または 16.3.3 以上**へ更新するかを決める。14.2.35 はメンテナンス終了かつ 6 件の published advisory の影響範囲内。→ 更新するなら 15.5.x が最短 (`releases/lts/*` ref 運用)。
2. `projects/software/oss4/reports/` の他レポートと突き合わせ、CometOS の WebUI 方針 (Next.js 継続 vs Vite SPA vs 自作) を Supervisor [kagerou] が一本化する。
3. 運用中の `next.config.js` / `middleware.ts` 実態を確認し、CVE-2026-64645 (rewrites)・64649 (Host)・64648 (fetch body) の該当有無を確定させる。standalone 運用でも `__NEXT_PRIVATE_ORIGIN` 設定を推奨。
4. Windows 開発機上で Next.js サーバを起動する構成があれば CVE-2026-75604 の対象。開発は WSL/Linux 側へ寄せる。
5. クリーンルーム第 1 候補 (`extract-etag.ts` + `get-max-age.ts`) を別エージェントへ起票。仕様メモ化 → Rust/Go 再実装 → テストベクタ照合。
6. 未検証事項 1・2・3 を埋める follow-up (同梱 React の Flight 実装精読、マニフェスト JSON 実物生成、RPi 上の standalone の `node_modules` 精査)。
