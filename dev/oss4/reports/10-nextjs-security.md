# 10-nextjs-security

- カテゴリ: Sec
- 対象: next.js 14.2.35 (LunaLabs webui 運用中) / v16.4.0 (最新 stable, 2026-10-07 公開) / https://github.com/vercel/next.js
- 実施日: 2026/10/11
- 実行者: sub-sec-10 (Supervisor [kagerou] 配下サブエージェント、再投入)

## 要約 (3行以内)

1. v14.2.35 と v16.4.0 のソースを tarball で取得・比較し、Server Actions CSRF・Flight 入力境界・image optimizer SSRF・既定ヘッダの観点で attack surface を評価。v14.2.35 にはプライベート IP 遮断がなく (v16.4.0 は `is-private-ip` で遮断)、`Origin` 欠損 POST は警告のみで通る。
2. GHSA API 精査では 14.2.35 が **24 件**の published advisory の影響範囲内 (critical 2・high 8・medium 12・low 2)。修正は 15.5.16/15.5.21/15.5.24 または 16.2.5/16.2.11/16.3.3/16.3.6 で提供され、14.2 系には提供されていない。
3. Node 24 で v14.2.35 の `csrf-protection.ts` を直接実行し `allowedOrigins` マッチャの網羅性を実測 (`**`/`*` は不正パターンで全 deny、`**.example.com` はサフィックス一致)。即効緩和 (AVIF 無効化・`__NEXT_PRIVATE_ORIGIN` 設定・X-Forwarded-Host 固定) とアップグレード判断を提示。

## 詳細

### 1. 評価対象と手法

- 取得: codeload tarball (git コマンド不使用) を `C:\Users\neko-\AppData\Local\Temp\opencode\nextjs-sec\v14` と `\v16` に展開 (16454 / 33996 files)。`packages/next/package.json` の version はそれぞれ `14.2.35` / `16.4.0`。
- 比較: 同一パスの v14.2.35 と v16.4.0 を読み比べ、セキュリティ制御の差分を抽出。
- 静的検査: `packages/next/src` 配下 (compiled/vendored を除外) を child_process/eval/require/JSON.parse 他で grep。
- 動的検査: Node 24.19.0 (`--experimental-strip-types`) で v14.2.35 の `csrf-protection.ts` を直接 import し網羅性テスト (ローカルのみ、ネットワーク送信なし)。
- 前提: `projects/software/oss4/reports/05-nextjs-analysis.md` (カテゴリ A) の解析結果は読み参照済み。本レポートは security 評価の観点 (attack surface・コード検査・テスト計画・推奨対策) を追加して深化させる。

### 2. アタックサーフェス評価

#### 2.1 Server Actions の POST プロトコル (id 推測・Origin チェック)

実体は `packages/next/src/server/app-render/action-handler.ts`。v14.2.35 の検証フロー (L449-490):

- `originDomain` は `req.headers['origin']` が文字列なら `new URL(...).host`、**欠損時は undefined**。
- `host` は `x-forwarded-host` があればそれを優先 (HostType.XForwardedHost)、なければ `host` ヘッダ。
- `originDomain` が無い場合は **警告をセットするのみで通過** (`'Missing \`origin\` header...'` 相当の warning をセット後も継続)。Origin を送らない非ブラウザクライアントは通過する。
- 不一致なら `isCsrfOriginAllowed(originDomain, serverActions?.allowedOrigins)` を適用し、それも false なら CSRF として拒否。
- Action ID の事前検証 (FormData MPA フォールバックの `areAllActionIdsValid`、`$ACTION_ID_` prefix、`mightBeServerReferenceId`) は serverModuleMap 引き前に弾く二重化。未知 ID は 404/エラー。

評価:
- Origin 照合そのものは存在するが、**`x-forwarded-host` 優先**のため、前方プロキシがクライアントの `X-Forwarded-Host` を通過させる設定 (nginx の `$http_x_forwarded_host` 等) だと `Origin: https://evil` + `X-Forwarded-Host: evil` で両値一致 → CSRF チェック無力化。これは CVE-2026-64649 と同じ攻撃前提 (advisory 本文: standalone は Host を固定するが、プロキシが上書きしない前提)。
- `Origin: null` (sandboxed iframe 等) は `new URL('null')` が throw → 500。v16.4.0 では `action-handler.ts` L713-716 に `'null' is a valid origin...` / `originHeader === 'null'` の分岐があり (CVE-2026-27978/27977 対応)、**v14.2.35 にはこの処理が無い** (DoS にはなるが bypass にはならない)。

#### 2.2 RSC Flight デシリアライズ / クライアント入力境界

- `packages/next/src/server/app-render/strip-flight-headers.ts` (存在確認) が `rsc`/`next-router-state-tree` 等の Flight ヘッダを除去。
- `parse-and-validate-flight-router-state.tsx` L27: `JSON.parse(decodeURIComponent(stateHeader))` — **クライアント送信ヘッダを JSON.parse する地点**。parse 後に検証する構造 (検証関数が同ファイル内)。危険シンクそのものではなく、検証のある境界として評価。
- Flight ワイヤフォーマット自体は同梱 React (`compiled/react-server-dom-webpack`) の管轄。RSC の DoS 系 (CVE-2025-55184/67779, CVE-2026-23864/23869/23870, CVE-2026-64641) はこの入力処理に係る。

#### 2.3 イメージオプティマイザ (SSRF)

v14.2.35 `packages/next/src/server/image-optimizer.ts`:
- L247-251 で `domains` (非推奨) と `images.remotePatterns` を読み、L300 `new URL(url)`、L311 `hasRemoteMatch(domains, remotePatterns, hrefParsed)` で許可判定、L641 `fetch(href)` で取得。
- **プライベート IP・ループバック・リンクローカル (127.0.0.1 / [::1] / 10.0.0.0/8 / 169.254.169.254) の遮断が存在しない** (grep で `isPrivate`/`169.254` 等はヒットせず)。= `remotePatterns` が緩い設定 (`**` 等) なら、クラウドのメタデータエンドポイントや内部サービスへの SSRF が成立し得る。

v16.4.0 差分: `image-optimizer.ts` L29 `import { isPrivateIp } from './is-private-ip'`、L815-824 で解決アドレスを `isPrivateIp` で絞り `privateIps.length > 0` なら拒否。**v14.2.35 にはこの防御が無い** (GHSA-cjq9-62q9-8jv4 / CVE-2026-94483 は 16.0.0-16.3.? 対象だが、v14 は元々ガード無しで、同修正は 14.2 系に提供されていない)。

#### 2.4 middleware matcher / 回避

- CVE-2025-29927 (x-middleware-subrequest による middleware 認証 bypass, critical) は v14.2.25 で修正。v14.2.35 のソースを grep しても `x-middleware-subrequest` 文字列は **ヒットしない** (削除済み)。v16.4.0 もヒットせず。
- ただし **CVE-2026-44573** (Pages Router + i18n の middleware bypass, high) の範囲 `>= v12.2.0 < 15.5.16` は 14.2.35 を含む。middleware 依存の認証 (管理 UI のゲート) は 14.2.35 では別系統のバイパスリスクを抱える。
- `packages/next/src/server/lib/router-utils/block-cross-site.ts`: `/_next/*` への cross-origin リクエストを `allowedDevOrigins` で warn/block (L56-66、既定は warn)。

#### 2.5 redirect / open redirect

- rewrites/redirects の destination hostname を動的セグメントから構築すると SSRF/Open Redirect: **CVE-2026-64645** (high, `>= 12.0.0 < 15.5.21`) が 14.2.35 を包含。回避: hostname 部分を `(?<region>[a-z0-9-]+)` 等に制限。
- middleware redirect のキャッシュ汚染 **CVE-2026-44572** (low) も `>= 12.2.0 < 15.5.16` で包含。
- action-handler.ts L258-268: redirect URL が `/` 始まりまたは同一ホストのみ許可 (`originalHost.value === parsedRedirectUrl.host` チェック) — Server Action の redirect には同一オリジン制約あり。

#### 2.6 環境変数露出 (NEXT_PUBLIC_)

- `packages/next/src/build/webpack/plugins/define-env-plugin.ts` L58-63: `NEXT_PUBLIC_` prefix の環境変数をビルド時にクライアントバンドルへインライン展开。**secret を `NEXT_PUBLIC_` prefix で命名すると全クライアントに露出** (仕様)。
- 05 報告のとおり standalone 出力には `.env`/`.env.production` がコピーされる (`build/index.ts` `writeStandaloneDirectory`)。= standalone ディレクトリが読めると secret が読める。RPi 上のファイルパーミッション管理が前提。

#### 2.7 standalone の既定ヘッダ欠如

- `packages/next/src/server/web-server.ts` L271 と `send-payload.ts` L59: `X-Powered-By: Next.js` を既定送出 (`poweredByHeader: false` で無効化可、config-shared.ts L619 に doc コメント)。
- 既定で CSP/HSTS/X-Content-Type-Options/Referrer-Policy は**付与しない** (`content-security-policy` への言及は app-render.tsx L898 の nonce 伝搬のみ。画像最適化の CSP は image-optimizer.ts L866 で imagesConfig 由来)。= standalone 単体ではセキュリティヘッダは自分で敷く必要がある。

### 3. コード検査 (grep 結果)

| パターン | v14.2.35 | v16.4.0 | 評価 |
|---|---|---|---|
| `child_process` / spawn / exec | `cli/next-dev.ts` L28-29 (fork)、`cli/next-info.ts` L4, L212 (`spawn(tool.bin, ...)`) | `cli/next-dev.ts` L31-32、`cli/next-info.ts`、`cli/next-build.ts` L31 (fork) | CLI 系のみ。サーバランタイム経路ではない |
| `eval(` / `new Function(` | `server/lib/squoosh/{avif,mozjpeg,webp}/**/*_node_{dec,enc}.js` に `new Function(` 計10件 (emscripten glue) | **ヒットなし** (squoosh 同梱なし) | v14 の画像最適化 (squoosh/wasm) に code-gen プリミティブが存在。入力は wasm ロード glue でユーザ入力直結ではないが、AVIF RCE (GHSA-2xp9) と同じ attacked 領域 |
| `x-middleware-subrequest` | ヒットなし (修正済み) | ヒットなし | CVE-2025-29927 系は解消 |
| `JSON.parse` (server/app-render) | `app-render.tsx` L1027 (`renderOpts.postponed`)、`parse-and-validate-flight-router-state.tsx` L27 (クライアントヘッダ) | 同構造 | クライアント入力の parse 地点は検証関数が後続 |
| 動的 `require(` | 主要サーバ経路に顕著な動的 require は検出されず (`serverActionsManifest` 等はビルド成果物の読み出し) | 同 | — |

注記: `errors/` や `test/` は inspect 対象外 (src のみ)。grep は tarball 全ファイルに対して実施。

### 4. CVE / GHSA 差分 (14.2.35 vs v16.4.0)

出典: GitHub Security Advisory API (published 68 件) を 2026-10-11 に取得し、range を読み 14.2.35 の該当を判定。

#### 4.1 14.2.35 が影響範囲内 (24件、修正は 14.2 系に提供なし)

| CVE/GHSA | 内容 | sev | range (npm `next`) |
|---|---|---|---|
| GHSA-2xp9-vwfh-vxw4 | AVIF 画像最適化の未認証 RCE (sharp/libheif) | critical | >=10.0.0 <15.5.24, <16.3.3 |
| CVE-2026-75604 | Windows ホスト限定の未認証 RCE | critical | >=13.4 <15.5.24, >=16.0 <16.3.3 |
| CVE-2026-64649 | Server Actions (custom server) の Host 系 SSRF | high | >=14.1.1 <15.5.21, 16.0.0-16.2.11 |
| CVE-2026-64645 | rewrites の destination hostname から SSRF/Open Redirect | high | >=12.0.0 <15.5.21 |
| CVE-2026-64641 | Server Actions による DoS | high | >=13.0.0 <15.5.21 |
| CVE-2026-44578 | WebSocket upgrade 利用時の SSRF | high | >=13.4.13 <15.5.16 |
| CVE-2026-44573 | Pages Router + i18n の middleware bypass | high | >=v12.2.0 <15.5.16 |
| CVE-2026-23870 | Server Components の DoS | high | >=13.0.0 <15.5.16 |
| CVE-2026-23869 | Server Components の DoS | high | >=13.0.0 <15.5.15 |
| CVE-2026-23864 | Server Components の DoS | high | >=13.0.0 <15.0.8 ほか |
| CVE-2025-67779 | 同上の不完全修正フォローアップ | high | >=13.3, >=14, >=15, >=16 |
| CVE-2025-55184 | Server Components の DoS | high | >=13.3, >=14, >=15, >=16 |
| CVE-2026-64648 | ボディ付きリクエストのレスポンスキャッシュ混同 | medium | >=13.0.0 <15.5.21 |
| CVE-2026-64647 | 不正 UTF-8 ボディのキャッシュ混同 | medium | >=13.0.0 <15.5.21 |
| CVE-2026-64646 | Edge runtime の無制限 Server Action payload | medium | >=13.0.0 <15.5.21 |
| CVE-2026-64643 | 内部 Server Function endpoint の未認証露出 | medium | >=13.0.0 <15.5.21 |
| CVE-2026-44581 | CSP nonce 利用時の XSS | medium | >=13.4.0 <15.5.16 |
| CVE-2026-44580 | beforeInteractive スクリプトの XSS | medium | >=13.0.0 <15.5.16 |
| CVE-2026-44577 | Image Optimization API の DoS | medium | >=10.0.0 <15.5.16 |
| CVE-2026-44576 | RSC レスポンスのキャッシュポイズニング | medium | >=14.2.0 <15.5.16 |
| CVE-2026-27980 | next/image ディスクキャッシュ無制限成長 (RPi SD カード耗尽リスク) | medium | >=10.0.0 (API 上 patched 記載なし) |
| CVE-2026-29057 | rewrites の HTTP request smuggling | medium | >=9.5.0 (API 上 patched 記載なし) |
| CVE-2026-44582 | RSC cache-busting 衝突のキャッシュポイズニング | low | >=13.4.6 <15.5.16 |
| CVE-2026-44572 | middleware redirect のキャッシュポイズニング | low | >=12.2.0 <15.5.16 |

補足:
- 修正版は各 range の上限 (15.5.16 / 15.5.21 / 15.5.24 / 16.2.5 / 16.2.11 / 16.3.3 / 16.3.6) として提供。**14.2 系には提供されていない** (advisory range から読み取れる)。
- CVE-2026-75604 は Windows ホスト限定。LunaLabs は Linux (Raspberry Pi) ホストのため**対象外**。ただし Windows 開発機上でサーバを起動する構成なら対象。
- CVE-2025-55184 / CVE-2025-67779 / CVE-2026-27980 / CVE-2026-29057 は API 上 `first_patched_version` が空で、range にも上限の記載がない。影響確定ではなく「API 記載上は 14.2.35 も範囲内、修正版記載なし」として扱う (過大評価しない)。

#### 4.2 14.2.35 は影響範囲外 (14.2.x で修正済み)

CVE-2024-34351 (<14.1.1)、CVE-2024-51479 (<=14.2.14)、CVE-2024-46982 (<14.2.10)、CVE-2024-56332 (<14.2.21)、CVE-2025-29927 (<14.2.25)、CVE-2025-30218 (<=14.2.25)、CVE-2025-48068 (<14.2.30)、CVE-2025-57752 (<14.2.31)、CVE-2025-55173 (<14.2.31)、CVE-2025-57822 (<14.2.32)、CVE-2025-32421 (<14.2.24)、CVE-2025-49826 (15.x のみ)、CVE-2025-59471/59472 (15/16 のみ)、CVE-2026-27978/27977 (>=16.0.1)、CVE-2026-27979 (>=16.1.0)、CVE-2026-44574/44575/45109 (>=15.x)、CVE-2026-44579 (>=15.0.0)、CVE-2026-64642/64644 (16 または 15.5)、CVE-2026-94483/94485/94486/94543/94544/94545 (>=15/16)、GHSA-h694-7cp9-m8p3 (16.3.0)、GHSA-3w37-wq28-93x7 (16.3.0)。

#### 4.3 v16.4.0 (最新 stable) の状況

- 上限付き range (15.5.16/15.5.21/15.5.24/16.2.5/16.2.11/16.3.3/16.3.6) はすべて 16.4.0 を除外。= published advisory のうちバージョン範囲で判定できるものはすべて解消。
- 例外: CVE-2025-55184 / CVE-2025-67779 (>=14 で上限なし) / CVE-2026-27980 (>=10.0.0) / CVE-2026-29057 (>=9.5.0) — API に patched version の記載がなく、16.4.0 の影響有無を range から確定できない。**未確認事項として扱う**。
- セキュリティ防御の差分 (コード): v16.4.0 は `is-private-ip` による画像取得先のプライベート IP 遮断と `Origin: null` の明示処理を持つ。

### 5. ローカルで実施した軽量テスト (実績)

手法: Node 24.19.0 (`--experimental-strip-types`) で v14.2.35 の `packages/next/src/server/app-render/csrf-protection.ts` をそのまま import し、`isCsrfOriginAllowed(host, [pattern])` の網羅性を測定 (ローカル実行のみ、ネットワーク送信なし)。

結果 (ALLOW=通過):

```
pattern="**"             全ホスト deny
pattern="*.*.*"          全ホスト deny
pattern="example.com"    example.com=ALLOW のみ
pattern="**.example.com" a.example.com=ALLOW
pattern="*"              全ホスト deny
isCsrfOriginAllowed("evil.com", ["evil.com"]) = true
```

解釈:
- `**` と `*` は**単体では不正パターン**として全 deny (`matchWildcardDomain` の先頭2ラベル厳格比較で `*`/`**` が早期 return false)。`serverActions.allowedOrigins` に `**` を設定しても実質何も許可しない (過度に広いワイルドカード設定の事故は防止される)。
- `**.example.com` は `a.example.com` にマッチ (サフィックス一致)。`example.com` 本体にはマッチしない (ラベル数不足)。
- 完全一致 (`evil.com`) はそのまま通る。= allowedOrigins は「正確なホスト名の列挙」か「ドメインサフィックス」を意図した設計。
- 注意: この関数は `serverActions.allowedOrigins` と画像 remotePatterns の wildcard 評価に共有 (ファイル先頭コメントより)。**image optimizer 側の hostname マッチは 14.2 では micromatch ベース**のため、本テスト結果を image 側の許可ホスト判断にそのまま適用しないこと。

### 6. セキュリティテスト計画 (LunaLabs webui = Next.js 14.2.35 standalone on Raspberry Pi 前提)

自分自身の管理下にある LunaLabs webui (または同構成のローカル再現) に対してのみ実施。実機接続・他者システムへの攻撃はしない。

| ID | 検証対象 | 手順 (ローカル/管理下のみ) | 合格基準 |
|---|---|---|---|
| T1 | Flight payload 悪意ある入力 | 同一オリジンから `RSC: 1` + `Next-Router-State-Tree` (不正 JSON・深くネストした JSON・巨大 JSON) を GET/POST | 500 やスタックトレースを返さない / 例外時は `text/x-component` または適切なエラー応答 |
| T2 | Server Actions CSRF | 管理下の App の Action に対し (a) 異なる `Origin` (b) `Origin` なし (c) `X-Forwarded-Host: evil` + `Origin: https://evil` を POST | (a)(c) は拒否。(b) は通る = **14.2.35 の既知の癖**。プロキシ設定で (c) を通さないことを別途確認 |
| T3 | middleware 回避 | middleware で認証している管理パスへ (a) `x-middleware-subrequest: middleware` ヘッダ (b) i18n locale パス (`/en/admin` 等) (c) `_next/static` 経由で試行 | (a) は無視 (v14.2.35 は当該ヘッダ削除済み)。(b) は middleware が必ず適用される |
| T4 | SSRF via image | `remotePatterns` 許可下で `/_next/image?url=http://127.0.0.1:PORT/x&w=64&q=75`、同 `169.254.169.254`、`[::1]` | 14.2.35 は**ブロックしない** (v16.4.0 の `is-private-ip` がない)。フロントプロキシまたは `unoptimized` で遮断できていることを確認 |
| T5 | Host ヘッダ固定 | standalone に対し `Host: evil.com` / `X-Forwarded-Host: evil.com` で Server Action POST | `__NEXT_PRIVATE_ORIGIN` 設定時は内部 origin を使用 (action-handler.ts L184/L281)。未設定なら Host 依存になるため設定を推奨 |
| T6 | 既定ヘッダ | 任意ページのレスポンスヘッダを確認 | `X-Powered-By` が既定で出る (→ `poweredByHeader: false` またはプロキシで除去)。CSP/HSTS/X-Content-Type-Options は自分で付与 |

実行可能性: T1-T6 はすべて管理下のローカル dev server / standalone プロセスに対する curl で完結。T4 は v14.2.35 ソース (private IP ガード不在) から予測される挙動で、実測は LunaLabs 側の `next.config.js` の images 設定を確認してから行う。

### 7. LunaLabs webui への推奨対策

優先度順 (即効 → 構造):

1. **(最優先) バージョン更新**: 14.2.35 はメンテナンス終了 + 24 件の published advisory 範囲内。**15.5.24 以上 (15.5.x LTS、`releases/lts/*` ref) か 16.3.3 以上**へ。15.5.x は major 差分が小さく最短 (05 報告と同じ結論)。
2. **AVIF 画像最適化の無効化** (更新までの即効緩和): `images.formats` から `avif` を外す。critical の未認証 RCE (GHSA-2xp9) への直接緩和。
3. **`__NEXT_PRIVATE_ORIGIN` を設定** (standalone 起動時): action-handler.ts L184/L281 と start-server.ts L244 が参照。Host ヘッダ依存の SSRF (CVE-2026-64649) を緩和。
4. **フロントプロキシで `X-Forwarded-Host` を固定** (クライアント値の通過を禁止)。T2(c) の CSRF バイパス前提を崩す。nginx では `$http_x_forwarded_host` を使わない。
5. **セキュリティヘッダをプロキシで付与**: `X-Powered-By` 除去 (`poweredByHeader: false`)、CSP (nonce 利用時は 15.5.16+ 必須: CVE-2026-44581)、HSTS、`X-Content-Type-Options: nosniff`、`Referrer-Policy`。
6. **images 設定の見直し**: `remotePatterns` の hostname ワイルドカードを避ける (`**` は CSRF matcher 上は不正でも image 側の micromatch は緩い)。可能なら `unoptimized` または `_next/image` を無効化 → T4 の SSRF 面を消せる (14.2.35 に private IP ガードなし)。
7. **rewrites/redirects の destination に動的セグメントを使わない** (CVE-2026-64645)。hostname 部分は `(?<region>[a-z0-9-]+)` 等に制限。
8. **next/image ディスクキャッシュの肥大化対策** (CVE-2026-27980、RPi SD): `minimumCacheTTL` 引き上げ・`.next/cache/images` のディスククォータ・定期清理。
9. **Server Actions を使う場合**: `serverActions.allowedOrigins` に正確なオリジンを列挙 (網羅性テスト済み: `**`/`*` は効果なし)。ボディサイズ上限をプロキシで設定 (CVE-2026-64646/64641 の DoS 緩和)。
10. **`NEXT_PUBLIC_` prefix に secret を付けない** + standalone 出力の `.env`/`.env.production` のファイルパーミッションを 600 相当に (05 報告の standalone 構成より)。
11. **開発は WSL/Linux 側で**: CVE-2026-75604 は Windows ホスト限定。Windows 上でサーバを起動する構成を避ける。
12. **判断材料**: Server Actions / rewrites / images.remotePatterns / middleware / WebSocket upgrade の**使用有無を確定**させると、上記 24 件のうち実効影響は数件に絞り込める (下記 未検証事項)。

## 出典 (URL・commit・ファイルパス)

1. GitHub Security Advisory API (published 一覧 68 件、2026-10-11 取得): https://api.github.com/repos/vercel/next.js/security-advisories?per_page=100&state=published&sort=published&direction=desc
2. Advisory 詳細 (range / patched 確認): https://api.github.com/repos/vercel/next.js/security-advisories/GHSA-3x4c-7xq6-9pq8 (CVE-2026-27980)、GHSA-ggv3-7p47-pfv8 (CVE-2026-29057)、GHSA-2xp9-vwfh-vxw4 (AVIF)、GHSA-m99w-x7hq-7vfj (CVE-2026-64641)、GHSA-p9j2-gv94-2wf4 (CVE-2026-64645)、GHSA-36qx-fr4f-26g5 (CVE-2026-44573)、GHSA-h64f-5h5j-jqjh (CVE-2026-44577)、GHSA-mwv6-3258-q52c (CVE-2025-55184)、GHSA-5j59-xgg2-r9c4 (CVE-2025-67779)
3. 最新 stable: https://api.github.com/repos/vercel/next.js/releases/latest → `v16.4.0` (published 2026-10-07T10:03:29Z)
4. tarball 取得 (git コマンド不使用): https://codeload.github.com/vercel/next.js/tar.gz/refs/tags/v14.2.35 、https://codeload.github.com/vercel/next.js/tar.gz/refs/tags/v16.4.0 — 展開先 `C:\Users\neko-\AppData\Local\Temp\opencode\nextjs-sec\v14` `\v16` (16454 / 33996 files、version を package.json で確認)
5. v14.2.35 `packages/next/src/server/app-render/action-handler.ts` (L449-490 CSRF チェック、L184/L281 `__NEXT_PRIVATE_ORIGIN`、L258-268 redirect 同一 host 制約)
6. v14.2.35 `packages/next/src/server/app-render/csrf-protection.ts` (`matchWildcardDomain` / `isCsrfOriginAllowed`、ファイル先頭コメントに remotePatterns との兼用記載) — Node 24 で実測
7. v14.2.35 `packages/next/src/server/image-optimizer.ts` (L247-251 domains/remotePatterns、L300 `new URL(url)`、L311 `hasRemoteMatch`、L641 `fetch(href)`) / v16.4.0 同ファイル (L29 `isPrivateIp` import、L815-824 privateIps 拒否) + `packages/next/src/server/is-private-ip.ts`
8. v14.2.35 `packages/next/src/server/web-server.ts` (L271 `X-Powered-By`) / `packages/next/src/server/send-payload.ts` (L59) / `packages/next/src/server/config-shared.ts` (L619 poweredByHeader doc)
9. v14.2.35 `packages/next/src/build/webpack/plugins/define-env-plugin.ts` (L58-63 `NEXT_PUBLIC_` prefix インライン)
10. v14.2.35 `packages/next/src/server/app-render/parse-and-validate-flight-router-state.tsx` (L27 `JSON.parse(decodeURIComponent(stateHeader))`) / `strip-flight-headers.ts` (存在確認)
11. v14.2.35 `packages/next/src/server/lib/router-utils/block-cross-site.ts` (L56-66 `allowedDevOrigins` warn/block、L86 rawOrigin)
12. v16.4.0 `packages/next/src/server/app-render/action-handler.ts` (L713-716 `Origin: null` 分岐)
13. v14.2.35 `packages/next/src/server/lib/squoosh/{avif,mozjpeg,webp}/*_node_{dec,enc}.js` (`new Function(` 計10件) — v16.4.0 ではヒットなし
14. v14.2.35 `packages/next/src/cli/next-dev.ts` (L28-29 fork) / `packages/next/src/cli/next-info.ts` (L4, L212 `spawn(tool.bin, ...)`)
15. 既存解析レポート (読み参照): `projects/software/oss4/reports/05-nextjs-analysis.md`

※ 対象コードの引用は出典明記の短い抜粋 (識別子名・1-2 行) に限定。ファイル全体の複製は行っていない。

## 確信度 (high/medium/low) と未検証事項

**high**
- GHSA API から取得した advisory 一覧と各 range 表記 (原文)
- v14.2.35 に private IP ガードがなく、v16.4.0 の `is-private-ip` にあること (ソース grep と import 確認)
- v14.2.35 の Server Actions CSRF チェック構造 (Origin 欠損=警告のみ、x-forwarded-host 優先、不一致時の allowedOrigins 適用)
- `csrf-protection.ts` の網羅性実測結果 (Node 24 で v14.2.35 ソースを直接実行)
- 既定ヘッダ (`X-Powered-By` 送出、CSP/HSTS 非付与) はソース定跡から
- v14.2.35 に `x-middleware-subrequest` が存在しないこと (grep)

**medium**
- 14.2.35 への advisory 該当判定 — range は包含表記 ("`>= 13.0.0 < 15.5.21`") で、14.2.x が個別にテストされたかは不明。範囲内であることは読み取れる
- CVE-2025-55184 / 67779 / CVE-2026-27980 / CVE-2026-29057 は API 上 patched version が空のため「影響範囲内だが修正版不明」として扱った (過大評価回避のため medium)
- 脆弱性の実効影響 (LunaLabs での悪用可否) — `next.config.js`・`middleware.ts`・Server Actions 使用実態が未閲覧のため条件的

**low**
- LunaLabs webui の実構成 (standalone / proxy の有無 / images 設定) — コード未閲覧のため推奨は条件付き
- next/image ディスクキャッシュの実挙動 (RPi での実測未実施)

**未検証事項**
1. LunaLabs の `next.config.js` / `middleware.ts` / Server Actions / `images.remotePatterns` 使用実態 (24 件の実効影響の絞り込みに必要)
2. CVE-2025-55184 / 67779 / CVE-2026-27980 / CVE-2026-29057 の修正版 (API に記載なし) — 15.5.x/16.x での fix 有無
3. standalone 実プロセスのレスポンスヘッダ実測 (ローカル起動は時間箱の都合で未実施、T6 として計画化)
4. 15.5.24 / 16.4.0 への更新差分 (05 報告に記載の major 差分の検証)
5. Flight payload の実挙動 (T1) — 管理下の App での実測は未実施

## 次アクション

1. (ユーザー判断・最優先) LunaLabs webui を **15.5.24 以上または 16.3.3/16.4.0** へ更新するか決定。14.2.35 は 24 件の published advisory 範囲内で修正提供なし。15.5.x LTS (`releases/lts/*` ref) が最短。
2. 更新までの即効緩和を実施: AVIF 最適化無効化、`__NEXT_PRIVATE_ORIGIN` 設定、`X-Forwarded-Host` のプロキシ固定、`poweredByHeader: false` + セキュリティヘッダ付与、images remotePatterns のワイルドカード見直し。
3. LunaLabs の実コード (`next.config.js`・`middleware.ts`・Server Actions 使用箇所) を読み、T1-T6 のテスト計画から実行する項目を選別・実施 (管理下のローカルのみ)。
4. Supervisor [kagerou] へ: cmdlog / CHANGELOG / agents-log への記録は本サブエージェントの作業領域外のため、スーパーバイザ側で実施すること (出力先ファイル以外を書かない制約のため)。
5. follow-up: CVE-2025-55184 / CVE-2026-27980 / CVE-2026-29057 の patched version を npm (`next@15.5.x` / `next@16.4.0` の配布物) または release note で確認し、v16.4.0 の影響有無を確定させる。



