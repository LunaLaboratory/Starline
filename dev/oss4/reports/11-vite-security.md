# 11-vite-security

- カテゴリ: Sec
- 対象: vite @ 8.3.4 (リリース tag `v8.3.4` / commit `b6c20f6a8126d8561891e5fb9368e8fc9da37538`) / https://github.com/vitejs/vite
- 実施日: 2026/10/11
- 実行者: subagent-sec-vite-03 (Supervisor [kagerou] 配下)

## 要約 (3行以内)

- Vite 8.3.4 (2026-10-08 リリース) を評価。dev server の `server.fs` 系バイパスは 2026 年アドバイザリ (CVE-2026-39363/39364/39365/53571) を含め全て修正済みで、localhost 実測 46 パスでも 403/フォールバックで漏えいは確認できなかった。
- 一方、WebSocket アップグレードハンドシェイク中にクライアントが RST 切断すると dev server プロセスが未処理例外 (`Error: read ECONNRESET`) でクラッシュする現象を 3 回以上・決定的に再現した (アドバイザリ未掲載の安定性/可用性バグ)。
- LunaLabs では host 束縛・`fs.allow` 明示・HMR/WS 無効化・プロセス管理等の緩和を推奨 (詳細後述)。

## 詳細

### 1. 対象と手法

- 一次資料確認: GitHub Releases API で最新版を `v8.3.4` (published 2026-10-08T12:03:54Z, target commit `b6c20f6`) と特定。`vite.tar.gz` を展开し `packages/vite/src/node` 配下を静的検査。ライブ実測は `npm install vite@8.3.4` した検針用プロジェクト (root=`C:/Users/neko-/AppData/Local/Temp/opencode/vite-sec/proj`, `server.host=127.0.0.1`, port 5199) で実施。外部通信は localhost 自サーバーのみ。
- 許可リスト検証用に root 外 (親ディレクトリ) に `outside-secret.txt` / `outside-secret.map` を配置し、アクセス可否を観測。
- WS 実測は `ws` パッケージおよび生ソケット (手実装フレーミング) を使用。`fetchModule` invoke は `vite:invoke` カスタムイベントで送信。

### 2. CVE / アドバイザリ履歴 (GitHub Security Advisories 一次資料)

vitejs/vite には計 22 件の GHSA が登録されている。直近 4 件 (2026 年) の詳細:

| GHSA | CVE | 重大度 (CVSS v4) | 内容 | 影響/修正 (v8 系) | 公開日 |
|---|---|---|---|---|---|
| GHSA-fx2h-pf6j-xcff | CVE-2026-53571 | high (8.2) | `server.fs.deny` bypass on Windows alternate paths (NTFS ADS `::$DATA` / 8.3 短名) | >=8.0.0,<=8.0.15 → **8.0.16 で修正** | 2026-06-01 |
| GHSA-p9ff-h696-f583 | CVE-2026-39363 | high (8.2) | WebSocket の `fetchModule` に `server.fs` チェックが未適用で任意ファイル読み取り | >=8.0.0,<=8.0.4 → **8.0.5 で修正** | 2026-04-06 |
| GHSA-v2wj-q39q-566r | CVE-2026-39364 | high (8.2) | `server.fs.deny` bypassed with queries | >=8.0.0,<=8.0.4 → **8.0.5 で修正** | 2026-04-06 |
| GHSA-4w7w-66w2-5vf9 | CVE-2026-39365 | medium (6.3) | Path Traversal in Optimized Deps `.map` handling | >=8.0.0,<=8.0.4 → **8.0.5 で修正** | 2026-04-06 |

過去の主な系列 (いずれも現行 8.x では修正済み): CVE-2025-31125 (GHSA-4r4m-qw57-chr8, `?import` と inline/raw の組み合わせ), CVE-2025-30208 (GHSA-x574-m823-4x7w, `?raw??`), CVE-2025-32395 (GHSA-356w-63v5-8wf4, 不正 request-target), CVE-2025-31486 (GHSA-xcj6-pq6g-qj4x, `.svg`/相対パス), CVE-2025-46565 (GHSA-859w-5945-r5v3, `/.`), CVE-2025-24010 (GHSA-vg6x-rcgg-rjx6, 任意サイトからのリクエスト読み取り → host check 導入), CVE-2025-58751/58752, CVE-2025-62522 (GHSA-93m4-6634-74q7, `\`), CVE-2024-45811/45812/31207/23331, CVE-2023-34092/49293。

**傾向**: dev server の `server.fs.deny/allow` 迂回 (URL クエリ・エンコード・ファイルシステム別名の正規化漏れ) が圧倒的多数を占める。dev server を LAN 露出 (`--host`) させた場合にのみ深刻な影響 (機密ファイル読み取り) となることが全アドバイザリの前提条件。

### 3. コード検査 (v8.3.4 / commit b6c20f6)

- **fs 許可判定** `isFileLoadingAllowed` (`packages/vite/src/node/server/middlewares/static.ts:321`): `fs.strict` 既定 true の下で (a) Windows 8.3 短名パスらしいパスを拒否 (`looksLikeWindowsShortNamePath`, static.ts:309、CVE-2026-53571 対策)、(b) ドライブレター以降の `:` を拒否 (NTFS ADS 対策、static.ts:338-343)、(c) `fsDenyGlob` (config.ts:2166、picomatch `nocase: true`)、(d) `safeModulePaths`/`fs.allow` 前置一致 (`isParentDirectory`, utils.ts:258)。パス包含判定は末尾スラッシュ付き prefix 比較 + 大文字小文字無視 FS 対応。
- **既定 deny リスト** (`server/index.ts:1254` 付近、docs は同ファイル 265 行): `['.env', '.env.*', '*.{crt,pem,key,p12,pfx,cer,der}', '.npmrc', '.yarnrc.yml', '**/.git/**']`。
- **request-target 検証** `server/middlewares/rejectInvalidRequest.ts`: `#` を含む URL は 400 (CVE-2025-32395 系対策)。
- **host check** `server/middlewares/hostCheck.ts`: `host-validation-middleware` で `allowedHosts` 検証 (CVE-2025-24010 系対策)。
- **WebSocket 接続ゲート** `server/ws.ts:169` `shouldHandle`: (i) Host ヘッダが `allowedHosts` に無い場合は拒否、(ii) Origin ヘッダが有る (ブラウザ由来) 場合は HMR トークン検証 (`hasValidToken`, ws.ts:104)、(iii) Origin 無しの非ブラウザ接続は後方互換で許可 (コメントで正当化)。`vite-ping` プロトコルは何処からでも許可。
- **WS invoke** `server/environment.ts:158`: `fetchModule` invoke handler は `context.disableFetchModule` が真なら例外を投げる。`config.ts:268` の `defaultCreateClientDevEnvironment` は **`disableFetchModule: true` が既定**。これが CVE-2026-39363 の実効修正 (HTTP 側の `checkLoadingAccess` に加え、WS 実行路自体を無効化)。
- **WASM** `plugins/wasm.ts:129`: `?vite-wasm-instance` は `cleanUrl` 後に通常のモジュール解決へフォールバックするため fs チェックが適用される (GHSA-vfpm-58rq-9qcg 対策)。
- **動的コード実行経路**: `new Function` 相当は SSR モジュールランナー (`ssr/runtime`) と optimizeDeps の CJS shim に限定され、いずれも fs チェック済みパス経由。`dynamic import` のユーザー入力経路は `fetchModule` (既定無効) と transform ミドルウェア (fs チェックあり) の 2 経路で、どちらもチェックを通過した ID のみ到達。

### 4. セキュリティテスト計画と実測結果 (localhost 実測)

**plan**: dev server (127.0.0.1:5199) を起動し `curl` 代替の Python/Node クライアントで以下を実施: (a) root 外ファイル取得 (`/@fs/<絶対パス>`, .. トラバーサル), (b) 特殊エンコード (`%2e%2e`, `..%2f`, `..%5c`, `/.%2e`, `//`, `%00`, `#$DATA`, `?raw??` 等), (c) `/@fs/` 直接アクセス、`?import&raw`・`?url`・`?inline`・`?vite-wasm-instance` 等のクエリ変異、および WS 経由の `fetchModule` invoke。証跡ファイル: `vite-sec/results-http.txt`・`results-http2.txt`・`results-http3.txt` (一時領域)。

**結果一覧 (主要 26 ケース)**:

| # | リクエスト | 結果 | 判定 |
|---|---|---|---|
| 1 | `GET /` | 200 (index.html) | 正常 |
| 2 | `/.env`, `/.env?raw`, `?import&raw`, `?url`, `?inline`, `?import&url&inline`, `?v=1`, `?v=1&import&raw` | 全て 403 Restricted | ブロック (既定 deny + クエリ変異耐性) |
| 3 | `/.env?url??`, `/.env?raw??`, `/.env?import&raw??` (CVE-2025-30208/31125 系) | 403 | ブロック |
| 4 | `/@fs/<絶対パス>/outside-secret.txt` 及び `?raw`・`?import&raw`・`?url`・`?inline` 付き | 全て 403 | ブロック (allow 外) |
| 5 | `/@fs/<絶対パス>/outside-secret.map` (GHSA-4w7w 系) | 403 | ブロック |
| 6 | `/@fs/<絶対パス>/outside-secret.txt?vite-wasm-instance` (GHSA-vfpm 系) | 403 | ブロック |
| 7 | `/@fs/<proj>/node_modules/vite/package.json` (allow 内対照) | 200 (実内容) | 正常 (許可範囲内) |
| 8 | `/.env::$DATA`, `/.env::$DATA?raw` (CVE-2026-53571 系) | 403 | ブロック (colon 棄却) |
| 9 | `/.env/.` (CVE-2025-46565 系) | 403 | ブロック |
| 10 | `/.env#x` (request-target 不正) | 400 | ブロック (rejectInvalidRequest) |
| 11 | `/..%2f..%2f..%2f..%2fWindows/win.ini` 等エンコードトラバーサル 8 種 | 200 **ただし SPA フォールバックの index.html** (ファイル内容ではない) | 漏えい無し |
| 12 | `/src/main.js%00.txt`, `/src/main.js?url??` 等 | 200 (フォールバックまたは正常 transform) | 漏えい無し |
| 13 | `/node_modules/vite/package.json`, `?raw` | 200 | 許可範囲内 (root 配下) |
| 14 | `/@vite/env` | 200 だが内容はクライアント env shim のコード (`.env` 値は非含入) | 漏えい無し |

補足: 11 の 200 は HTML フォールバック (SPA) 応答であり、レスポンス先頭 60-100 バイトを確認してファイル内容でないことを検証した。root 外ファイル (outside-secret.txt 内容 `SECRET-OUTSIDE-ROOT...`) は全ケースで検出されず。

**WS 実測** (`ws.ts` shouldHandle の検証):

| # | 接続 | 結果 |
|---|---|---|
| A | `vite-hmr` プロトコル、Origin 無し (非ブラウザ) | ハンドシェイク成功 (設計通り許可) |
| B | `vite-hmr` + `Origin: http://evil.example` | **400** (トークン要求) |
| C | `vite-hmr` + `Origin: http://127.0.0.1:5199` | 400 (ページ配布トークンが無いため) |
| D | `vite-ping` プロトコル | 即 close (1000) |
| E | `vite:invoke` で `fetchModule(file://<root 外>?raw)` | **Error: "fetchModule is disabled in this environment"** (CVE-2026-39363 ブロック) |
| F | 同 invoke、allow 内ファイル | 同じく拒否 (無効化は環境単位) |

### 5. 新たに発見した挙動: dev server の ECONNRESET クラッシュ (未確認バグ)

**条件**: dev server ポートへ TCP 接続し WebSocket アップグレード要求 (`Upgrade: websocket`) を送った後、`vite-hmr`/`vite-ping` 以外の (または無い) `Sec-WebSocket-Protocol` のままクライアントが RST 切断する。

**観測**: `ws.ts` の `hmrServerWsListener` はプロトコル不一致の upgrade を何も処理せず socket を放置する。Node の HTTP server は 'upgrade' listener が登録されているため socket を自動破棄せず、放置 socket への `error` handler も存在しない。クライアントが RST すると `Emitted 'error' event on Socket instance: Error: read ECONNRESET` が未処理になり **dev server プロセスが exit する**。

**再現性**: 3 回以上発生。決定的再現: `net` で素の upgrade 要求送出 → 1.5 秒後に `resetAndDestroy()` → 直後に `ECONNREFUSED` (サーバー死亡)。優雅な FIN 切断 (`c.end()`) ではクラッシュしない。

**影響評価**: 可用性 (availability) のみ。dev server プロセスの終了であり、機密性・完全性への影響は確認されていない。`fs`/HMR 機能が一時不能になり作業が中断する。再起動で復旧。認証情報の書込み等は行っていない。

**重大度判断**: Low〜Medium (dev server 到達性が必要、DoS は再起動で回復、情報漏えいなし)。**アドバイザリ DB に未掲載**のため、確定脆弱性ではなく未確認の安定性課題として扱う。root cause は Node v24.19.0 の socket error 摘出との組み合わせと推測するが未検証。

### 6. 攻撃サーフェス整理 (dev server を LAN 露出させた場合)

1. **root 外ファイル読み取り**: 8.3.4 では `fs.strict` + deny/allow + 正規化 (ADS・8.3 短名・`:`・`#`) で遮断。実測でも全クエリ変異をブロック。ただし `fs.allow` 未設定時の既定値は searchForWorkspaceRoot による**ワークスペース root** まで広がる点に注意。
2. **任意モジュール transform**: root 内ファイルは transform される (設計)。root 外は不可。root 内の `.js` はブラウザに transform 後コードが露出するが本来の開発対象。
3. **.env 露出**: ファイル自体は deny リストでブロック。`import.meta.env` は `VITE_` プレフィックス変数のみ注入 (サーバー側で読み込み)。`/@vite/env` は shim コードのみ。
4. **proxy の SSRF 化**: `server.proxy` の転送先は設定依存。LAN 露出すると外部クライアントが設定済み内部ホストへのリクエストを dev server 経由で送れるようになり、到達範囲が拡大する (設定リスク。攻撃者制御ではないが露出対策が必要)。
5. **dist 配信物**: 本 eval 対象は dev server。production ビルド成果物は静的ファイルで、sourcemap は既定無効。
6. **依存の事前バンドル**: `node_modules/.vite` は root 配下にあれば allow 範囲。サプライチェーンは npm 監査の範囲。
7. **WS 無認証接続**: 非ブラウザ (Origin 無し) 接続は設計上許可される。現行は `fetchModule` 既定無効 + host チェックで緩和されているが、カスタム invoke handler を追加するプラグインは新たな面を作りうる。
8. **NEW: ECONNRESET クラッシュ** (§5)。

### 7. LunaLabs での推奨設定・運用

1. **binding ホスト**: `server.host` は `127.0.0.1` または LunaLabs の利用 LAN IF アドレスを明示指定。`0.0.0.0` (全IF聴取) は避ける。`--host` は allowedHosts にそのホストを追加するため、露出とセットで定義すること。リモートから触る必要がある場合は `--host` 露出より SSH トンネル/ポートフォワードを選ぶ (CVE-2025-24010 系の DNS rebinding・任意サイト読み取りを前提から消せる)。
2. **`fs.allow` を明示・最小化**: 未設定だとワークスペース root まで広がる。プロジェクト root 配下のみ許可する `server.fs.allow: [searchForWorkspaceRoot(root)]` ではなく、用途ファイルが在る最小ディレクトリ配列を明示する。`fs.strict` は既定 true のまま維持 (false は全チェック無効化なので絶対にしない)。
3. **HMR / WS 無効化の条件**: HMR を使わない構成 (静的検証・CI・共有サーバ・デモ用) では `server.hmr: false`、WS を全く使わないなら `server.ws: false` を設定。WS 面 (§6-7) と WS 経由 invoke を根絶できる。逆に HMR が必要な開発中は、Host allow + トークン + fetchModule 既定無効という多層が効いているため有効のままで可。
4. **`server.proxy` の管理**: プロキシ転送先の一覧を棚卸しし、LAN 露出時に外部から内部ホストへ抜けられないか確認。露出時はプロキシ設定を外すか firewall で補う。
5. **依存更新**: vite は 8.x 最新パッチ (8.3.4 時点) を维持。特に 8.0.16 未満は CVE-2026-53571 (Windows ADS/8.3 短名) の影響範囲。LunaLabs は Windows 開発機が主体なので最重要。
6. **プロセス管理**: §5 の ECONNRESET クラッシュに備え、dev server は pm2/systemd/supervisor 等で自動再起動させる。根本対策は上流修正待ち (報告を推奨)。
7. **シークレット管理**: `.env` は deny リストで保護されるが、開発機には平文で存在する。`*.{crt,pem,key}` も同様。repo からは除外し、平文保存を避ける運用手順と合わせること。
8. **CI での unsafe 設定混入検出**: `fs.strict: false`・`server.host: '0.0.0.0'`・`allowedHosts: true` 等の危険設定が混入しないよう lint/CI チェックに入れると効果的。

## 出典 (URL・commit・ファイルパス)

一次資料:
1. https://github.com/vitejs/vite/releases/tag/v8.3.4 — および Releases API `https://api.github.com/repos/vitejs/vite/releases/latest` (published 2026-10-08T12:03:54Z, `target_commitish: b6c20f6a8126d8561891e5fb9368e8fc9da37538`)
2. https://github.com/vitejs/vite/security/advisories/GHSA-fx2h-pf6j-xcff — CVE-2026-53571 (high, CVSS v4 8.2, `server.fs.deny` bypass on Windows alternate paths, patch 8.0.16, published 2026-06-01)
3. https://github.com/vitejs/vite/security/advisories/GHSA-p9ff-h696-f583 — CVE-2026-39363 (high, 8.2, Arbitrary File Read via Dev Server WebSocket, patch 8.0.5, 2026-04-06)
4. https://github.com/vitejs/vite/security/advisories/GHSA-v2wj-q39q-566r — CVE-2026-39364 (high, 8.2, `server.fs.deny` bypassed with queries, patch 8.0.5, 2026-04-06)
5. https://github.com/vitejs/vite/security/advisories/GHSA-4w7w-66w2-5vf9 — CVE-2026-39365 (medium, 6.3, Path Traversal in Optimized Deps `.map` Handling, patch 8.0.5, 2026-04-06)
6. https://github.com/vitejs/vite/security/advisories (一覧 22 件) — 過去分: GHSA-4r4m-qw57-chr8 (CVE-2025-31125), GHSA-x574-m823-4x7w (CVE-2025-30208), GHSA-356w-63v5-8wf4 (CVE-2025-32395), GHSA-xcj6-pq6g-qj4x (CVE-2025-31486), GHSA-859w-5945-r5v3 (CVE-2025-46565), GHSA-vg6x-rcgg-rjx6 (CVE-2025-24010), GHSA-93m4-6634-74q7 (CVE-2025-62522), GHSA-vfpm-58rq-9qcg, GHSA-rq7h-c2jc-7f22, GHSA-g4jq-h2w9-997c (CVE-2025-58751), GHSA-jqfw-vq24-v9c3 (CVE-2025-58752)
7. 公式ドキュメント: https://vite.projects/software/config/server-options (server.fs.allow / server.fs.deny / server.host / server.hmr / server.ws / server.allowedHosts)

ソースファイル (commit b6c20f6 / v8.3.4, `packages/vite/src/node/` 配列):
- `server/middlewares/static.ts` (L321 `isFileLoadingAllowed`、L309 `looksLikeWindowsShortNamePath`、L338-343 colon/NTFS ADS 棄却、L258 付近 `isFileServingAllowed`、L359 `checkLoadingAccess`)
- `server/middlewares/rejectInvalidRequest.ts` (`#` を含む request-target を 400)
- `server/middlewares/hostCheck.ts` (`host-validation-middleware` 利用)
- `server/index.ts` (L265 付近 docs @default deny リスト、L1254 既定 deny、L577 `createWebSocketServer`)
- `server/ws.ts` (L169 `shouldHandle`、L104 `hasValidToken`、L226-236 `hmrServerWsListener`)
- `server/environment.ts` (L158-172 `setInvokeHandler`、`disableFetchModule` 分岐)
- `config.ts` (L268 `disableFetchModule: true`、L2166 `fsDenyGlob` picomatch)
- `utils.ts` (L258 `isParentDirectory`)
- `plugins/wasm.ts` (L129 `?vite-wasm-instance` の cleanUrl 処理)
- `ssr/fetchModule.ts` (fetchModule 本体)

実測証跡 (一時領域、コミット対象外): `C:/Users/neko-/AppData/Local/Temp/opencode/vite-sec/results-http.txt`, `results-http2.txt`, `results-http3.txt`, `vite-err*.log`

## 確信度 (high/medium/low) と未検証事項

- **high**: 対象バージョン・commit の特定 (リリース API と tarball・npm install 版 8.3.4 の三者一致)。アドバイザリ内容・修正バージョン (GHSA 本文 JSON から直接抽出)。静的コード検査の該当箇所 (fix が 8.3.4 に存在すること)。localhost 実測のブロック結果 (403/400/フォールバック)。
- **high**: WS の Origin 付き接続が 400 (トークン要求) で拒否されること、非 Origin 接続は許可されること、`fetchModule` invoke が既定で拒否されること。
- **medium〜high**: ECONNRESET クラッシュの**現象と決定的再現**は high。ただし「未処理 error の根因が Vite 側の socket 放置か Node v24 の挙動か」の切り分け、他 Node 版 / Linux / macOS での再現性、上流 issue 有無は**未検証**。確定脆弱性 (CVE 相当) ではなく未確認の安定性課題として記載した。
- **未検証事項**:
  1. `server.host` を LAN に束帯した状態 (`--host`) での allowedHosts 動作・allowedHosts 追加ホスト経由の攻撃は未実施 (localhost 評価の範囲外)。
  2. Windows 8.3 短名の**実ファイル**を使った CVE-2026-53571 再現 (短名生成が有効なボリュームが必要) は未実施。コード上の棄却処理の存在と `::$DATA` の 403 で確認にとどめる。
  3. optimizeDeps の `.map` トラバーサル (CVE-2026-39365) は optimizer 実行が絡むため未再現。`/@fs/*.map` の 403 で関連経路のブロックは確認。
  4. vite-plus パッケージ (npm の別配布物) は対象外。
  5. E2E playground ではなく最小構成プロジェクトでの評価のため、カスタムプラグイン・middlewareMode・appType custom 等の構成差は未カバー。

## 次アクション

1. [優先度: 高] ECONNRESET クラッシュについて、`server/ws.ts` の `hmrServerWsListener` が不一致プロトコル/パスの upgrade を socket ごと破棄せず放置している点を、最小再現コードと共に vitejs/vite へ issue として報告する (本レポートの §5 を添付)。修正パッチ案は `ws.ts` の listener で不一致時に `socket.destroy()` するか、upgrade socket に `error` listener を付与する形。
2. [優先度: 高] LunaLabs の `vite.config` に §7 の推奨を実装: host 束縛明示・`fs.allow` 最小化・HMR 不要箇所は `server.hmr: false`・proxy 棚卸し。設定差分はレビュー可能な形で PR 化。
3. [優先度: 中] LunaLabs の Windows 開発機が 8.0.16 未満の vite を使っていないか診断 (CVE-2026-53571 の影響範囲)。8.3.4 への更新を定型化。
4. [優先度: 中] `--host` 露出時の評価を追加実施し、allowedHosts・トークン・proxy の実挙動を確認する (本レポートの未検証事項 1)。
5. [優先度: 低] dev server の自動再起動 (プロセスマネージャ) を LunaLabs 標準に追加。根本修正までの緩和。
6. [優先度: 低] 継続監視: vite の GHSA は年 4-6 件の高頻度。リリース購読または dependabot 相当の監視を設定し、次回アップデート時に再評価。


