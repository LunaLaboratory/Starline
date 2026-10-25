# 15-frontend-build-compare

- カテゴリ: C
- 対象: vite (v8.3.4) / next.js standalone (運用 14.2.35・stable 16.4.0) / astro (v7.3.8)
- 実施日: 2026/10/11 (収集 2026/10/11 JST)
- 実行者: subagent-C-buildcompare-01 (Supervisor [kagerou] 配下)

---

## 要約 (3行以内)

1. Astro 7.3.8 (2026-10-09 main HEAD・MIT・Node >=22.12.0) は既定が静的プリレンダリング (SSG) で、**ビルド基盤自体が Vite 8.3.4 + rolldown** (`packages/astro/package.json` で `vite ^8.3.3`・`rolldown ^1.2.11`・7.3.8 で esbuild 依存を排除) — つまり Vite と Astro は競合ではなく包含関係にある (事実)。
2. LunaLabs webui の /management (認証 sign・ダーク/サイドバー) は内部少数ユーザー前提で SSR 不要なため、**本番配信は「Vite SPA 静的出力 (Node プロセス不要)」が RPi 4 (4GB) で最も軽い**。Next.js standalone は standalone 出力 (nft トレース) で Raspberry Pi 配布が成立するが、14.2.35 はメンテナンス終了かつ published advisory 6 件の影響範囲内 (05-nextjs-analysis より) で「継続」は非推奨。
3. 3 系統共通の落とし所は **dev server / preview server を外部公開しないこと** (Vite は dev server 露出系 GHSA 6件・Astro preview は公式に本番非推奨) で、本番は Next.js standalone の `node server.js` か Astro standalone の `node ./dist/server/entry.mjs`、または Vite SPA の静的ファイルを nginx/Caddy で配るかの三択。

## 詳細 (比較表)

### 1. 基本情報・ライセンス・保守状況 (事実)

| 項目 | Vite | Next.js | Astro |
|---|---|---|---|
| バージョン (解析時点) | 8.3.4 | stable 16.4.0 / 運用 14.2.35 | 7.3.8 |
| main HEAD | `3b72997d...` 2026-10-09 | canary `bdcfe429d...` 2026-10 上旬 | `9050e381...` 2026-10-09 |
| LICENSE | MIT (`Copyright (c) 2019-present, VoidZero Inc. and Vite contributors`) | MIT (`Copyright (c) 2025 Vercel, Inc.`) | MIT (`Copyright (c) 2021 Fred K. Schott`、sveltejs/kit・vite 由来部分の注記あり) |
| Node 要件 | `^20.19.0 \|\| >=22.12.0` | 公式推奨は LTS (Node 24 は 05 レポート記載の環境で可) | `>=22.12.0` |
| バンドラ基盤 | rolldown (Rust)・esbuild は peer 任意 | webpack or Turbopack (16 で Turbopack 既定) + SWC | **Vite + rolldown (内部利用)** |
| 商用主体 | VoidZero Inc. | Vercel, Inc. | withastro (Cloudflare 社員のコアメンテナ中心・open collective) |
| stars | 約 6.9 万 (03 レポート) | 約 13 万超 | 63,149 (2026-10-10 時点 API) |
| 更新頻度 | 週次〜月数回 | canary 毎日・stable 月数回 | パッチ高頻度 (7.3.7→7.3.8 が 1日) |

(出典: 03-vite-analysis・05-nextjs-analysis・GitHub API・`packages/astro/package.json`・LICENSE 実物)

### 2. 出力物と Raspberry Pi 4 (aarch64・Node 24) 動作妥当性 (事実 + 推測の明示)

| 観点 | Vite | Next.js standalone | Astro |
|---|---|---|---|
| 既定の出力 | SPA/MPA 静的バンドル (`vite build` → `dist/`) | `.next/standalone/` (最小 node_modules + `server.js`) | 既定 **静的サイト全体をプリレンダリング** (`astro build` → `dist/`) |
| SSR/オンデマンド | SSR は Vite 単体では可能だが Node サーバ実装は利用者側 (middlewareMode) | App Router (RSC/Flight)・Pages Router を Node サーバが実行 | `output: 'server'` + アダプタ (`@astrojs/node`) で SSR。既定 static なので**「SSR が必要なページだけ」を選べる** |
| standalone node server | 該当なし (ビルドツールのみ) | ◯ `node server.js` (PORT/HOSTNAME 環境変数) | ◯ `@astrojs/node` の `mode: 'standalone'` → `node ./dist/server/entry.mjs` (HOST/PORT 環境変数) |
| 静的ファイル配信 | 外部サーバ (nginx/Caddy) 必須 | standalone の `server.js` は `public`/`.next/static` を**既定では含めない** (手動 cp か CDN 前提) | standalone は `dist/client/` を内蔵配信 (アダプタが担当)。静的サイトなら Web サーバのみで可 |
| RPi 4 での Node プロセス | 不要 (静的なら) 〜 必要 (SSR 自作なら) | **必要** (Node 24 で動作想定・実運用中) | 静的なら不要・SSR なら必要 |
| RPi 4 ネイティブ依存 | rolldown (Rust・npm プリビルト)・sharp 等は optional | `@next/swc-linux-arm64-gnu` が必要 (**05 で未検証**) | rolldown + sharp (optional)。ARM プリビルト有無は**未検証** |
| 4GB メモリ制約 | ビルドは dev 機推奨 (本番は静的配信) | standalone のサーバ常駐は軽量フレームワークとしては中程度 | 静的配信なら最小・SSR なら Next と同等〜軽め (Islands) |

**推測 (明示)**: ビュー共通の前提として、**ビルドは開発機 (Windows/WSL または CI)、成果物だけ RPi に配布**すれば ARM 上でのバンドラ実行 (メモリ逼迫) を回避できる。Next.js standalone はこの「トレースして持ち出す」方式の公式サポートがあり、Vite/Astro 静的出力も同方式 (rsync/scp) で配布できる。

### 3. ビルド (所要時間・バンドラ・メモリ) (事実: 構成 / 未検証: 数値)

| 観点 | Vite | Next.js | Astro |
|---|---|---|---|
| バンドラ | rolldown (build.ts が rolldown InputOptions を構築) | webpack (既定) または Turbopack (Rust、16 で既定) | Vite のビルド (内部的に rolldown を使用・**esbuild 非依存化済み**) |
| esbuild 依存 | peer (任意)・dev 変換は oxc | SWC (Rust) | **7.3.8 で削除** (`transformWithOxc` + Rolldown へ移行) |
| ビルド時間の目安 | 中規模 SPA で数秒〜数十秒 (ドキュメント上の数値なし) | 中〜大規模で数十秒〜分 (公式ベンチ非公開) | コンテンツサイトで数十秒 (数値の一次資料なし) |
| メモリ使用 | Rust 製 rolldown で JS 側は軽量 | webpack は重め / Turbopack で改善 | Vite 系のため中程度 |
| キャッシュ | `node_modules/.vite` dep プリバンドル | `.next/cache` | `.astro` (content layer キャッシュ) |

**未検証 (明記)**: いずれも「○○秒」「○○MB」という一次資料の実測値は公開資料から取得できなかった。**数値は不明**。LunaLabs の実サイズ (pages/components 数) での比較は実測が必要。

### 4. 運用 (起動・再起動・ログ・静的配信・systemd 親和性) (事実 + 推測)

| 観点 | Vite | Next.js standalone | Astro standalone |
|---|---|---|---|
| 起動コマンド | 該当なし (本番は静的配信)。`vite preview` は**本番非推奨** (公式注記) | `node .next/standalone/server.js` | `node ./dist/server/entry.mjs` (`@astrojs/node` standalone) |
| host/port 指定 | `preview.host`/`preview.port` (既定 4173)・`--host` は非推奨 | `HOSTNAME`/`PORT` 環境変数 | `HOST`/`PORT` 環境変数 |
| HTTPS | `preview.https` (TLS+HTTP/2) | 逆プロキシ前提が基本 | `SERVER_KEY_PATH`/`SERVER_CERT_PATH` 環境変数 (or 逆プロキシ) |
| ログ | 標準出力 (Node の logger) | 標準出力 (journald に流せる) | 標準出力。**7.0.0+ は projects/software/preview に `--json` JSON ログ・`logs` サブコマンド** (運用サーバではなく dev 向け) |
| 再起動 | 該当なし (静的) | systemd `Restart=always` で通常運用可 | 同上 (PID 1 相当の node プロセス) |
| 静的ファイル配信 | nginx/Caddy など外部 | standalone 単体でも可 (ただし既定で `public`/`.next/static` 未コピー) | standalone 単体で可 (`dist/client/_astro/*` に `Cache-Control: public, max-age=31536000, immutable` を付与) |
| systemd 親和性 | 静的なら unit 不要 | ◎ (`ExecStart=node server.js`) | ◎ (`ExecStart=node entry.mjs`) |
| 環境変数/secret 管理 | `VITE_*` は**ビルド時にバンドル** (03 で確認)。機密は向かない | `.env` を standalone にコピー (書き出し対象) | `astro:env` / `process.env`。**アダプタは一切読み込まない** (公式明記・利用者が dotenvx 等で注入) |

**推測 (明示)**: Next.js standalone と Astro standalone はいずれも単一 node プロセス + systemd の素直な構成で、`journald` ログ・`Restart`・`WatchdogSec` がそのまま使える。Vite SPA は**本番に Node を置かない**選択肢であり、RPi 4 4GB では最も省リソース。

### 5. セキュリティ (dev 露出・既定ヘッダ・SSR の供給網) (事実 + 推測)

| 観点 | Vite | Next.js | Astro |
|---|---|---|---|
| dev server 露出リスク | **高い**: `--host` で晒すと `server.fs` 検査・Host 検証・WS トークンが攻撃面に。published GHSA 6件すべてがこの前提 (03 より) | `next dev` は開発用。16 系に MCP エンドポイントの脆弱性あり (05: GHSA-39w2・ただし 14.2 は範囲外) | **dev も Vite ベースなので Vite の脅威モデルを継承**。公式が `--host` を「projects/software/preview を本番に晒すな」と明示的に警告 |
| 既定ヘッダ | projects/software/preview の既定 (CORS は既定 true 等)・`preview.headers` で設定可 | security headers は利用者設定 (middleware) の文化 | `security.csp` 設定 + `@astrojs/node` の `staticHeaders: true` で CSP を `Response` ヘッダ化。`security.checkOrigin` (v7.3.7 で content-type 判定を修正) |
| SSR 供給網 | SSR は外部 Node サーバの責務 | standalone の `node_modules` は nft トレース済み最小構成 (Vercel のツール依存) | standalone は `dist/` + **フルの node_modules を別途インストール**する構造 (ミドルウェアモードなら Express/Fastify に組み込める) |
| 主要 dependency の CVE クラス | rolldown・oxc 等の Rust 製 (03 で 6 CVE は全て dev server 系) | 06 レポートの 6 件が 14.2.35 に対象 (未修正) | published は **1件のみ**: AVIF 画像最適化 RCE (libheif/sharp) `< 7.2.8` で修正済み、現行 7.3.8 は対象外 |
| サプライチェーン | パッケージ数少なめ・rolldown 集約 | 多数の vendored `compiled/` 同梱 | `sharp` は optionalDependencies (入れなければ画像最適化なし) |

**推測 (明示)**: LunaLabs のような「認証背後・内部利用」の管理画面では、**Node 上で動く SSR プロセスを持たないほど攻撃面が小さい**。したがって Vite SPA (静的) > Astro static > Next.js standalone の順で供給網リスクが小さい。ただし Next.js standalone は「既に実運用中」という現実要件があり、選択はトレードオフ。

### 6. 既知の脆弱性 (一次資料で確認できた範囲の要約。詳細は 03/05 を参照)

| プロダクト | published advisory 件数 | 14.2.35 相当の運用版が対象か |
|---|---|---|
| Vite | 6件 (すべて「dev server をネットワークに晒す」前提) | dev server を晒さなければ影響なし (03 より) |
| Next.js | 表 16件のうち 14.2.35 が対象なのは **6件** (CVE-2026-64645/64649/64648/64646・CVE-2026-75604・GHSA-2xp9) | **該当あり (未修正・14.2 系は既にメンテナンス終了)** |
| Astro | 1件 (GHSA-26w7-cxv4-gfx2: AVIF RCE・critical 9.8・`< 7.2.8` で修正) | 現行 7.3.8 は対象外 |

(注: Astro の AVIF 問題は Next.js の GHSA-2xp9 と同根 (libheif/sharp)。「画像を内蔵しない/最適化を切る」は両方に効く緩和策。)

### 7. Astro 追加所見 (既存 03/05 と重複しない観点)

- (事実) Astro は **03 レポートの Vite と 05 レポートの Next.js の「中間」ではなく、Vite を土台にした静的優先フレームワーク**である。管理 UI のような「動的フォームが多い画面」に向く設計ではない (islands は主にコンテンツサイト向け)。05 レポートが「部分的に有効」と評した理由がここにある。
- (事実) `@astrojs/node` の `mode: 'middleware'` を使えば **既存の Express/Fastify サーバに SSR ハンドラだけを組み込める** (公式サンプルあり)。LunaLabs が将来 Node 製 API を持てば、Next.js standalone を丸ごと置くより「既存サーバへの handler 埋め込み」の方が変更は局所的。
- (事実) Astro の Actions API (7 系) は Server Actions 相当のフォーム用 RPC を提供。ただしこれは **SSR プロセスが必須**で、LunaLabs の規模では Vite SPA + 既存 API で足りる。
- (推測) Astro の最大の価値は LunaLabs 用途ではなく、**ドキュメント/ヘルプ/ステータスページ**の SSG (Markdown・Content Collections・routing が標準) にある。「管理画面の一部」として採用する理由は弱い。

### 8. LunaLabs webui への推奨 (提案・明示) と理由

**推奨: 新規・改修の管理画面は「Vite SPA」を第一候補とし、Next.js 14.2.35 standalone は段階的に縮小または更新へ。**

| 選択肢 | 評価 | 理由 (事実/推測の区別) |
|---|---|---|
| A. 現行 Next.js 14.2.35 をそのまま継続 | **非推奨** | 14.2.x はメンテナンス終了・published advisory 6件が影響範囲内で未修正 (05 より・事実)。RPi 実運用中でも「直ちに停止」ではなく**計画的移行**が必要 |
| B. Next.js を 15.5.24+ / 16.3.3+ へ更新して継続 | 条件付きで可 | 15.5.x LTS へは major 間の差分 (middleware→proxy・`next/legacy/image` 廃止など) があり工数 1〜2 週間 (05 より・推測)。RSC/Flight/Turbopack の保守負担は残る |
| C. 管理画面を Vite SPA (静的) として独立パッケージ化 | **推奨** | RPi 上は Node プロセス不要・露出面は Web サーバのみ・Vite/Astro 系の dev CVE は dev 限定で本番無関係 (03 より・事実)。03 レポートの推奨 (「同一 repo に 2 つのビルドシステム」回避のため**別パッケージ化**) と整合 |
| D. Astro を管理画面に採用 | 非推奨 (用途外) | islands はコンテンツ系向け・管理 UI の動的フォームに向かない (05 より)。**ヘルプ/ドキュメント系**を別途 Astro SSG にするのは有効 |
| E. Vite SPA (雛形・管理画面) + Next.js standalone (既存 API 系) の併用 | 移行期の現実解 | 逆プロキシ配下で共存 (base path 設計)。dev server を外部公開しない運用が前提 (03 より) |

理由の要約 (提案):
1. LunaLabs の /management は**認証済みの内部利用**が前提と推測され、SSR/RSC の利点 (初期表示速度・SEO) が効きにくい。逆に Node SSR プロセスの運用コスト (再起動・メモリ・CVE 追従) だけが残る。
2. Vite SPA なら**ビルド物は純静的**で RPi 4 (4GB) では最も軽く、nginx/Caddy から `/management` base path で配信できる (base path 設定は 03 で確認済み)。
3. Next.js 14.2.35 を使い続けるなら、**まず 15.5.24+ / 16.3.3+ 更新を決断**するか、`rewrites()`/Server Actions/`images.remotePatterns` の使用実態を確認して被害想定を詰める (05 の次アクションと同一)。

#### 非破壊的な移行要件 (提案・明示)

Vite SPA (C 案) へ移る場合の「戻せる・壊さない」条件:

1. **URL 互換**: `/management/*` のパス構造は維持。深いリンク対策は SPA の fallback (`try_files` / history fallback) で担保。
2. **認証連携**: 現行 `sign` 認証のセッション Cookie の Domain/Path/SameSite/Secure を変えない。SPA からの API 呼び出しは同一オリジン配下 (逆プロキシ) に限定し、CORS 前提にしない。
3. **段階的切替**: ルート単位 (例: `/management/settings` から) で Next.js → SPA を移行。逆プロキシの location 単位で切替えられるため、切り戻しは設定変更のみ。
4. **スタイル流用**: ダーク/サイドバー構成はトークン化された CSS 変数として新 SPA に移植 (03 で触れた Vite の責務分離方針と整合)。
5. **ビルド系統の分離**: LunaLabs の Next.js webui と**別パッケージ** (monorepo package または独立 repo) とし、`node_modules`・型生成・CI を混在させない (03 レポート推奨と同じ理由)。
6. **Next.js 側の縮小**: 全面移行まで Next.js standalone は並行稼働させ、「読取のみのレガシー画面」として残す選択肢を確保 (完全削除は最後)。

### 9. 事実 / 推測 / 提案 の区分 (本レポートの読み方指針)

| 種別 | 該当箇所 |
|---|---|
| **事実** (一次資料で確認): Astro 7.3.8・MIT・`engines.node >=22.12.0`・`vite ^8.3.3`/`rolldown ^1.2.11` 依存・7.3.8 の esbuild 非依存化・既定 static 出力・`@astrojs/node` v11.1.7 の standalone/middleware・`HOST/PORT`・`dist/client/_astro` の immutable Cache-Control・`bodySizeLimit` 既定 1GB・GHSA-26w7 (`< 7.2.8` 修正済み)・Next.js standalone の `PORT/HOSTNAME`・`public`/`.next/static` 既定未コピー・Vite の `preview` 既定 4173 と build→静的配信・Astro CLI の `--host` 「本番に晒すな」警告・Vite の GHSA 6件 (03)・Next.js 14.2.35 該当 6件 (05) | 本文「(事実)」表記および 03/05 引用部 |
| **推測** (根拠はあるが未実測): RPi 4 4GB でのビルド/実行の実効性・ビルド時間・メモリ・standalone の ARM ネイティブ同梱有無・「管理 UI は SSR 不要」という LunaLabs 前提 | 本文「(推測)」表記 |
| **提案** (設計判断・本レポートの意見): Vite SPA 第一候補・Astro は docs 系・Next.js は更新 or 縮小・非破壊移行の 6 要件 | 本文「(提案)」表記・§8 |

---

## 出典 (URL)

※本サブエージェントは「clone 禁止・一次資料のみ参照」のため、raw/official docs/API のみを参照。Git コマンドは一切実行していない。

Astro (一次資料):
1. https://api.github.com/repos/withastro/astro — repo 情報 (stars 63,149・default branch main・pushed_at 2026-10-10・GitHub の license 判定は NOASSERTION)
2. https://api.github.com/repos/withastro/astro/commits?per_page=3 — main HEAD `9050e3819c51b0383cced278c278bc6f45c63468` (2026-10-09T17:50:22Z)
3. https://api.github.com/repos/withastro/astro/security-advisories — published 1件 (GHSA-26w7-cxv4-gfx2)
4. https://github.com/withastro/astro/security/advisories/GHSA-26w7-cxv4-gfx2 — AVIF RCE・affected `< 7.2.8`・patched 7.2.8・CVSS 9.8 critical・CWE-125/787・CVE なし
5. https://api.github.com/repos/withastro/astro/releases?per_page=8 — `astro@7.3.8` (2026-10-08)・#18263 で esbuild → Vite Oxc/Rolldown 移行
6. https://raw.githubusercontent.com/withastro/astro/main/packages/astro/package.json — version 7.3.8・`license: MIT`・`engines.node >=22.12.0`・`vite ^8.3.3`・`rolldown ^1.2.11`・optional `sharp ^0.35.4`
7. https://raw.githubusercontent.com/withastro/astro/main/LICENSE — MIT・`Copyright (c) 2021 Fred K. Schott` (+ sveltejs/kit・vite 由来注記)
8. https://docs.astro.build/en/guides/on-demand-rendering/ — 既定は全ページプリレンダリング・adapter 前提の SSR・`output: 'server'`
9. https://docs.astro.build/en/guides/integrations-guide/node/ — `@astrojs/node` v11.1.7・`mode: 'standalone'|'middleware'`・`./dist/server/entry.mjs`・`HOST/PORT`・`SERVER_CERT_PATH/SERVER_KEY_PATH`・`staticHeaders`・`bodySizeLimit` 既定 1GB・middleware mode は Express/Fastify サンプル・`_astro` に immutable Cache-Control
10. https://docs.astro.build/en/reference/cli-reference/ — `astro projects/software/build/preview` フラグ・**「Do not use the `--host` flag to expose the dev server and preview server in a production environment」**・`preview` は本番非推奨・`--allowed-hosts` (Vite の allowedHosts 参照)・`--json` JSON ログ・`--background`・`logs` サブコマンド
11. https://docs.astro.build/en/guides/middleware/ — middleware の責務 (onRequest・locals・sequence・rewrite・error pages)

Next.js (一次資料):
12. https://nextjs.org/docs/app/api-reference/config/next-config-js/output (v16.4.0 時点の公式) — `output: 'standalone'` の構造・`@vercel/nft` トレース・`server.js`・`PORT`/`HOSTNAME`・`public`/`.next/static` は既定未コピー (手動 cp)・monorepo `outputFileTracingRoot`・`outputFileTracingIncludes/Excludes`

Vite (一次資料):
13. https://vitejs.projects/software/guide/build.html — `vite build` の出力は「静的ホスティング向けバンドル」・`build.rolldownOptions`・`build.lib`・ブラウザ要件
14. https://vitejs.projects/software/config/preview-options — `preview.port` 既定 4173・`preview.host`・`preview.headers`・`preview.https`

参照した内部資料 (Supervisor 側で提供・本 repo 内):
15. `projects/software/oss4/reports/03-vite-analysis.md` — Vite 8.3.4・rolldown 移行・GHSA 6件 (dev server 露出系)・環境変数露出ルール
16. `projects/software/oss4/reports/05-nextjs-analysis.md` — Next.js standalone 出力構造 (`writeStandaloneDirectory`)・14.2.35 該当 GHSA 6件・RPi 運用状況・統合工数見積り

---

## 確信度 (high/medium/low) と未検証事項

### high (一次資料で直接確認)
- Astro 7.3.8 (packages/astro/package.json)・MIT (`LICENSE` 実物)・`engines.node >=22.12.0`
- Astro のビルド基盤が Vite 8.3.4 + rolldown であること (dependencies)・7.3.8 で esbuild を排除したこと (リリースノート #18263)
- Astro 既定は静的プリレンダリング (docs)
- `@astrojs/node` v11.1.7 の standalone/middleware モード・`entry.mjs`・`HOST/PORT`・HTTPS 環境変数・`bodySizeLimit` 既定 1GB・`_astro` の immutable Cache-Control
- Astro CLI の「`--host` は本番公開に使うな」警告・preview は本番非推奨・`--allowed-hosts` が Vite の allowedHosts を参照
- Astro published advisory は 1件のみで `< 7.2.8` が影響範囲 (現行 7.3.8 は対象外)
- Next.js `output: 'standalone'` の構造 (公式 doc・05 のコード)・`PORT`/`HOSTNAME`・`public`/`.next/static` の既定未コピー
- Vite `vite build` は静的ホスティング向け出力・`preview.port` 既定 4173

### medium (資料は一次だが解釈を含む)
- 「GitHub の license 判定が NOASSERTION」= LICENSE 実物では MIT なので検出上の不一致 (Vite/vite・sveltejs/kit 由来部分の重複表記が原因と推測)
- Astro の dev server 脅威モデルは Vite と同一 (Vite ベースのため。Vite の 6 CVE がそのまま Astro の dev に波及するかは**依存構造からの推測**)
- Next.js standalone の「RPi 運用が軽い」という評価 (実測値なし・規模依存)

### low / 未検証事項 (明記)
1. **Astro Vite RPi 4 (aarch64・Ubuntu 24.04) での実動作** — 未実施。rolldown/sharp の ARM プリビルト有無は未確認
2. **Next.js standalone 出力に `@next/swc-linux-arm64-gnu` 等が含まれるか** — 05 でも未検証のまま
3. **ビルド所要時間・メモリ使用の実測値** — 3 系統とも一次資料に数値なし (ベンチは公式非公開)。LunaLabs 実コードでの計測が必要
4. **Next.js 14.2.35 時点の standalone 公式 doc** — versioned URL (`/v14.2.35/...` の raw) が 404 で取得不可。16.4.0 の doc + 14.2.35 のコード解析 (05) で代替した
5. **Astro `security.checkOrigin` の既定値** — 7.3.7 リリースノートで挙動は言及されたが、**既定 on/off の確認は未達**
6. **LunaLabs webui の実装詳細** (rewrites/Server Actions/画像最適化の使用有無・ページ数・コンポーネント規模) — 未閲覧。移行工数の確定には要精査
7. Vite の 6 CVE・Next.js の 6 CVE の内容詳細は 03/05 に委ねる (本レポートは比較観点に集約)

## 次アクション

1. **(即時・ユーザー判断)** LunaLabs 管理画面の方針を一本化: A) Next.js 14.2.35 継続 (非推奨) / B) 15.5.24+ へ更新 / C) Vite SPA 新規パッケージ化 (本レポート推奨)。C を採る場合、§8 の非破壊移行 6 要件で設計する。
2. **RPi 実機検証 (破壊的操作なし)**: (a) rolldown の npm プリビルト aarch64 有無、(b) sharp の `@img/sharp-linux-arm64` の解決、(c) Next.js standalone の `node_modules` に ARM 版 SWC が含まれるか。**実機接続はユーザー承認を得てから**。
3. **計測**: LunaLabs 実コード相当のサンプルで `vite build` / `next build` / `astro build` の所要時間と RSS/メモリを測定し、本レポートの「数値は不明」を埋める (RPi 上ではなく Windows/WSL での比較で可)。
4. **Next.js を使い続けるなら**: 05 の次アクション (rewrites/Server Actions/remotePatterns 使用実態の確認・`__NEXT_PRIVATE_ORIGIN` 設定) を実施し、14.2.35 のリスク受容可否を判断する。
5. **Astro の活用余地**: 管理画面ではなく docs/status ページの SSG 候補として Supervisor [kagerou] の別カテゴリで評価予定があれば本レポート §7 を引き継ぐ。
6. **dev 運用の統一**: Vite/Astro の dev server は `--host` 禁止・`allowedHosts` は Allowlist 化を AGENTS/運用規約に追記 (本レポートの「共通の落とし所」を運用ルール化)。
7. **本レポートの commit** は Supervisor [kagerou] 側で実施 (本サブエージェントは `projects/software/oss4/reports/15-frontend-build-compare.md` のみを書出した)。





