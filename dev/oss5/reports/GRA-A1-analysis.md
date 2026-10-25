# GRA-A1 Grafana 解析・分析・リバースエンジニアリング・評価
- カテゴリ: A
- 対象: grafana@13.3.0-pre / commit 60136d15f0342b7c2e9b66402faed05f9d89c09c / https://github.com/grafana/grafana
- 実施日: 2026/10/10
- 実行者: GRA-A1 subagent (Supervisor: asagiri v1)
- clone: default branch `main` / HEAD commit `60136d15f0342b7c2e9b66402faed05f9d89c09c` (shallow `--depth 1`) / clone日時 2026-10-10 (JST)

## 要約 (3行以内)
- Grafana は Grafana Labs 製の観測・可視化プラットフォーム。Go 1.27.2 バックエンド (`pkg/`, `apps/`) + React/TS フロントエンド (`public/`, `packages/`) のモノレポで、計 ~6,865 Go ファイル・~9,166 TS/TSX ファイル、96 個の GitHub Actions ワークフローを持つ大規模 OSS。
- 中核は (a) 署名検証付きプラグイン体系 (gRPC バックエンドプラグイン + near-membrane フロントエンド sandbox)、(b) データソース抽象 (HTTP プロキシ系と query service 系の 2 系統)、(c) 統一アラート ngalert の式パイプライン評価・スケジューリング、(d) K8s 風 aggregated apiserver + `apps/` (grafana-app-sdk) へのリソース API 化。
- 最大の論点はライセンスで、本 repo の既定は **AGPL-3.0-only** だが `packages/grafana-data`・`grafana-schema`・`grafana-ui`・`grafana-runtime` 等は **Apache-2.0** で個別配布。LunaLabs 組み込みは AGPL 伝播を避けるため「Apache-2.0 パッケージ利用 / 別プロセス実行 / クリーンルームリライト」が現実的。

## 1. ライセンス (LICENSE 実読。SPDX ID を正確に・AGPL 伝播範囲を明記)
- ルート `LICENSE` を実読。**GNU AFFERO GENERAL PUBLIC LICENSE, Version 3, 19 November 2007** の全文 (Preamble → Terms and Conditions → 第1〜17条)。1-2 行目に FSF の copyright 行。
- **SPDX ID: `AGPL-3.0-only`**。根拠は 3 つ: (i) `LICENSING.md:5` が "The default license for this project is [AGPL-3.0-only](LICENSE)" と明記、(ii) `package.json:3` が `"license": "AGPL-3.0-only"`、(iii) LICENSE ファイル本文が AGPL v3。
- **ディレクトリ単位のライセンス分割** (`LICENSING.md` 実読、1-41 行):
  - **Apache-2.0**: `packages/grafana-data/`, `packages/grafana-e2e-selectors/`, `packages/grafana-runtime/`, `packages/grafana-ui/`, `packaging/`, `kinds/`, `pkg/kinds/`, `pkg/kindsys/`, `pkg/registry/schemas/`, `grafana-mixin/`, `public/app/features/explore/TraceView/components`, `public/img/icons/solid/`, `public/img/icons/unicons/`
  - **original upstream license**: `public/vendor/`
  - **MIT**: `.github/workflows/actionlint-format.txt` (rhysd/actionlint の vendored testdata、それを使う workflow 自体は AGPL-3.0-only)
- **LICENSING.md の列挙は実態より狭い** (要確認)。 `packages/` 配下には実際に `LICENSE_APACHE2` ファイルが置かれ `package.json` の `license` が `Apache-2.0` のパッケージが他にも存在する: `grafana-schema`, `grafana-alerting`, `grafana-api-clients`, `grafana-flamegraph`, `grafana-i18n`, `grafana-openapi`, `grafana-plugin-compat`, `grafana-test-utils`, `grafana-eslint-rules`。逆に `packages/grafana-sql` と `packages/grafana-o11y-ds-frontend` は `LICENSE_AGPL` + `package.json: AGPL-3.0-only` なので **AGPL** であり混同してはならない。`packages/get-document` と `packages/mapbox-jsonlint-lines-primitives` は MIT。よって個別パッケージ利用時は `LICENSING.md` ではなく各 `package.json` の `license` と `LICENSE_*` ファイルを正とすること。
- **AGPL-3.0-only の伝播範囲**:
  - 第4条・第5条: copyleft。「一つのプログラム」と見なされる範囲 (改変・結合・静的リンク) の派生物は全体が AGPL で配布要件に服す。
  - **第13条 (ネットワーク利用)**: 改変版をネットワーク越しにユーザへ提供する場合、その全ユーザへ対応ソースの提供義務がある。GPL との最大の差であり、LunaLabs が Grafana AGPL 部分を改変してサービス提供すると提供義務が発生する。
  - **分離の根拠**: AGPL は別プロセス・独立プログラムとの通信は結合と見なさない。したがって (i) バックエンドプラグイン (別プロセス・gRPC)、(ii) 別プロセスの Grafana サーバと HTTP/JSON でやり取りする LunaLabs 自前コード、(iii) `public/vendor/` 相当の独立ライブラリは AGQL 伝播対象になりにくい。一方、AGPL ソースを **LunaLabs バイナリにコンパイル・静的リンク** すると結合と見なされるリスクが高い。
- **OSS repo と enterprise の関係** (静的解析で確認):
  - Grafana Enterprise は別リポジトリ (docs から `grafana/grafana-enterprise` への言及多数、例 `contribute/backend/upgrade-go-version.md:26`, `contribute/style-guides/e2e-playwright.md:294`)。
  - 本 repo は注入スロットを持つ: `Makefile:121` `ENTERPRISE_EXT_FILE = pkg/extensions/ext.go`、`Makefile:175` `ENTERPRISE_FE_EXT_FILE = public/app/extensions/index.ts`。ファイルが存在すれば enterprise ビルド (`Makefile:122-129`, `swagger-enterprise-gen`, `gen-enterprise-go`, `i18n-extract-enterprise`)。
  - `pkg/extensions/enterprise_imports.go:1-4` は `//go:build never` の生成物 (`scripts/ci/generate-enterprise-imports`) で、約 825 行の blank import 列。これが enterprise 側が OSS のどのパッケージにぶら下がるかの索引になる。
  - wire build tag: `pkg/server/initialize_oss.go:1` `//go:build !enterprise && !pro`。Enterprise ビルドでは `enterprise_wire_gen.go` が同関数を提供 (`initialize_oss.go:19-21`)。
  - `pkg/services/licensing/oss.go` の `OSSLicensingService` は固定で `HasValidLicense()=false` (:20)、`Edition()="Open Source"` (:28)、`ContentDeliveryPrefix()="grafana-oss"` (:36)。インターフェースは `licensing/models.go:3`。
  - feature gating: `pkg/services/featuremgmt/registry.go` (feature toggle の集中定義)。Enterprise 向け toggle 例 `registry.go:1067` "Enables custom dashboard templates for enterprise"、`registry.go:2805` `plugins.marketplaceLicensing`。
  - docs 側は `docs/.../configure-security-hardening/index.md:8-9` の `products: [enterprise, oss]` ラベルで OSS/Enterprise 対象を明示。

## 2. モジュール構成
- ルート Go module: `github.com/grafana/grafana` (`go.mod:1`)、`go 1.27.2` (`go.mod:3`)。`go.work` で 38 ワークスペース (ルート + `apps/` 19 + `pkg/` サブモジュール群)。`go.mod` は 732 行、直接依存は owner コメント `// @grafana/...` 付きで 269 件。
- フロントエンド: `package.json:6` `"version": "13.3.0-pre"`、`"private": true`、yarn (Berry, `.yarnrc.yml` + `yarn.lock`) + nx (`project.json`, `nx.json`) + webpack/rspack の 2 系統。
- 主要ディレクトリ:
  - `pkg/` — バックエンド本体。`pkg/api` (HTTP ハンドラ・swagger 注釈)、`pkg/server` (wire DI・module システム・health)、`pkg/services/` (実質 100 近いサービス: `accesscontrol`, `ngalert`, `datasources`, `datasourceproxy`, `provisioning`, `pluginsintegration`, `authn`, `authz`, `apiserver`, `secrets`, `sqlstore`, `licensing` 等)、`pkg/plugins/` (プラグインマネージャ・signature・repo・pluginscdn・storage)、`pkg/tsdb/` (組み込み DS: `azuremonitor`, `cloudwatch`, `graphite`, `grafanads`, `grafana-testdata-datasource`)、`pkg/expr/` (式エンジン)、`pkg/registry/` (K8s 風 aggregated apiserver の resource registry)、`pkg/storage/` (unified storage・legacysql)、`pkg/apimachinery/` (identity・utils・errutil)、`pkg/kinds/`, `pkg/setting/` (INI 設定), `pkg/web/` (ルータ), `pkg/middleware/` (csrf・cookies 等)。
  - `apps/` — grafana-app-sdk ベースの 19 Go アプリ (独立 go.mod): `dashboard`, `folder`, `iam`, `playlist`, `preferences`, `scope`, `shorturl`, `secret`, `plugins`, `provisioning`, `quotas`, `collections`, `correlations`, `annotation`, `live`, `dashvalidator`, `advisor`, `logsdrilldown`, `example` + `alerting/{alertenrichment,alertrulequality,notifications,rules}`。
  - `public/` — フロントエンド。`public/app/features/` (dashboard, alerting, explore, plugins, query, variables, panels 等)、`public/app/plugins/` (コアプラグイン: パネル 28 + データソース 8)、`public/dashboards/`, `public/locales/`, `public/sass/`, `public/vendor/` (upstream license)。
  - `packages/` — 17 の npm パッケージ: `grafana-data` (DataFrame・フィールド・型), `grafana-schema` (CUE 由来の dashboard 型), `grafana-ui`, `grafana-runtime` (plugin 向け runtime services), `grafana-alerting` (`github.com/grafana/alerting` 由来), `grafana-api-clients`, `grafana-openapi`, `grafana-plugin-compat`, `grafana-i18n`, `grafana-flamegraph`, `grafana-sql` (AGPL), `grafana-o11y-ds-frontend` (AGPL) 等。
  - 補助: `conf/` (`defaults.ini` 約 2,100 行・provisioning のサンプル YAML)、`packaging/` (deb/rpm/msi/mac/docker/wrappers/autocomplete)、`scripts/` (webpack・rspack・cli), `e2e-playwright/`, `docs/`, `contribute/`, `devenv/`, `kinds/`, `cue.mod/`, `Dockerfile`, `Makefile`, `latest.json` (deprecated、stable: 10.2.3)。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.1 データソース抽象とクエリフロー (バックエンド)
バックエンドには**正規化されたデータソースアクセスが 2 系統**存在する。

**(A) 汎用 HTTP プロキシ (リソースアクセス向け)**
- ルート: `pkg/api/api.go:410-411` — `/proxy/uid/:uid` と `/proxy/uid/:uid/*` (いずれも `datasourceRoute.Any`)。`authorize(ac.EvalPermission(datasources.ActionQuery))` による RBAC 評価と `requestmeta.SetSLOGroup(SLOGroupHighSlow)`。
- ハンドラ: `hs.ProxyDataSourceRequestWithUID` (`pkg/api/dataproxy.go:53-55` は deprecated な ID 版、UID 版が現行) → `pkg/services/datasourceproxy.ProxyDatasourceRequestWithUID` (`pkg/services/datasourceproxy/datasourceproxy.go:70`)。
- 中核: `pkg/api/pluginproxy/DataSourceProxy` (`ds_proxy.go:55`)。
  - `NewDataSourceProxy` (`:79`) — DataSource ロード (`dataSource.DataSource`) → `validation.ValidateURL(pluginType, ds.Spec.URL())` で target URL 検証 → `identity.GetRequester(ctx)` で要求者取得。失敗時はそのまま error 伝播。
  - `HandleRequest` (`:124`) — `validateRequest` → `GetHTTPTransport` (TLS cert ロード) → httputil.ReverseProxy に `director`/`modifyResponse` を渡す。
  - `newHTTPClient` (`:117`) — `Timeout: 30 * time.Second`、`http.ProxyFromEnvironment`。
  - `modifyResponse` (`:146` 付近) — 上流 DS からの 401 を 400 に変換し "Authentication to data source failed"。
  - `director` (`:207`) — URL 組み立て、シークレット復号、OAuth token 付与、trace header 付与 (`addTraceFromHeaderValue`, `:199`)。
  - `idTokenDeriver` (`:71`) — On-Behalf-Of アクセストークンがない要求者向けに `X-Grafana-Id` を導出 (nil で無効化)。型は `authnlib.IDTokenDeriver` (github.com/grafana/authlib/authn)。
- **セキュリティ実装 (静的解析で確認した範囲)**:
  - `validateRequest` (`:337`): ① `checkWhiteList` (`:460`) — `[dataproxy] whitelist` が非空なら target host が含まれることを必須 (不一致は 403 "Data proxy hostname and ip are not included in whitelist")。② Elasticsearch DS は `DELETE`/`PUT` を禁止、`POST` は `_msearch` のみ (`:342-351`)。③ `pluginRoutes` を `CleanRelativePath` 正規化して前方一致で照合し、一致 route に対し `hasAccessToRoute` (`:406`) で `route.ReqAction` (RBAC) → `route.ReqRole` (org role) の順に評価。④ マッチしなかった残り: Prometheus / Amazon Prometheus / Azure Prometheus / Loki は `DELETE`/`PUT`/`POST` を拒否 (`:392-401`)。
  - `logRequest` (`:425`) — `[dataproxy] logging` 有効時のみリクエスト body をログ。URI は `util.SanitizeURI` でサニタイズ。
  - route 定義はプラグイン側 (`plugins.Route`) が宣言する allowlist 方式。

**(B) 構造化クエリ (DataQuery フロー)**
- ルート: `pkg/api/api.go:503` — `apiRoute.Post("/ds/query", ..., authorize(ac.EvalPermission(datasources.ActionQuery)), hs.getDSQueryEndpoint())`。
- 分岐: `getDSQueryEndpoint` (`pkg/api/ds_query.go:36`) — feature toggle `featuremgmt.FlagQueryServiceRewrite` が有効なら、パスを `/apis/datasource.grafana.app/v0alpha1/namespaces/<ns>/query` に書き換えて apiserver の query service へ直送 (`:41-49`)。無効なら `routing.Wrap(hs.QueryMetricsV2)`。
- `QueryMetricsV2` (`:69`) → `pkg/services/query.ServiceImpl`。
  - `Service` インターフェース (`pkg/services/query/query.go:73`): `Run`, `QueryData`, `QueryDataNew` (per-query time range 対応の前方互換版), `GetSQLSchemas`。
  - `ProvideService` (`:48`) — `concurrentQueryLimit` は `[query] concurrent_query_limit`、未設定なら `runtime.NumCPU()`。
  - `queryData` (`:106`) — `parseMetricRequest` で datasource UID ごとにグルーピング → ① 式あり or `fromAlert` なら `handleExpressions`、② 単一 DS なら `handleQuerySingleDatasource`、③ 複数 DS なら `executeConcurrentQueries` (`golang.org/x/sync/errgroup`)。
  - 観測/ルーティング用ヘッダ定義 (`:36-46`): `X-Plugin-Id`, `X-Datasource-Uid`, `X-Dashboard-Uid`, `X-Panel-Id`, `X-Dashboard-Title`, `X-Panel-Title`, `X-Panel-Plugin-Id`, `X-Query-Group-Id`, `X-Grafana-From-Expr`, `X-Grafana-Caller-Id`。**フロント側の同一定義**は `packages/grafana-runtime/src/utils/DataSourceWithBackend.ts:63-75` の `PluginRequestHeaders` (enum) で、ここまで 1:1 対応する。
  - リクエスト妥当性: `parsedRequest.validateRequest` (`pkg/services/query/models.go:34`) — RefID 重複で `ErrDuplicateRefId`。ただし 45-48 行で `if true { return nil }` により HTTP header 検証は実質無効化 (PR #58871 のコメント)。
- **プラグイン実行**: `ServiceImpl.pluginClient` (`plugins.Client`) 経由。バックエンドプラグインは別プロセス (`pkg/plugins/backendplugin/grpcplugin`)、組み込み DS はインプロセス。`backend.QueryDataRequest` / `backend.QueryDataResponse` は `github.com/grafana/grafana-plugin-sdk-go/backend` の型 (全経路共通)。
- **組み込みデータソース** (メインプロセス内実装): `pkg/tsdb/grafanads/grafana.go:74`, `pkg/tsdb/azuremonitor/azuremonitor.go:87`, `pkg/tsdb/cloudwatch/cloudwatch.go:148` (型は `DataSource`), `pkg/tsdb/graphite/graphite.go:84`, `pkg/tsdb/grafana-testdata-datasource/testdata.go:68`。いずれも `QueryData(ctx context.Context, req *backend.QueryDataRequest) (*backend.QueryDataResponse, error)` を実装。

### 3.2 アラート評価 (Grafana 統一アラート / ngalert)
- パッケージ doc (`pkg/services/ngalert/eval/eval.go:1-2`) が仕様: "executes the condition for an alert definition, evaluates the condition results, and returns the alert instance states"。
- **契約**: `EvaluatorFactory.Create(ctx, condition) (ConditionEvaluator, error)` (`:31`)。`ConditionEvaluator` (`:37-42`) は `EvaluateRaw` (生の `backend.QueryDataResponse`) と `Evaluate` (Results 化)。`mockery --name ConditionEvaluator` でモック生成 (`:36`)。
- **堅牢化**: `EvaluateRaw` (`:61`) は `defer` + `recover()` (`:62-72`) で panic をログ化 (現在時刻 + `debug.Stack()`)。`evalTimeout >= 0` なら `context.WithTimeout` (`:75-79`)。`evalResultLimit > 0` なら condition のフレーム数超過を検出してエラー (`:84-93`、 "Query evaluation returned too many results")。
- **式との接続**: `expressionExecutor.ExecutePipeline` / `expressionBuilder.BuildPipeline` (`:44-51`) を通じて `pkg/expr.DataPipeline` を実行。`expr.DatasourceType = "__expr__"`, `DatasourceUID = "__expr__"`, `DatasourceID = -100`, `OldDatasourceUID = "-100"` (`pkg/expr/service.go:27-41`)。ノード種別は `NodeTypeFromDatasourceUID` (`:50`) が `TypeCMDNode` / `TypeMLNode` / `TypeDatasourceNode` に振り分ける。
- **スケジューラ** (`pkg/services/ngalert/schedule/`): `alertRule` (`alert_rule.go`) の主メソッドは `Eval` (`:206`) / `Update` (`:227`) / `Stop` (`:245`) / `Run` (`:251`) / `evaluate` (`:399`) / `send` (`:502`) / `expireAndSend` (`:516`) / `resetState` (`:523`) / `evalApplied` (`:533`) / `stopApplied` (`:542`)。補助に `fetcher.go` (ルール読み出し)、`jitter.go`, `registry.go`, `schedule.go`, `sequence.go`, `rule_sequence_store.go`(+`_k8s.go`), `retry.go`.
- **周辺**: `state/` (状態機械)、`status/` (rule status)、`writer/` (状態書き出し)、`notifier/` (Alertmanager 互換)、`sender/`, `store/` (+ `store/provenance` で provisioning 由来かを判別)、`provisioning/` (YAML/Git からルール取り込み)、`metrics/`, `image/`, `backtesting/`, `remote/`, `rulesync/`, `dsproxyclient/`。
- **設定**: `conf/defaults.ini` に `[unified_alerting]` (1505 行〜)、`[unified_alerting.screenshots]`, `[unified_alerting.reserved_labels]`, `[unified_alerting.state_history]`, `[unified_alerting.notification_history]`, `[unified_alerting.prometheus_conversion]`, `[recording_rules]`, `[remote.alertmanager]` と広範囲。

### 3.3 認証・権限 (accesscontrol)
- **RBAC エンジン** `pkg/services/accesscontrol/` (約 100 ファイル)。主契約は `AccessControl` (`accesscontrol.go:22`) と `Service` (`:36`)。主要メソッド: `Evaluate(ctx, user, Evaluator)`, `RegisterScopeAttributeResolver(prefix, resolver)`, `WithoutResolvers()`, `InvalidateResolverCache(orgID, scope)` / `GetUserPermissions`, `GetRoleByName`, `DeclareFixedRoles`, `SyncUserRoles`, `SearchUsersPermissions`, `SaveExternalServiceRole`, `GetStaticRoles`。
- **Scope モデル**: `kind:attribute:identifier` の 3 部構成。`SplitScope` (`scope.go:15`) が "`*`" → kind="*"/attr="*"/id="*"、"`dashboards:*`" → kind/attr/id、3 分割以上は `dashboards:uid:my_dash`。`GetResourceScope` / `GetResourceScopeUID` (`:51`, `:54`) が id/uid 版を生成。
- **ロール種別** (`roles.go:15-22`): `BasicRolePrefix="basic:"`, `BasicRoleUIDPrefix="basic_"`, `FixedRolePrefix="fixed:"`, `FixedRoleUIDPrefix="fixed_"`。OSS コア固定ロールは `FixedRoleRegistrations()` (`:333`) が宣言し `DeclareFixedRoles(service)` (`:394`) で DB seed。`ValidateFixedRole` (`:424`) が命名規則を検証。
- **実装と周辺**: 実装 `pkg/services/accesscontrol/acimpl`、DB ストア `database.go`、`migrator.go` (roles/permissions マイグレーション)、`reconciler.go` (孤立 permission 後片付け)、`evaluator.go` / `checker.go` / `authorizer.go` (LegacyAccessClient: Check/Compile/BatchCheck, `authorizer.go:88/149/171`)、`api_adapter.go`, `resource_permissions.go` (リソース単位権限)、`basic_role_db_seed.go`, `fixedrolesloader.go`, `zanzana_resolver.go`。
- **将来方向 (OpenFGA/Zanzana)**: `pkg/services/authz/zanzana/` (store, server/reconciler, common, logger) と `pkg/services/accesscontrol/zanzana_merge_test.go` / `noop_iam_roles_syncer.go` / `noop_globalrole_seeder.go`。OSS では no-op。
- **authorization 層**: `pkg/services/apiserver/auth/authorizer` (K8s 風 API の認可)。`claims` 名前空間は `github.com/grafana/authlib/types`。
- **AuthN 層**: `pkg/services/authn/` (`authnimpl`, `authnserver`, `clients`, `jwt`, `grpcutils`)、`pkg/services/auth/` (`authimpl`, `idimpl`, `jwt`)、`pkg/login/social/connectors` + `socialimpl` (GitHub/GitLab/Google/AzureAD/Okta/generic OAuth)、`pkg/services/ldap/`、`pkg/services/authn/clients`。HTTP ミドルウェア `pkg/middleware/csrf`, `pkg/middleware/cookies`。
- **cookie/CSRF 緩和策** (上流ドキュメント、`docs/sources/setup-grafana/configure-security/configure-security-hardening/index.md`): `cookie_secure = true`, `cookie_samesite = strict|lax|none|disabled` (既定 lax、SSO を使うなら lax 必須)、cookie 名 prefix。§7 に後述。

### 3.4 Provisioning (GitOps / as-code)
- **2 系統が共存**:
  - 従来のファイル/YAML 処理: `pkg/services/provisioning/` — サブディレクトリ `alerting/`, `dashboards/` (dashboard version 管理・ファイル構造からのフォルダ生成)、`datasources/`, `plugins/`、共通 `utils/`, `values/`。`testdata/` に各リソースの broken/valid ケースが豊富。
  - K8s 風 API: `apps/provisioning/` (独立 Go module)。`pkg/apis/provisioning/v0alpha1` + `pkg/connection/` (`github`, `githuboauth`, `gitoauth`, `oauth`), `pkg/repository/` (`git`, `github`, `local`), `pkg/quotas`, `pkg/webhooks/` (+ `webhooks/pullrequest`)。リポジトリ同期・PR ベースの運用を前提とした設計。
  - ブリッジ: `pkg/operators/provisioning`、`pkg/registry/apis/provisioning/` (`extras`, `jobs`, `resources`, `webhooks`)。
- **スキーマ**: `conf/provisioning/` に `access-control/sample.yaml`, `alerting/sample.yaml`, `appmanifests/sample.json`, `dashboards/sample.yaml`, `datasources/sample.yaml`, `plugins/sample.yaml`、`sample/` に dashboard v1 / v1beta1 / v2alpha1 / classic / nested folder の実サンプル JSON。→ 設定駆動の正本がリポジトリ内に同梱されている。
- **起点**: `pkg/services/provisioning/provisioning.go` 相当の loader が `conf/provisioning/**/*.yaml` を監視。管理 API は `pkg/api/admin_provisioning.go` (`provisioning:reload` permission)。

### 3.5 プラグイン体系
**バックエンドプラグイン**
- 契約 `backendplugin.Plugin` (`pkg/plugins/backendplugin/ifaces.go:12-30`): `PluginID/Logger/Start/Stop/IsManaged/Exited/Decommission/IsDecommissioned/Target` + ハンドラ群 `CollectMetrics`, `CheckHealth`, `QueryData`, `QueryChunkedData`, `CallResource`, `Admission`, `Conversion`, `Stream`。後者は `backend.*Handler` (grafana-plugin-sdk-go)。
- 起動: `pkg/plugins/backendplugin/grpcplugin/grpcplugin.go` の `grpcPlugin` (`grpc_plugin.go:19`) — `hashicorp/go-plugin` でサブプロセスを起動 (`plugin.NewClient`, `:57`)、`client.NegotiatedVersion() < 2` は起動失敗 (`:89`)。状態機械は `pluginStateNotStarted/StartInit/StartSuccess/StartFail/Stopped` (`:33-38`)。
- 3 層: `grpcplugin/` (SDK v2、subprocess), `v3/` (grafana-app-sdk の `v3.Client`、`lazy.go` で遅延接続・`insecure_exchanger.go` でハンドシェイク・`clientv3_auth.go` で認証), `coreplugin/` (インプロセス)、`provider/` (factory 選択)。
- マネージャ: `pkg/plugins/manager/` — `loader/`, `pipeline/` (`bootstrap`, `discovery`, `initialization`, `termination`, `validation`), `registry/`, `sources/`, `repo/` (grafana.com catalog)、`pluginscdn/`、`filestore/`、`installer.go`, `process/`, `signature/`。`pkg/services/pluginsintegration/` に各種 adapter (clientmiddleware, plugincontext, pluginsettings, pluginstore, pluginaccesscontrol, managedplugins, marketplacelicensing, sandbox ...)。
- **署名検証**: `pkg/plugins/manager/signature/signature.go:28` `ValidateSignature` — ① 有効署名なら通す、② 親プラグインがある場合は署名を継承 (core/internal は継承しない)、③ core plugin なら素通し、④ unsigned は `authorizer.CanLoadPlugin` で明示許可がなければ拒否 (許可時は "Permitting unsigned plugin. This is not recommended" 警告)、⑤ invalid は拒否。`statickey/` に静的検証鍵、`manifest.go` にマニフェスト。

**フロントエンドプラグイン**
- 基底クラス (Apache-2.0 の `@grafana/data`): `PanelPlugin` (`packages/grafana-data/src/panel/PanelPlugin.ts:178`)、`DataSourcePlugin` (`packages/grafana-data/src/types/datasource.ts:70`, ctor が `DataSourceClass: DataSourceConstructor` を保持)。`PanelPlugin` は field config registry 生成 (`createFieldConfigRegistry`)、PanelOptionsEditorBuilder、standard field config editor 登録、visualization suggestions (`types/suggestions.ts`)、system transformations (`types/transformations.ts`)、screenshot handler (`setScreenshotImage`) を統合。
- **ロード経路**: `public/app/features/plugins/importPanelPlugin.ts:8` (promiseCache で二重読み込み防止、`meta.type` でもキャッシュ、エラーで cache 破棄) → `importer/pluginImporter.ts` (pre/post import strategy、`postImport` で `pluginExports.plugin` を取り出して `plugin.meta = meta`、失敗時は `getPanelPluginLoadError` の error panel にフォールバック) → `importer/importPluginModule.ts` → `loader/systemjs.ts` (SystemJS + AMD extras + named-register) または `loader/../sandbox/sandboxPluginLoader.ts`。
- **フロントエンド sandbox**: `public/app/features/plugins/sandbox/`。`sandboxPluginLoader.ts:36` `importPluginModuleInSandbox` は `@locker/near-membrane-dom` の `createVirtualEnvironment` を使い、near-membrane の child realm でコードを評価する。`README.md` に設計思想 (shadow realms が未実装なので near-membrane を使用、"general idea" + "Plugin Loading" + "Plugin execution" + "Components rendering and React" を説明)。`distortions.ts` (live API の歪み付与)、`documentSandbox.ts` (DOM 要素の patch・live target マーク)、`codeLoader.ts` (ソース取得、sourceMaps/CDN 前処理)、`pluginDependencies.ts`、`sandboxComponents.tsx`。有効化は `pkg/services/pluginsintegration/sandbox/sandbox.go:24` (`cfg.EnableFrontendSandboxForPlugins`)。
- **拡張ポイント (UI)**: `packages/grafana-data/src/types/app.ts:138` `addComponent` / `:150` `exposeComponent` / `addLink` 系。公開済み exposed component ID は `packages/grafana-data/src/types/pluginExtensions.ts:263` `PluginExtensionExposedComponents`: `CentralAlertHistorySceneV1`, `AddToDashboardFormV1`, `PrometheusQueryResultsV1`, `CreateAlertFromPanelV1`, `OpenQueryLibraryV1`, `NotebookViewV1`。動的ナビ拡張は `PluginExtensionPointPatterns` (`:257`) の `NavLandingPage`, `NavLandingPageCards`。フロント側フック: `public/app/features/plugins/extensions/usePluginComponent.ts`, `usePluginComponents.ts`, `usePluginLinks.ts`, `usePluginFunctions.ts`, `validateExtensionPoint.ts`, `useLoadAppPlugins.tsx`。
- **コアプラグイン**: `public/app/plugins/panel/` に 28 パネル (timeseries, table, stat, gauge, barchart, bargauge, heatmap, histogram, logs, logstable, logsdrilldown 系, news, piechart, state-timeline, status-history, trend, xychart, geomap, canvas, traces, nodeGraph, flamegraph, candlestick, debug, text, dashlist, alertlist, annolist, live)。`public/app/plugins/datasource/` に 8 個 (alertmanager, azuremonitor, cloudwatch, dashboard, grafana, grafana-testdata-datasource, graphite, mixed)。`public/app/features/plugins/built_in_plugins.ts` が webpack chunk 名付き dynamic import で遅延読み込み。

### 3.6 ダッシュボードモデルとパネル機構
- **レガシモデル**: `public/app/features/dashboard/state/DashboardModel.ts:64` `class DashboardModel implements TimeModel` (uid/title/description/tags/style + panels + annotations + templating + time + refresh)。`PanelModel.ts` — `GridPos {x,y,w,h,static}` (`:39-45`)、`notPersistedProperties` (`:47` 以降) で非永続フィールドを明示。`DashboardMigrator.ts` / `DashboardMigratorSingleVersion.ts` が version 1 段ずつの段階的移行。
- **新モデル (schema 駆動 / dashboard v2)**: `apps/dashboard/kinds/v2beta1/dashboard_spec.cue` — `DashboardSpec: {annotations, cursorSync (Off/Crosshair/Tooltip), description?, editable?, elements: [ElementReference.name]: Element, layout, links, liveNow?, preload, revision?, tags, timeSettings}` (`:3-41`)。`layout` は `GridLayoutKind | RowsLayoutKind | AutoGridLayoutKind | TabsLayoutKind` (:20) の union。可視化は `VizConfigKind`/`VizConfigSpec`、クエリは `PanelQueryKind`/`DataQueryKind`、変換は `TransformationKind`、注釈は `AnnotationQueryKind`、time は `TimeSettingsSpec`。
- CUE → コード生成: `packages/grafana-schema` (Apache-2.0) が `@grafana/schema` として TS 型を配布し、`apps/dashboard/pkg/apis/dashboard/{v0alpha1,v2,v2beta1}` が Go API、`apps/dashboard/pkg/migration/{conversion,schemaversion}` が v1→v2 の変換・移行を担う。
- **型と API の分離**: `packages/grafana-data` の `PanelModel` (interface) と `public/app/features/dashboard/state/PanelModel.ts` (実装 class) は別物。契約 (`@grafana/data`) と実装 (`public/app`) が分かれている。

## 4. 依存関係とサプライチェーン
- **Go**: `go.mod` 732 行、`go 1.27.2`。直接依存は owner アノテーション (`// @grafana/<team>`) 付き 269 件 — 依存ごとに責任チームが割り当てられている。
  - Grafana 内部系: `github.com/grafana/grafana-plugin-sdk-go v0.296.5` (プラグインプロトコル・DataFrame), `github.com/grafana/authlib` / `authlib/types`, `github.com/grafana/grafana-app-sdk`, `github.com/grafana/alerting` (alerting engine、license_finder.yaml:39-44 で "GNU Affero GPL" 登録 = repo 所有), `github.com/grafana/dskit`, `github.com/grafana/saml`, `github.com/grafana/tempo` (traceql), `github.com/grafana/dataplane`。
  - K8s/API サーバ系: `k8s.io/apiserver`, `k8s.io/kube-aggregator`, `k8s.io/apiextensions-apiserver`, `k8s.io/client-go`, `k8s.io/apimachinery`, `k8s.io/component-base` 等 (enterprise_imports.go:684-829 が import 対象の実態)。
  - 可観測性・ストレージ: `github.com/prometheus/...` (client_golang, common, alertmanager), `github.com/prometheus/prometheus/promql/parser`、`github.com/openfga/openfga`, `github.com/redis/go-redis/v9`, `github.com/m3db/prometheus_remote_client_golang/promremote`。
  - サンドボックス/プロセス: `github.com/hashicorp/go-plugin` (+`runner`), `github.com/hashicorp/go-hclog`, `github.com/hashicorp/golang-lru/v2`, `github.com/puzpuzpuz/xsync/v4`。
  - シークレット: `gocloud.projects/software/secrets` (awskms / azurekeyvault / gcpkms / hashivault), `github.com/Azure/*`, `github.com/aws/aws-sdk-go-v2/*`, `filippo.io/age`, `github.com/beevik/etree` (SAML), `github.com/go-jose/go-jose/v4`。
  - クラウド SDK: `cloud.google.com/go/{aiplatform,discoveryengine,kms,storage}`, `github.com/Azure/azure-sdk-for-go/*` (v68.0.0+incompatible)。
  - その他: `github.com/xorm.io/builder` + `pkg/util/xorm`, `gopkg.in/ini.v1` (INI パーサ), `go.opentelemetry.io/otel*`, `google.golang.org/grpc*`, `github.com/stretchr/testify`, `github.com/testcontainers/testcontainers-go`。
- **workspace**: `go.work` で 38 モジュール。ルート + `apps/` 19 + `pkg/apimachinery`, `pkg/apiserver`, `pkg/build/wire`, `pkg/codegen`, `pkg/infra/features`, `pkg/infra/metrics`, `pkg/plugins`(+`plugins/codegen`), `pkg/storage/unified/*`, `pkg/util/sqlite` 等。合計 `go.mod` ファイル 49 個 (apps/* はさらに独立 module を持つ)。
- **フロントエンド**: yarn Berry (`.yarnrc.yml`, `yarn.lock`, `.yarn/releases`)。Node 24 (`.nvmrc`, Dockerfile:19 `node:24-alpine`)。ビルドは **webpack と rspack の 2 系統** (`scripts/webpack/webpack.{prod,dev,stats}.ts`, `scripts/rspack/rspack.{boot,dev,prod,swagger,stats}.ts`)。テストは jest (`jest.config.js`, `jest.config.codeowner.js`)、e2e は Playwright (`playwright.config.ts`, `playwright.storybook.config.ts`, `e2e-playwright/`)。i18n は i18next + Crowdin (`i18next.config.ts`, `crowdin.yml`, `.github/workflows/i18n-crowdin-*.yml`)。
- **サプライチェーン管理 (上流の明示的な仕組み)**:
  - **SBOM**: `.github/workflows/sbom-on-release.yml` — リリース時に SBOM を生成し release asset として添付 (Vault OIDC 認証 `id-token: write` を使用)。
  - **脆弱性スキャン**: `.github/workflows/govulncheck.yml` (Go)、`.github/workflows/dependabot` 系、`.policy.yml` で必須化。
  - **秘密スキャン**: `.github/workflows/trufflehog.yml`, `.github/workflows/reject-gh-secrets.yml`。ランタイム側の secret scan 機能は docs に文書化 (`docs/sources/setup-grafana/configure-security/secret-scan.md`、`conf/defaults.ini` の `[secretscan]` セクション 741 行)。
  - **GitHub Actions の静的解析**: `zizmor` (`zizmor.yml`), `actionlint` (`actionlint.yml`, `actionlint.yaml`), `shellcheck` (`shellcheck.yml`)。
  - **データ/プライバシ**: `relyance.yaml` + `relyance-scan.yml`。
  - **ライセンスポリシ**: `.github/license_finder.yaml` — permit: MIT / Apache 2.0 / New BSD / Simplified BSD / MPL-2.0 / ISC。Grafana 所有 repo (例 `github.com/grafana/alerting`, `apps/*`) は個別に `:license` 登録。**deny の明示的リストは含まれていない** (permit 式)。

## 5. ビルド・リレーズ構成
- **バージョン注入**: `Makefile:21` — `BUILD_VERSION` は `package.json` の `version` から `sed` で抽出 (`-pre` を `-$(BUILD_NUMBER)` に置換、既定 `BUILD_NUMBER=local`)。`BUILD_COMMIT` は `git rev-parse HEAD`、`BUILD_BRANCH` は `git rev-parse --abbrev-ref HEAD`、`BUILD_STAMP` は `SOURCE_DATE_EPOCH` 優先 → `git log -1 --format=%ct` → `date +%s` の順。
- **ldflags** (`Makefile:25-30`): `main.version`, `main.commit`, `main.buildBranch`, `main.buildstamp`、および `ENTERPRISE_COMMIT_SHA` があれば `main.enterpriseCommit`。
- **Go ビルド** (`Makefile:41-48`): `-buildvcs=false`、`-trimpath` (dev ビルドでない限り)、race フラグ任意、`-o ./bin/$(OS)/$(ARCH)/grafana[.exe]`、対象 `./pkg/cmd/grafana`。`WIRE_TAGS = "oss"` (`:5`)。
- **DI (wire)**: `pkg/server/wire.go`, `wire_gen.go`, `wire_core.go`, `wire_subinject_oss.go`, `wire_helpers.go`。`initialize_oss.go:1` の `//go:build !enterprise && !pro` と、enterprise 側 `enterprise_wire_gen.go` が排他。generated OSS の実体は `pkg/server/bootstrap/wire` (comment `initialize_oss.go:23-32`)。
- **フロントエンドビルド**: `package.json:12` `"build"` = `NODE_OPTIONS=--max-old-space-size=8192 nx exec --verbose -- webpack --config scripts/webpack/webpack.prod.ts && yarn build:rspack`。**webpack と rspack の両方を実行**。`build:swagger` は rspack で swagger バンドル。
- **Docker**: マルチステージ (`Dockerfile`)。`alpine:3.24.2` / `ubuntu:24.04` base image 更新用、`js-builder` (node:24-alpine, `NODE_OPTIONS=--max_old_space_size=8000`、`make build-base python3` を apk add)、`go-builder` (golang:1.27.2-alpine)、最終 image は `gcr.io/distroless/static-debian13`。JS を先にビルド → Go バイナリに `public` を embed (`pkg/cmd/grafana/embed.go` 的な `//go:embed`)。
- **パッケージング**: `packaging/` (deb, rpm, msi, mac, docker, wrappers, autocomplete)。deb/rpm は nfpm 系。
- **CI/CD**: `.github/workflows/` に 96 ワークフロー。`.policy.yml` (GitHub policy bot、自動生成) が必須チェックを列挙 (actionlint, backend-code-checks, backend-unit-tests, build-go-matrix, frontend-lint, go-lint, govulncheck, pr-build-grafana, pr-e2e-tests, pr-test-integration, swagger-gen, trufflehog, shellcheck, storybook-a11y, detect-breaking-changes-levitate, pr-k8s-codegen-check, proto-breaking-changes, pr-unified-storage-compatibility, pr-mt-service-compatibility, ...)。
- **リリースフロー**: `create-release-branch.yml`, `create-release-tag.yml`, `release-build.yml`, `release-verify.yml`, `release-verify-packages.yml`, `publish-artifact.yml`, `github-release.yml`, `release-npm.yml`, `release-comms.yml`、セキュリティ系 `create-security-branch.yml` + `create-security-patch-from-security-mirror.yml`、`bump-version.yml`, `add-to-whats-new.yml`, `i18n-verify.yml`, `defaults-ini-docs-reminder.yml` (INI 設定変更時に docs 更新を要求)。
- **CHANGELOG**: ルート `CHANGELOG.md` + `.changelog-archive/CHANGELOG.08.md` 等。`changelog.yml` ワークフローで運用。

## 6. 拡張点
1. **データソースプラグイン** — `plugin.json` (id, type, backend=true/false, routes, includes) + `module.tsx` (`new DataSourcePlugin(DataSourceClass)`) + 任意で Go gRPC backend。`@grafana/data` の `DataSourceApi` を継承。`routes` は `plugins.Route` として DS proxy の allowlist と RBAC action/role に直結 (§3.1)。
2. **パネルプラグイン** — `PanelPlugin` (Apache-2.0) 継承。`setPanelOptions`, `setPanelOptionsBuilder`, `setSuggestionsSupplier` / `setSuggestionsBuilder`、`setTransformations` (system transformations)、`setFieldConfigOptions`、`setScreenshotImage`、`useFieldConfig` 等。
3. **アプリプラグイン / app platform** — `apps/*` パターン (grafana-app-sdk)。CUE で Kind を定義 (`kinds/v0alpha1|v1beta1|v2...`) → Go API (`pkg/apis/...`) + TS クライアント生成。`pkg/registry/apps/` が app 登録、`pkg/services/apiserver/appinstaller` が install する。
4. **UI 拡張ポイント** — `public/app/features/plugins/extensions/`: `usePluginComponent(s)` / `usePluginLinks` / `usePluginFunctions` / `useLoadAppPlugins`。ID は `PluginExtensionExposedComponents` と `PluginExtensionPointPatterns` (nav-landing-page は動的正規表現)。
5. **サービス側拡張 (Go)**:
   - RBAC: action/scope 登録 (`pkg/services/accesscontrol/resources_access.go` 的な宣言)、`ResourceResolver` (`RegisterScopeAttributeResolver`)、固定ロール (`DeclareFixedRoles`, `RoleRegistration`)。
   - 認証: `pkg/services/authn/clients` (authn client 追加)、`pkg/login/social/connectors` (OAuth connector 追加)、LDAP (`[auth.ldap]`)、external service accounts (`extsvcaccounts`)。
   - フック: `pkg/services/hooks` (`AddIndexDataHook` 等 — `licensing/oss.go:61` が使用例)。
6. **式 (expressions)** — サーバ側は `pkg/expr` (reduce/math/resample/threshold/hysteresis/classic conditions + SQL commands `sql_command.go`, `sql_schema.go`)、フロント側は `app/features/expressions`。ML ノードは `MLDatasourceUID` (`pkg/expr/service.go:55`)。
7. **Provisioning** — YAML (datasources/dashboards/alerting/plugins/access-control) + Git repository 接続 (`apps/provisioning/pkg/repository`)。新規 repository type 追加も拡張点。
8. **Unified storage / API** — `pkg/registry/apis/` に新規 aggregated apiserver resource を追加。`pkg/storage/unified/` に backend (sql / gokv / bleve/pgvector search) を実装。
9. **TSDB** — 組み込み DS は `pkg/tsdb/<name>/` に `QueryData` を実装する形で追加可能。ただし近年は外部プラグイン化の傾向 (`pkg/tsdb/*/standalone/` ディレクトリがその名残で、ex-azuremonitor 等が個別プラグインに切り出された痕跡)。
10. **テーマ/i18n** — `public/sass/`, `themes-generate` script、i18next extract (`packages:i18n-extract`)。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)
以下はすべて上流 repo 内のドキュメントまたは CI 設定に基づく (本節では静的解析で判明した実装詳細は §3.1/§3.5 に記載)。

- **設定 hardening** (`docs/sources/setup-grafana/configure-security/`):
  - cookie: `cookie_secure` (既定 false、HTTPS 配下のみ有効)、`cookie_samesite` (既定 `lax`、`strict` でほぼ全 CSRF を緩和、ただし OAuth/SAML では `lax` が必須)、cookie 名 prefix。
  - その他: `configure-request-security.md` (allow_embedding / strict transport 等)、`audit-grafana.md`、`export-logs.md`、`secret-scan.md`。
  - DB 暗号化: `configure-database-encryption/` — AWS KMS / Azure Key Vault / Google Cloud KMS / HashiCorp Key Vault、および HashiCorp Vault 統合 (`integrate-with-hashicorp-vault`)。`[security.encryption]` (`conf/defaults.ini:584`)。
- **プラグインの信頼モデル**: 署名検証 (private/public/internal/unsigned の区別、`allow_loading_unsigned_plugins` による明示的 opt-out が必要)、フロントエンド sandbox (opt-in、`enable_frontend_sandbox_for_plugins`)。上流 docs に加えて実装は §3.5 参照。
- **DS proxy の防御** (実装): ホスト allowlist、Elasticsearch メソッド制限、Prometheus/Loki 系メソッド制限、プラグイン route の RBAC/role 評価。§3.1 参照。(上記は実装から読んだ内容であり、docs では `configure-request-security` 等に概説。)
- **CI による継続的検査**: `govulncheck.yml` (Go 依存の既知脆弱性)、`trufflehog.yml` と `reject-gh-secrets.yml` (secret 混入防止)、`zizmor.yml` (Actions の設定ミス検出)、`relyance-scan.yml` (プライバシ)、`shellcheck.yml`, `actionlint.yml`。
- **SBOM**: リリース時に SBOM を生成し GitHub release に添付 (`sbom-on-release.yml`, `workflow_call`/`workflow_dispatch`)。Vault OIDC で認証。
- **セキュリティパッチの分離**: `create-security-branch.yml` と `create-security-patch-from-security-mirror.yml` — セキュリティ修正を private mirror → public patch として流す専用フロー。
- **脆弱性報告**: `CONTRIBUTING.md` が security policy (https://github.com/grafana/grafana/security/policy) を参照。公開 issue には書かない方針が明記。`CONTRIBUTING.md` でセキュリティ問題は "follow the security policy" とされている。
- **アクセス制御の文書化**: `docs/.../api-reference/http-api/*.md` のほぼ全エンドポイントに "If you are running Grafana Enterprise and have Fine-grained access control enabled, you need to have a permission with action ..." のコメントが swagger 注釈として入る (例 `pkg/api/ds_query.go:59`, `pkg/api/datasources.go:36`)。**OSS では RBAC は basic role ベースにフォールバック**。

## 8. LunaLabs での評価 (採否・方式・リスク・copyleft 注意)
**判定: 条件付き部分採用 (全体組み込みは非推奨)。**

### 方式 (優先順)
1. **AGPL-3.0-only 部分 (`pkg/`, `public/app/`, `apps/`) は組み込まない** — LunaLabs の成果物に含めると、その派生物は AGPL-3.0-only で配布要件に服す。特にネットワーク越し提供 (SaaS 化) する場合、**第13条** により改変版の全ユーザへ対応ソース提供義務が生じる。これは LunaLabs の製品方針と両立しない可能性が高い。
2. **Apache-2.0 の npm packages を使う** — `@grafana/data` (DataFrame/フィールド/FieldConfig), `@grafana/schema` (dashboard v2 型), `@grafana/ui`, `@grafana/runtime`, `@grafana/alerting` 等は Apache-2.0 で npm 配布。**ただし利用前に yarn.lock 走査と推移的依存のライセンス確認が必要**。特に `@grafana/sql` と `@grafana/o11y-ds-frontend` は AGPL-3.0-only なので避ける。
3. **AGPL 部分は「別プロセスの Grafana」として自己ホスト** — LunaLabs コードとは HTTP/JSON 境界で分離。AGPL 第遵守はその別プロセスの配布者側に留まり、LunaLabs 固有コードは非 AGPL を維持できる。ただし Grafana 自体を**改変して**提供する場合は改変部分のソース公開義務 (§5, §13) が生じるため、無改変利用が前提。
4. **設計参照 + クリーンルームリライト** (§9) — 最も LunaLabs の所有権・ライセンス的にクリーン。

### リスク
- **copyleft (最大リスク)**: AGPL-3.0-only は GPL 系で最も強い。法的論点は「一つのプログラム」境界。LunaLabs 独自コードに Grafana の AGPL ソースを (a) 静的リンク、(b) 同一プロセスでの動的リンク、(c) 密結合な生成物への組込、のいずれかをすると結合と見なされる可能性が高い。上記「方式」の 3 (別プロセス実行) と 4 (クリーンルーム) が安全側。
- **ライセンス文書の不整合**: `LICENSING.md` の Apache-2.0 ディレクトリ列挙は、実際の `packages/*/package.json` `license` フィールドと `LICENSE_APACHE2` 設置状況より**狭い** (`grafana-schema`, `grafana-alerting`, `grafana-api-clients`, `grafana-flamegraph`, `grafana-i18n`, `grafana-openapi`, `grafana-plugin-compat`, `grafana-test-utils` が未列挙)。逆に `grafana-sql` / `grafana-o11y-ds-frontend` は AGPL。**パッケージ個別の license はファイルと package.json で確定させること** (LICENSING.md は網羅リストではない)。
- **規模・移植コスト**: ~6,865 Go ファイル・~9,166 TS/TSX ファイル・269 直接 Go 依存 + 大規模 npm 依存。部分持ち出しでも推移的依存 (k8s.io/*, prometheus/*, dskit, grafana-plugin-sdk-go) が重く、ビルドチェーン (go 1.27.2 + Node 24 + yarn) が必要。
- **API 流動性**: dashboard v2 スキーマ化・apiserver 化・unified storage 化が進行中で、破壊的変更が多い (`.github/workflows/detect-breaking-changes-levitate.yml`, `proto-breaking-changes.yml`, `pr-unified-storage-compatibility.yml` が CI で管理)。インターフェースを触るなら version pinning + e2e 回帰が必須。
- **DS アクセス 2 系統の非対称性**: legacy HTTP proxy (`/api/datasources/proxy/uid/:uid/*`) と query service rewrite (`FlagQueryServiceRewrite`) で認可・観測・タイムアウトの実装が分岐。将来どちらに収束するか不確定。
- **プロプライエタリ依存**: `grafana-plugin-sdk-go` は AGPL 互換だが Grafana Labs 製。プロプライエタリ依存はベンダーロックインと上流追従コストを生む。
- **確認不能な点**: Enterprise repo (未 clone) の内容、Grafana Cloud 側の telemetry (`[analytics] report_stats_enabled` 既定 true)、grafana.com CDN からの catalog 取得。閉域運用なら無効化が必要。

### 推奨する採用シナリオ
- **推奨 A**: LunaLabs に可視化層が必要で、かつ OSS/クローズド混在が許容されるなら「AGPL Grafana を同一構成の別サーバとして稼働」+ LunaLabs は API 経由。改変は原則しない。
- **推奨 B**: LunaLabs の独自ダッシュボード/アラート基盤が必要なら、§9 候補をクリーンルームで実装 (Apache-2.0 パッケージは設計・型の参考として参照可、ただしコードコピーはしない)。
- **非推奨**: `pkg/`, `public/app/` の AGPL コードをそのまま vendor / fork。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)
先行実装は「仕様・設計の参考として読む、コードは書かない」。以下 8 件を主提案とする。

1. **DataFrame / フィールドモデル + field config レジストリ** — 参照: `packages/grafana-data/src/dataFrame.ts`, `src/field/` (`FieldConfigOptionsRegistry.ts`, `standardFieldConfigEditorRegistry.ts`), `src/types/fieldOverrides.ts`、`packages/grafana-data/src/utils/OptionsUIBuilders.ts`。
   中核は「名前付きフィールドの集合 + 型付き値 + メタデータ (labels/config) + override 解決」。LunaLabs の時系列/テーブル/ログ表示層の基盤としてそのまま再設計する価値が最も高い。ライセンスは Apache-2.0。
2. **dashboard v2 schema モデル (DashboardSpec / layout / element / query / transformation)** — 参照: `apps/dashboard/kinds/v2beta1/dashboard_spec.cue`, `apps/dashboard/pkg/apis/dashboard/v2beta1`、`packages/grafana-schema/src/`。
   「annotation / cursorSync / elements (名前引きマップ) / layout (Grid|Rows|AutoGrid|Tabs union) / links / liveNow / preload / tags / timeSettings」という純粋関数的な永続モデル。可視化ダッシュボードの保存形式を必要とするなら最有力。CUE 定義は設計情報そのもの。
3. **統一アラートの状態機械と条件評価** — 参照: `pkg/services/ngalert/eval/eval.go`, `pkg/services/ngalert/models/`, `pkg/services/ngalert/state/`, `pkg/services/ngalert/schedule/alert_rule.go`。
   normal/pending/alerting/recovering/nodata/error の状態遷移、no-data と stale の判定、pending 期間の保持、再評価 (jitter + sequence + retry) は汎用の可観測性部品。LunaLabs にアラート/閾値監視が必要なら候補。
4. **RBAC: scope パーサ + evaluator** — 参照: `pkg/services/accesscontrol/scope.go` (`SplitScope`, `GetResourceScope[UID]`), `evaluator.go`, `checker.go`, `checker_test.go`, `authorizer.go`。
   `kind:attribute:identifier` の scope 文字列パース (1/2/3 分割の意味論) と action→scope 照合・ワイルドカード評価は小さくて独立的。LunaLabs の権限層に直接移植可能。
5. **データソースプロキシの「ルート許可 + method 制限 + host allowlist”層** — 参照: `pkg/api/pluginproxy/ds_proxy.go:337-466` (`validateRequest`, `hasAccessToRoute`, `checkWhiteList`) と `pkg/util/proxyutil/` (`proxyutil.go`, `reverse_proxy.go`)。
   SSRF 対策として「プラグイン宣言 route の前方一致 allowlist + メソッド allowlist + DS ごとの禁止メソッド + RBAC route 評価」の合成パターン。LunaLabs が外部サービス資格情報を保持する場合は必須の参考。
6. **式エンジンのノード DAG** — 参照: `pkg/expr/nodes.go`, `graph.go`, `commands.go`, `threshold.go`, `hysteresis.go`, `service.go`, `sql_command.go`。
   "reduce / math / resample / threshold / classic conditions / SQL" をノードとして依存順に評価する DAG。hysteresis と threshold は閾値判定の汎用部品。
7. **dashboard schema migrator (version 順次アップグレード)** — 参照: `public/app/features/dashboard/state/DashboardMigrator.ts` (+ `DashboardMigratorSingleVersion.ts`, `DashboardMigratorToBackend.ts`)、`apps/dashboard/pkg/migration/schemaversion`、`apps/dashboard/pkg/migration/conversion`。
   v1 → v2beta1 への 1 段ずつの段階移行パイプラン。永続スキーマの versioned migration は LunaLabs でも必要になる。
8. **プラグインプロトコル v2/v3 のハンドシェイクと lazy 接続** — 参照: `pkg/plugins/backendplugin/grpcplugin/client_v2.go`, `v3/lazy.go`, `v3/insecure_exchanger.go`, `v3/clientv3_auth.go`, `coreplugin/core_plugin.go`。
   プロセス分離プラグインホストを作る場合の「プロトコルバージョンネゴシエーション → 遅延起動 → 認証付与」シーケンス。セキュリティ上も「ホストが最初に鍵を渡す」方式の参考になる。

## 出典 (URL・commit・ファイルパス)
- 上流 URL: https://github.com/grafana/grafana
- commit: `60136d15f0342b7c2e9b66402faed05f9d89c09c` (`refs/remotes/origin/main`, shallow clone `--depth 1`)。default branch `main`。version 13.3.0-pre。
- ライセンス: `LICENSE` (AGPL v3 全文、実読), `LICENSING.md` (1-41行、実読), `package.json:3,6`, `NOTICE.md:1-4` (Copyright 2014-2021 Grafana Labs / based on Kibana, Copyright 2012-2013 Elasticsearch BV), `.github/license_finder.yaml` (1-80行), `packages/grafana-data/LICENSE_APACHE2`, `packages/grafana-sql/LICENSE_AGPL`, `packages/grafana-o11y-ds-frontend/LICENSE_AGPL`
- バックエンド: `go.mod:1-70`, `go.work:1-40`, `Makefile:1-80` (+121,175), `Dockerfile:1-60`, `pkg/api/api.go:410-411,503`, `pkg/api/ds_query.go:36-69`, `pkg/api/dataproxy.go:53-70`, `pkg/api/pluginproxy/ds_proxy.go:55,79,117,124,199,207,337-466`, `pkg/services/datasourceproxy/datasourceproxy.go:27-80`, `pkg/services/query/query.go:36-140`, `pkg/services/query/models.go:34-48`, `pkg/expr/service.go:27-60`, `pkg/services/ngalert/eval/eval.go:1-110`, `pkg/services/ngalert/schedule/alert_rule.go:52,187-550`, `pkg/services/accesscontrol/accesscontrol.go:22-74`, `pkg/services/accesscontrol/scope.go:15-55`, `pkg/services/accesscontrol/roles.go:15-30,332-424`, `pkg/services/licensing/oss.go:1-78`, `pkg/services/licensing/models.go:1-28`, `pkg/plugins/backendplugin/ifaces.go:12-44`, `pkg/plugins/backendplugin/grpcplugin/grpc_plugin.go:19-90`, `pkg/plugins/manager/signature/signature.go:28-70`, `pkg/pluginsintegration/sandbox/sandbox.go:9-25`, `pkg/extensions/enterprise_imports.go:1-834`, `pkg/server/initialize_oss.go:1-90`, `pkg/extensions/main.go`
- フロントエンド / パッケージ: `packages/grafana-data/src/panel/PanelPlugin.ts:44-180`, `packages/grafana-data/src/types/datasource.ts:27-120`, `packages/grafana-data/src/types/app.ts:138-151`, `packages/grafana-data/src/types/pluginExtensions.ts:255-270`, `packages/grafana-runtime/src/utils/DataSourceWithBackend.ts:63-142`, `public/app/features/plugins/importPanelPlugin.ts:1-49`, `public/app/features/plugins/importer/pluginImporter.ts:1-70`, `public/app/features/plugins/loader/systemjs.ts:1-7`, `public/app/features/plugins/sandbox/sandboxPluginLoader.ts:1-70`, `public/app/features/plugins/sandbox/README.md:1-40`, `public/app/features/plugins/built_in_plugins.ts:1-50`, `public/app/features/dashboard/state/DashboardModel.ts:1-70`, `public/app/features/dashboard/state/PanelModel.ts:1-60`, `public/app/features/query/state/runRequest.ts:1-90`, `apps/dashboard/kinds/v2beta1/dashboard_spec.cue:1-41`
- 設定・ドキュメント・CI: `conf/defaults.ini` (セクション一覧、584/741/1505 等), `conf/provisioning/*`, `docs/sources/setup-grafana/configure-security/configure-security-hardening/index.md:1-60`, `CONTRIBUTING.md:1-40`, `.github/workflows/` (96 ファイル、特に `sbom-on-release.yml:1-50`, `.policy.yml:1-56`, `zizmor.yml`), `latest.json:1-5`

## 確信度 (high/medium/low) と未検証事項
**high** (ファイル実読・直接確認):
- ライセンス: LICENSE/LICENSING.md/package.json/per-package LICENSE_* の実読。SPDX ID `AGPL-3.0-only`、Apache-2.0 の範囲、`grafana-sql`/`grafana-o11y-ds-frontend` が AGPL。
- モジュール構成、ディレクトリ一覧、go 1.27.2 / Node 24 / 13.3.0-pre / HEAD commit。
- 中核コンポーネントの所在と public メソッド名・シグネチャ (§3 の file:line 参照)。
- OSS/Enterprise の分岐メカニズム (`ENTERPRISE_EXT_FILE`, build tag, `enterprise_imports.go`, `OSSLicensingService`)。
- DS proxy の防御実装 (`validateRequest`/`checkWhiteList`/`hasAccessToRoute`)。
- CI/CD の workflow 名と設計 (SBOM / govulncheck / trufflehog / zizmor / release フロー)。

**medium** (間接的・部分確認):
- AGPL-3.0-only の伝播範囲の法的解釈 (ライセンス条文は実読したが、LunaLabs の提供形態に依存する法的判断)。
- `LICENSING.md` が実態より狭いという結論 (per-package `package.json` と `LICENSE_*` ファイルから推定。意図的な可能性も残る)。
- フロントエンド sandbox の有効範囲・実効性 (README とコード構造から。実ブラウザでの検証は未実施)。
- `dataproxy` allowlist の実効性 (`DataProxyWhiteList` が host 完全一致であり IP 表現や DNS rebinding への耐性は未検証)。
- Apache-2.0 packages の推移的依存ライセンス (`yarn.lock` 未走査)。

**low** (未検証):
- 実行時性能・実測値 (ビルドも実行もしていない)。
- 各 CI workflow の実際の実行内容 (YAML 名と `.policy.yml` の記述から推定)。
- Grafana Enterprise repo の内容 (未 clone。契約・価格・配布形態は不明)。
- grafana.com の analytics テレメトリの実際の送信内容 (`[analytics]` セクションの既定値のみ)。
- `apps/logsdrilldown`・`apps/advisor` 等の各アプリ内部実装 (ディレクトリ構造のみ確認)。

**未カバー (推測で埋めていない事項)**:
- テストの実行結果、カバレッジ、lint 違反の実数。
- 各ワークフローの詳細ステップ内容。
- パネルプラグイン個別の描画実装、変数 (templating) の詳細、Explore、アノテーション、コレーション、public dashboards、レポーティング、レンダリング、スクリーンショット、ライブ (WebSocket) の内部。
- unified storage の検索 (bleve/pgvector) 実装詳細。
- Windows/macOS ネイティブアプリ (`apps/` の frontend shell ではなく packaging/mac・msi の詳細)。
- i18n の Crowdin 運用詳細。
- Grafana Assistant / LLM 系機能 (§6 未掲載、今回の重点対象外)。

## 次アクション
1. **Wave 2 候補の確定** (Supervisor 判断): LunaLabs 側要件に応じて §9 の 8 候補から 2〜3 件を選定。推奨する初期組は (1) DataFrame/フィールドモデル + (4) RBAC scope/evaluator + (3) アラート状態機械。可視化の永続形式が必要なら (2) dashboard schema、プラグインホストが必要なら (8)。
2. **法務確認**: LunaLabs の提供形態 (自己ホスト / SaaS / embedded) を確定させ、AGPL-3.0-only の適用範囲 (§13) を判断する。これがないと §8 の方式選択が確定しない。
3. **Apache-2.0 packages 採用時**: `yarn.lock` を走査し `@grafana/sql` / `@grafana/o11y-ds-frontend` が依存グラフに入っていないことを確認。加えて `LICENSING.md` の列挙漏れ (grafana-schema / grafana-alerting 等) について upstream に issue として確認することを検討。
4. **閉域運用要件の確認**: `[analytics] report_stats_enabled`、grafana.com CDN からの catalog/update check、Azure/AWS/GCP SDK の初期化を無効化できるかを実機で検証 (これは別カテゴリ B のタスクで実施すべき)。
5. **実測 (別タスク)**: 起動・DS 追加・ダッシュボード作成・アラート着火の e2e。本レポートは静的解析のみ。
6. **上流追従方針**: 13.3.0-pre は develop 系。採用を決めるなら stable tag (例 13.x 系) を pin し、dashboard v2 / apiserver / unified storage の破壊的変更を追跡する運用を決める。

