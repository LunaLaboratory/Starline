# KUB-A1 Kubernetes 解析・分析・リバースエンジニアリング・評価

- カテゴリ: A (解析・分析・リバースエンジニアリング・評価)
- 対象: kubernetes@master (v1.38.0-alpha.2 以降の master スナップショット) / https://github.com/kubernetes/kubernetes
- 実施日: 2026/10/11 (clone は 2026/10/10)
- 実行者: KUB-A1 worker (Supervisor asagiri v1 派遣のサブエージェント)
- clone: default branch=master / HEAD commit=031bf130d6f34a01456892be80ee21c343ffb7a8 (shallow clone) / clone日時=2026/10/10 09:12:42 +09:00 (.git/logs/HEAD より、`git commit` 等の git コマンドは使用せずファイル直接読取)

## 要約 (3行以内)

- Apache-2.0 の Go モノレポで、go.work + 35 個の staging モジュール (k8s.io/* として別リポジトリ publish) 構成。ルート資産は約 13,500 の Go ファイル、vendor に外部依存 201 モジュール。
- kube-apiserver のリクエストライフサイクルは「filter chain (RequestInfo→Timeout→CORS→AuditInit/PanicRecover→AuthN→Tracing→Audit→Impersonation→APF→AuthZ) → go-restful → handler (mutating admission) → generic registry → etcd3 (validating admission を tx 内で実行, OptimisticPut/GuaranteedUpdate による楽観ロック)」。
- 制御プレーンは apiserver 中心で、kubelet / scheduler / controller-manager は API クライアント。LunaLabs 初期段階での全面採用は過剰。採用するなら「パターン」の模倣 (宣言的 API + watch/informer + admission 連鎖) に留めるべき。

## 1. ライセンス (LICENSE 実読。SPDX ID を正確に)

- ルート `LICENSE` を実読。1 行目が空行の後 `Apache License / Version 2.0, January 2004` で始まる標準的な Apache License 2.0 全文 (Terms and Conditions 1-9、Appendix の boilerplate を含む)。
- **SPDX ID: `Apache-2.0`** (ファイル冒頭に `http://www.apache.org/licenses/` の明記あり)。
- `.go` ファイルはほぼ全て "Copyright <year> The Kubernetes Authors." + Apache-2.0 の短縮ヘッダを保持 (例: staging/src/k8s.io/apiserver/pkg/server/handler.go:2-14)。
- `LICENSES/` ディレクトリ (186 ファイル) に `LICENSE` (Apache-2.0 全文)、`third_party/` (cadvisor, golang, gonum, gotestsum, gimme, multiarch 等のフォーク)、`vendor/` (外部依存のライセンス評まとめ) を保持。ライセンススキャンの出力物。
- 補足: README.md に "Use of the `k8s.io/kubernetes` module or `k8s.io/kubernetes/...` packages as libraries is not supported." と明記。ライブラリ利用は staging publish された `k8s.io/*` モジュール経由が正式な利用形態 (→ セクション 2)。CNCF ホスト、ロイヤルティフリー。

## 2. モジュール構成 (staging/vendor ビルド機構を含む)

- Go モノレポ。ルート `go.mod` は `module k8s.io/kubernetes`、`go 1.27.0`、`godebug default=go1.27` (go.mod:7-11)。ルート Go ファイル数 13,521 (vendor 除く)。
- `go.work` がルート + `./staging/src/k8s.io/*` の 35 モジュールを `use` 宣言: api, apimachinery, apiserver, apiextensions-apiserver, kube-aggregator, client-go, cli-runtime, cloud-provider, cluster-bootstrap, code-generator, component-base, component-helpers, controller-manager, cri-api, cri-client, cri-streaming, csi-translation-lib, dynamic-resource-allocation, endpointslice, externaljwt, kms, ktesting, kube-aggregator, kube-controller-manager, kube-proxy, kube-scheduler, kubectl, kubelet, metrics, mount-utils, pod-security-admission, sample-*, streaming (go.work 全文)。
- したがって **staging のコードは vendor にコピーされない**。`vendor/k8s.io/` にあるのは klog / kube-openapi / gengo / utils / system-validators のみで、ビルドはワークスペース経由。`vendor/modules.txt` は外部依存 201 モジュールを列挙 (`## workspace` ヘッダ付き)。
- staging → 公開リポジトリの publish 機構: `staging/publishing/rules.yaml` が destination 名 (apimachinery 等)・branch (master / release-1.36 / release-1.37...)・source dirs・dependencies (repository/branch) を定義。CI ボットが各 `k8s.io/<dest>` リポジトリへ反映。
- vendor 同期は `hack/update-vendor.sh` (go mod vendor 実行と staging replace directives の付与。`kube::util::list_staging_repos` を利用)。
- 規模感: ルート Go 13,521 ファイル / vendor Go 4,332 ファイル。cmd/ 配下に kube-apiserver, kube-controller-manager, kube-scheduler, kubelet, kube-proxy, kubeadm, kubectl の各エントリポイントと codegen/verifier 群。

## 3. 中核コンポーネントのリバースエンジニアリング (apiserver 認証/認可/admission 鎖)

### 3.1 リクエストライフサイクル全体像

入口は `staging/src/k8s.io/apiserver/pkg/server/secure_serving.go` の TLS listener (:6443 等) → `APIServerHandler.FullHandlerChain` (handler.go:45,95) → director がパスを見て go-restful コンテナ or NonGoRestfulMux へ振り分け (handler.go:121-154)。

filter chain は `staging/src/k8s.io/apiserver/pkg/server/config.go:1036 DefaultBuildHandlerChain` が構築。**ラップ順 = 実行順の逆**なので、リクエストは外側から順に:

1. `WithAuditInit` (endpoints/filters/audit_init.go) — 監査イベント生成開始
2. `WithPanicRecovery` (genericfilters) — panic を 500 に変換
3. `WithMuxAndDiscoveryComplete` — 起動完了前は 503
4. `WithRequestReceivedTimestamp`
5. `WithRequestInfo` (endpoints/filters/requestinfo.go) — `apirequest.RequestInfoFactory` (config.go:1159) が `/api/v1/namespaces/x/pods/y/status` を {APIGroup, APIVersion, Resource, Subresource, Namespace, Name, Verb} に分解し ctx に格納。以降の全フィルタ/ハンドラがこれを参照
6. (feature gate `APIServingWithRoutine`) `WithRoutine` — 後段を別 goroutine で実行しスタックを節約
7. `WithLatencyTrackers`, `WithHTTPLogging`, (shutdown 時) `WithRetryAfter`, `WithHSTS`, `WithCacheControl`, `WithProbabilisticGoaway` / `WithWatchTerminationDuringShutdown`
8. `WithWaitGroup`, `WithRequestDeadline`, `WithTimeoutForNonLongRunningRequests` (long-running 判定で除外)
9. `WithWarningRecorder`, `WithCORS`
10. **`WithAuthentication`** (endpoints/filters/authentication.go:46)
11. `WithTracing` (認証後にトレース sampling を信頼)
12. `WithAudit` (endpoints/filters/audit.go)
13. `WithImpersonation` / `WithConstrainedImpersonation` (feature gate)
14. `WithPriorityAndFairness` (APF; `WithMaxInFlightLimit` は FlowControl 無効時のみ) (config.go:1043-1052)
15. **`WithAuthorization`** (endpoints/filters/authorization.go:51)
16. apiHandler (go-restful の各 API group が登録した route → `endpoints/handlers/*`)

(位置は全て config.go:1036-1116 の行番号に対応)

### 3.2 認証 (authentication)

- `WithAuthentication` は `authenticator.Request.AuthenticateRequest(req)` を 1 回呼ぶ (authentication.go:68)。失敗/未認証は `Unauthorized` ハンドラ (401, authentication.go:128) または failed handler。
- 成功時: `Authorization` ヘッダと front-proxy ヘッダ (`X-Remote-User/Uid/Group/Extra-` および設定されたカスタムヘッダ) を **削除** (authentication.go:90-110)。以降の下流がヘッダを信用してなりすませないようにするための多層防御。
- 匿名ユーザの HTTP/2 接続は `Connection: close` で閉じる DoS 緩和 (authentication.go:112-122。CVE-2023-44487 / CVE-2023-39325 をコードコメントで明示)。認証結果は ctx の user (authentication.go:123)。
- authenticator 連鎖の実体は `pkg/kubeapiserver/authenticator/config.go:107 Config.New` が組み立てる:
  - **front-proxy (RequestHeader)**: 設定された CA で検証した TLS クライアント証明書 + `X-Remote-*` ヘッダ (config.go:112-124)
  - **X.509 クライアント証明書**: `x509.NewDynamic` (動的 CA 差し替え対応, config.go:128-131)
  - **bearer token union** (`tokenunion.New`, config.go:206): 順に ① 静的 token file, ② service account (legacy), ③ service account issuer JWT, ④ bootstrap token, ⑤ JWT (OIDC / AuthenticationConfiguration, リロード可, config.go:257-), ⑥ webhook token authn (config.go:195-202)。token 成否キャッシュ (`tokencache.New`, config.go:208-210)
  - `union.New(authenticators...)` (config.go:238) → `AuthenticatedGroupAdder` (config.go:240) → 匿名が有効なら `union.NewFailOnError` で匿名を最後に (config.go:242-246)。authenticator が 0 個なら anonymous または無し (config.go:231-236)

### 3.3 認可 (authorization)

- `WithAuthorization` (filters/authorization.go:51) は RequestInfo から `authorizer.AttributesRecord` を作り `Authorize(ctx, attributes)` を呼ぶ。`DecisionAllow` 以外は Forbidden (403)。キャッシュは authorizer 実装側。
- kube-apiserver の authorizer 集合は `pkg/kubeapiserver/authorizer/config.go:81 Config.New` が構築: `ModeNode` / `ModeABAC` / `ModeRBAC` をファイルベースの AuthorizationConfiguration (authorization.k8s.io 型) から選択し、Webhook は `newForConfig` で組み立て (`reloadableAuthorizerResolver` が 1 分間隔のホットリロード, config.go:86-93)。
  - **Node authorizer** (config.go:103-120): node/pod/PV/VolumeAttachment/ResourceSlice 等の informer からグラフを構築 (`node.NewGraph`, `AddGraphEventHandlers`) し、kubelet  identity (nodeidentifier) と bootstrap ポリシー (`bootstrappolicy.NodeRules()`) で判定
  - **RBAC** (config.go:128-134): Role/RoleBinding/ClusterRole/ClusterRoleBinding を informer キャッシュ経由で参照
  - 各 authorizer は union で連結され、authorization webhook (staging/src/k8s.io/apiserver/plugin/pkg/authorizer/webhook/webhook.go) で外部委譲も可能

### 3.4 admission 連鎖

- chain の構築: `staging/src/k8s.io/apiserver/pkg/server/options/admission.go:128 ApplyTo` が `a.Plugins.NewFromPlugins(pluginNames, pluginsConfigProvider, initializersChain, a.Decorators)` (admission.go:174) で初期化し `c.AdmissionControl` に設定 (admission.go:179、metrics ラップ済)。plugin 初期化子は generic initializer (client/discovery/authorizer 差し込み, admission.go:158-161)。
- **実行順序**は `pkg/kubeapiserver/options/plugins.go:72 AllOrderedPlugins` が定義。NamespaceLifecycle → LimitRanger → ServiceAccount → NodeRestriction → ... → PodSecurity → ... → 末尾が `MutatingAdmissionPolicy → MutatingAdmissionWebhook → ValidatingAdmissionPolicy → ValidatingAdmissionWebhook → ResourceQuota → AlwaysDeny` (plugins.go:110-116)。既定 on/off は `DefaultOffAdmissionPlugins` (plugins.go:163-194)。
- 連鎖セマンティクス: `staging/src/k8s.io/apiserver/pkg/admission/chain.go` — `Admit` は mutating plugin を順に呼び **最初のエラーで即返却** (chain.go:31-44)、`Validate` は validating plugin を同様に実行 (chain.go:47-60)。`Handles(operation)` で対象外 operation は skip (chain.go:33-35)。
- **ハンドラ内での呼び出し位置** (create 例, `staging/src/k8s.io/apiserver/pkg/endpoints/handlers/create.go`):
  - decode/defaulting 後 `admission.NewAttributesRecord(...)` を生成 (create.go:182)
  - **mutating admission はストレージ呼び出し「前」**に実行 (create.go:200-206)。ここでオブジェクトが変更されうる
  - `rest.AdmissionToValidateObjectFunc(admit, ...)` が **validating admission をストレージ層の createValidation に包む** (create.go:188) → `pkg/registry/generic/registry/store.go:635-638` の `createValidation(ctx, obj)` として **etcd トランザククション内部**で実行される。すなわち「検証と書き込みが同一 tx」で、検証後に他者が書き換えた状況を etcd の revision 比較が担保
  - managedFields (field manager) 更新も admission 連鎖に統合 (create.go:199-200)

### 3.5 etcd 永続化

- `staging/src/k8s.io/apiserver/pkg/storage/etcd3/store.go`:
  - キー: `prepareKey` で resourcePrefix (`/{group}/{resource}` 相当) + namespace/name を連結 (store.go:84-86, 493)
  - **Create** (store.go:301): resourceVersion 未設定を検査 (store.go:314-316) → 符号化 (protobuf/JSON codec) → `TransformToStorage` (暗号化 at rest) → **`client.Kubernetes.OptimisticPut`** (store.go:344, `go.etcd.io/etcd/client/v3/kubernetes` の concurrency ヘルパ — key が存在しないことの txn compare、失敗時 `NewKeyExistsError`, store.go:352-354)。TTL オブジェクト (Event 等) は lease を付与 (store.go:328-334)
  - **GuaranteedUpdate** (store.go:490): get current state → preconditions.Check → `updateState` → etcd txn 失敗時は再 read して retry (store.go:527-542)。mod revision の compare による**楽観的並行制御** (衝突時 409 Conflict)
  - decoder は etcd の `ModRevision` を `resourceVersion` として復号 (store.go:290, 357)
  - LIST はページング (maxLimit=10000, store.go:60, 780)。watch は watcher.go + cacher (storage/cacher) の watch cache
  - apiserver は etcd の保守も自ら行う: compaction (compact.go) と lease manager (lease_manager.go, Event の TTL 用)
- 暗号化: `staging/src/k8s.io/apiserver/pkg/storage/value` の `Transformer` インタフェース (`TransformToStorage`/`TransformFromStorage`)。`authenticatedDataString` (store.go:63-77) が etcd key を AAD として使い、他キーの暗号文流用を防止。KMS v2 等の provider は `staging/src/k8s.io/kms` 側。
- API group の install: `pkg/controlplane/instance.go` が RESTStorageProvider 群 (例: admissionregistrationrest, instance.go:440) を `staging/src/k8s.io/apiserver/pkg/endpoints` の installer 経由で登録。CRD は `staging/src/k8s.io/apiextensions-apiserver/pkg/apiserver/customresource_handler.go` が同じ endpoints/admission/etcd 機構を再利用して直接 serve。集約 API は kube-aggregator (`staging/src/k8s.io/kube-aggregator/pkg/apiserver`) が APIService に応じてフォワード。apiserver プロセスの組立は `cmd/kube-apiserver/app/server.go:201` の `CreateAggregatorServer` (「aggregator comes last in the chain」コメント, server.go:200)。

### 3.6 制御プレーン全体 (概要のみ)

- **kube-apiserver**: 上記。唯一の etcd 読み書き主体。全コンポーネントのハブ。
- **kubelet** (cmd/kubelet, pkg/kubelet): node エージェント。PodSpec を watch し desired state を実現。コンテナランタイムとは CRI (gRPC) で対話 — `pkg/kubelet/kuberuntime/kuberuntime_manager.go:1723 createPodSandbox` → CRI `RunPodSandbox`。**pod ネットワーク (CNI) の直接呼び出しコードはリポジトリに無く** (pkg/kubelet/network は cluster DNS のみ存在)、sandbox 作成ごと CRI ランタイム側 (containerd/CRI-O) に委譲する現行アーキテクチャ。PLEG (pod lifecycle event generator)、eviction、cadvisor メトリクス、証明書ローテーションを内包。
- **kube-scheduler** (cmd/kube-scheduler, pkg/scheduler): framework (Filter/Score/Reserve/PreBind/...) + profiles (pkg/scheduler/profile)。unschedulable pod を watch し Binding API で割当。
- **kube-controller-manager** (cmd/kube-controller-manager/app, pkg/controller): Deployment/ReplicaSet/Node/Job/Endpoint 等の reconcile loop。起動は controllermanager.go:200 `Run`、leader election は etcd の Lease オブジェクトを使用。
- **kube-proxy** (cmd/kube-proxy, pkg/proxy): node 上の Service ルーティング (iptables/ipvs/nftables 等モード)。

## 4. 依存関係とサプライチェーン

- ルート `go.mod` (k8s.io/kubernetes, go 1.27.0) が外部依存を全面 pin。代表格: `go.etcd.io/etcd/client/v3` (etcd v3 クライアント + concurrency helper), `github.com/emicklei/go-restful/v3` (API route), `google.golang.org/grpc`, `go.opentelemetry.io/otel` (traces/metrics), `github.com/spf13/cobra` + `pflag` (CLI), `k8s.io/klog/v2` (logging), `github.com/coreos/go-oidc/v3` (OIDC), `github.com/google/cel-go` (CEL), `sigs.k8s.io/structured-merge-diff` (SSA / managedFields), `github.com/containernetworking/cni` 相当は kubelet から分離済 (→ セクション 6)。vendor/ コミットで再現性を確保 (modules.txt に外部 201 モジュール)。
- 依存ポリシー: `build/dependencies.yaml` (kubernetes-sigs/zeitgeist 形式) が外部依存の許可リスト + 参照バージョン検証。例: zeitgeist v0.5.4、CNI plugins 1.9.1、etcd バージョン等が refPaths で照合。`hack/verify-external-dependencies-version.sh` が CI で検証。
- ライセンススキャン: `LICENSES/` (186 ファイル) に third_party/vendor のライセンス評を集約。forked コード (cadvisor, go-kmsg-parser, golang, gonum, gotestsum 等) は `LICENSES/third_party/forked/` にトレース。
- publish/supply chain: staging モジュールは bot により `k8s.io/*` リポジトリへ `staging/publishing/rules.yaml` に従い publish。下流消費者はタグ付き k8s.io/* リリースを利用。artifact の公開 (GCS/レジストリ) は kubernetes/release リポジトリの責務 (build/release.sh:23-24 コメントで明示)。
- 独自 vendoring 変更点: 従来は staging → vendor/ への同期コピーがあったが、現行は `go.work` で staging を直接参照する方式 (vendor/k8s.io には klog/kube-openapi/gengo/utils/system-validators のみ)。

## 5. ビルド・リレーズ構成

- `Makefile` は `build/root/Makefile` を include する薄いラッパ (Makefile 全文 1 行)。主ターゲット: `all` / `quick-release` / `cross` / `test` / `test-integration` / `clean` (build/root/Makefile:23-28 のコメント)。
- ビルド基盤: `build/common.sh` (共通関数), `build/run.sh` (ビルドコンテナ内実行), `build/shell.sh`, `build/make-clean.sh`。クロスコンパイルは `build/build-image/cross/` と `build/lib/release.sh`。
- リリース: `build/release.sh` が `kube::build::run_build_command make cross` (全ターゲットのクロスビルド: linux/windows/darwin, amd64/arm64 等) → `make test` / `make test-integration` → `build/lib/release.sh` で tarball・node package・コンテナイメージを生成。**公開 push は行わず** kubernetes/release リポジトリが担当 (build/release.sh:21-24)。
- イメージ定義: `build/server-image/kube-apiserver/Dockerfile` 等のコンポーネント別 Dockerfile、`build/pause/` (pod infra container `pause` を C 言語ソースからビルド、linux/windows 両対応)。`build/release-images.sh`。
- 依存 pin 検証: `build/dependencies.yaml` (zeitgeist)。バージョン決定は git タグ + ldflags (`component-base/version/base.go` は git 情報が無いフォールバック値であることを base.go:19-29 が明記)。
- クラスタブートストラップ: `cmd/kubeadm` がリリース物の一部として同梱 (kubeadm init/join による自己構築)。

## 6. 拡張点 (CRI/CNI/CSI/admission webhook 等)

- **CRI (Container Runtime Interface)**: `staging/src/k8s.io/cri-api/pkg/apis/runtime/v1` に gRPC プロトコル定義。kubelet 側クライアントは `staging/src/k8s.io/cri-client/pkg/remote_runtime.go` (RemoteRuntimeService: RunPodSandbox/CreateContainer/StartContainer 等) と `remote_image.go` (RemoteImageService)。ランタイム実装 (containerd の CRI プラグイン、CRI-O) は外部。ストリーミングは `cri-streaming`、実行基盤接続は `connection_target.go`。
- **CNI**: 現行 kubelet から CNI の直接呼び出しコードは削除済 (pkg/kubelet/network は dns のみ)。Pod ネットワークは CRI の sandbox 作成時にランタイム側で構成される。CNI plugins のバージョンは build/dependencies.yaml (1.9.1) と cluster/ 配下のスクリプトで pin。
- **CSI**: `pkg/volume/csi` (csi_client.go, csi_attacher.go, csi_block.go 等) + `staging/src/k8s.io/csi-translation-lib`。in-tree volume plugin → CSI への翻訳層。attacher/provisioner 等 sidecar は out-of-tree。
- **admission webhook**: `plugin/pkg/admission/webhook/{mutating,validating}`。`admissionregistration.k8s.io` の MutatingWebhookConfiguration/ValidatingWebhookWebhook で外部 HTTPS エンドポイントを登録。実行順は末尾 (mutating → validating、ただし validating は etcd tx 内で実行、セクション 3.4)。
- **CRD**: `staging/src/k8s.io/apiextensions-apiserver` (customresource_handler.go)。structural schema・CEL 検証・conversion webhook・subresource (status/scale) をサポート、ストレージは同じ etcd 機構を共用。
- **Aggregation**: kube-aggregator (`staging/src/k8s.io/kube-aggregator/pkg/apiserver/apiserver.go`)。APIService オブジェクトに応じて `/apis/<group>/<version>` を拡張 API サーバへプロキシ。
- **Scheduler framework**: `pkg/scheduler/framework` (Filter/PreFilter/Score/Reserve/Permit/PreBind/Bind/PostBind 等の拡張点) + profiles (`pkg/scheduler/profile`)。out-of-tree scheduler も同 framework を利用可能。
- **Cloud provider**: `staging/src/k8s.io/cloud-provider` (外部 Cloud Controller Manager として実装するためのインタフェース群)。
- **KMS (encryption at rest 拡張)**: `staging/src/k8s.io/kms`。`storage/value` の Transformer provider として差し込む。
- **Feature gate**: `pkg/features/kube_features.go` + `component-base/featuregate` (versioned gates、emulation version との対応)。
- **kubectl plugin**: `staging/src/k8s.io/cli-runtime` / kubectl の plugin 探索機構 (kubectl-* を PATH から呼ぶサブコマンド拡張)。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ・CVE プロセス)

- `.github/SECURITY.md` (リポジトリ内の唯一のセキュリティポリシーファイル): サポートバージョンは Kubernetes version/skew ポリシーページ、脆弱性報告は Kubernetes Security and Disclosure Information ページへの依頼にとどまる (SECURITY.md:3-13)。**repo 内に CVE  DB や詳細な脅威モデルは存在しない**。
- `SECURITY_CONTACTS`: 連絡先は `committee-security-response` (個人名ではなく委員会)。SRC (Security Response Committee) への連絡先、Embargo Policy への同意、そして 「DO NOT REPORT SECURITY VULNERABILITIES DIRECTLY TO THESE NAMES, FOLLOW THE INSTRUCTIONS AT https://kubernetes.io/security/」 の明記 (SECURITY_CONTACTS:1-14)。プロセスは非公開で運用される。
- インシデント/CVE プロセスの実体は上記リンク先 (kubernetes.io/security, committee-security-response) にあり、repo は窓口のみ。CVE 公表は SRC が調整。
- コード内で参照される緩和策の例 (コメントで CVE 番号を明示): 未認証 HTTP/2 クライアントの DoS 緩和 (filters/authentication.go:112-122, 131-140 が CVE-2023-44487 / CVE-2023-39325 を引用、feature gate `UnauthenticatedHTTP2DOSMitigation`)。
- 防御設計の読み取り (コード事実): front-proxy ヘッダの認証成功後削除 (authentication.go:90-110)、validating admission を etcd tx 内実行 (セクション 3.4)、暗号化 at rest の AAD に etcd key を使用 (store.go:63-77)。
- 未カバー: 実際の CVE 一覧・重大度評価・ペネトレーション結果・ed 以降の脆弱性動向は本 repo 静観の範囲外。

## 8. LunaLabs での評価 (採否・方式・リスク・「初期段階では過剰か」の判断)

**判斷: 初期段階では過剰。全面採用は非推奨。** 理由と内訳:

- **コスト面**: etcd (Raft クラスタ) が必須、コントロプレーン HA、証明書ローテーション、年間 3 マイナー + パッチのアップグレード treadmill。リソースは実機 Raspberry Pi 4 (4GB) 単体では kube-apiserver + etcd + kubelet で手一杯 (※実測は未実施、構成からの推定)。
- **複雑性**: 1.3 万 Go ファイル規模。日々の運用で触る範囲 (Pod/Service/Deployment) は機能のごく一部で、残りは CRD/スケジューリング/ストレージ/ネットワークの巨大な状態機械。
- **サプライチェーン**: 依存 201 モジュール、CNCF/SRC の embargo 下で CVE 対応が前提。LunaLabs の規模では追従コストが利便性を上回る。

**推奨方式 (Wave 1)**: Kubernetes クラスタは構築せず、**パターンのみを小規模に取り込む**。

1. 宣言的 API + watch/informer パターン: `k8s.io/apimachinery` (runtime.Object, Scheme, RESTMapper) + `k8s.io/client-go` (informers, workqueue) をライブラリ利用。独自リソース型を定義し informer で reconcile する構成は「K8s を使わない K8s 風アーキテクチャ」として数百〜数千行で成立。
2. バリデーション: `github.com/google/cel-go` で structural schema + ポリシ式評価を自作 (apiextensions の真似)。
3. admission 連鎖の概念: mutating (保存前) → validating (保存と同一 tx 内) の 2 フェーズをインタフェースとして分離。
4. 宣言的ストア: resourceVersion + 楽観ロック付き KV (セクション 9-2)。

**将来の再評価条件**: 複数 node へのスケジューリング、自己修復、宣言的なネットワーク/ストレージ抽象が本当に必要になった時点 (3 者以上のサービス、または node 3 台超) で、素の Kubernetes ではなく k3s/k0s 等のディストリビューション候補を含め再比較する。**その判断も本レポートの静的解析の範囲外**なので要実測。

**リスク**: 上記方式を採った場合のリスクは、client-go/apimachinery の API 変動に巻き込まれる可能性 (ただし semver 尊重) と、K8s の概念語彙を借用しすぎて独自実装が K8s のサブセットに見えること (設計混乱)。全面採用の場合のリスクは前述の運用負荷・CVE・アップグレード。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名・小さく現実的な範囲)

※ 上流コードはコピーせず、仕様・公開ドキュメント (Kubernetes ドキュメントは CC-BY 4.0) のみから clean-room で書く前提。各行は「1 コンポーネント = 1 PR 程度」の粒度。

1. **mini-rbac** — RBAC 評価エンジン (~600-900 行, Go)
   - 範囲: Role/ClusterRole (rules: verbs × apiGroups × resources × resourceNames)、RoleBinding/ClusterRoleBinding の subject 参照、rule 集約 (union)、`RulesFor(subject, namespace)` と `Allowed(user, attr) bool`。informer キャッシュ部分は除外 (キャッシュは注入)。
   - 参照 (仕様): Kubernetes ドキュメント "RBAC Authorization"、型は `k8s.io/api/rbac/v1` (ライブラリ利用可)。
2. **mini-registry** — resourceVersion 付き楽観ロック KV ストア (~800-1,200 行, Go + SQLite or インメモリ)
   - 範囲: Create (存在しなければ put, AlreadyExists)、GuaranteedUpdate (get → 変換 → mod revision 比較で put, 衝突時 Conflict)、List (prefix + ラベル一致は後回し可)、Watch (changelog の tail)。暗号化 Transformer インタフェースは → 3 に分離。
3. **mini-cel** — CEL 部分評価器 (~500-800 行, Go)
   - 範囲: `has()`, フィールドアクセス, 比較, `&&`/`||`, 文字列関数 2-3 個程度。structural schema 検証と admission ポリシー評価だけに絞る。cel-go を叩くラッパではないクリーンルーム実装 (学習目的・依存排除が目的)。
4. **webhook-admission-dispatcher** — admission webhook 呼出 (~400-600 行, Go)
   - 範囲: AdmissionReview (v1 JSON) の組み立て、ルールマッチ (apiGroups/resources/verbs/scope)、HTTPS ポジション (timeout, failurePolicy: Fail/Ignore)、mutating パッチ (JSONPatch) 適用。chain インタフェース (MutationInterface/ValidationInterface) も同時に定義。
5. **reconciler-core** — informer 風 reconcile パターン (~400 行, Go)
   - 範囲: ListerWatcher、DeltaFIFO、Indexer、WorkQueue (rate limit + dedup)、典型的な reconcile loop の雛形。client-go の設計を clean-room で縮小再実装。

評価: 1・2 が最優先 (K8s の核心である「宣言的 API + 楽観ロック」の本質)。3-5 は学習・依存排除目的。全て静的解析のみの提案であり、実装着手前に LunaLabs 側で優先順位の確認が必要。

## 出典 (URL・commit・ファイルパス)

- commit: `031bf130d6f34a01456892be80ee21c343ffb7a8` (master, shallow clone, .git/shallow + .git/logs/HEAD)
- LICENSE (Apache License 2.0), LICENSES/ (186 files), .github/SECURITY.md, SECURITY_CONTACTS
- go.mod, go.work, vendor/modules.txt, staging/publishing/rules.yaml, hack/update-vendor.sh, hack/verify-external-dependencies-version.sh
- staging/src/k8s.io/apiserver/pkg/server/config.go:1030-1116 (DefaultBuildHandlerChain), :1159 (RequestInfoFactory)
- staging/src/k8s.io/apiserver/pkg/server/handler.go:42-154 (APIServerHandler/director)
- staging/src/k8s.io/apiserver/pkg/endpoints/filters/authentication.go:46-151, authorization.go:51, requestinfo.go, audit.go, audit_init.go
- pkg/kubeapiserver/authenticator/config.go:107-249 (authenticator 連鎖構築)
- pkg/kubeapiserver/authorizer/config.go:81-149 (authorizer 構築・RBAC/Node/ABAC/Webhook)
- pkg/kubeapiserver/options/plugins.go:72-194 (admission plugin 順序と既定)
- staging/src/k8s.io/apiserver/pkg/server/options/admission.go:128-181 (chain 初期化)
- staging/src/k8s.io/apiserver/pkg/admission/chain.go:31-70 (chain セマンティクス)
- staging/src/k8s.io/apiserver/pkg/endpoints/handlers/create.go:53-236 (mutating/validating admission 呼出配置)
- staging/src/k8s.io/apiserver/pkg/registry/generic/registry/store.go:575-640 (create/validation tx 内実行)
- staging/src/k8s.io/apiserver/pkg/storage/etcd3/store.go:79-101, 252-354, 490-542 (etcd3 create/update/txn)
- staging/src/k8s.io/apiserver/pkg/storage/value/transformer.go, lease_manager.go, compact.go, cacher/
- cmd/kube-apiserver/app/server.go:200-243 (CreateAggregatorServer と admission initializer), pkg/controlplane/instance.go:440
- pkg/kubelet/kuberuntime/kuberuntime_manager.go:1723 (CRI RunPodSandbox), pkg/kubelet/network/ (dns のみ), staging/src/k8s.io/cri-client/pkg/remote_runtime.go, staging/src/k8s.io/cri-api/pkg/apis/runtime/v1
- build/release.sh, build/root/Makefile:23-45, build/lib/release.sh, build/dependencies.yaml, build/server-image/, build/pause/
- URL: https://github.com/kubernetes/kubernetes 、https://kubernetes.io/security/ 、https://kubernetes.io/docs/setup/release/version-skew-policy/ 、https://github.com/kubernetes/committee-security-response (SECURITY.md / SECURITY_CONTACTS 記載の参照先)

## 確信度 (high/medium/low) と未検証事項

- **high**: ライセンス (Apache-2.0) と LICENSE/LICENSES 構成、clone commit/branch/clone 日時、go.work/staging 構成 (35 モジュール)、handler chain の順序と主要フィルタの file:line、RBAC/Node authorizer 構築箇所、admission chain 構築・順序・呼出位置、etcd3 Create/GuaranteedUpdate の構造、CRI 境界と CNI 委譲、ビルド/リリース構成。
- **medium**: mutating admission「保存前」/validating admission「tx 内」という解釈 (コード読取に基づくが実行トレースは未実施)、etcd txn compare の詳細 (`OptimisticPut` はライブラリ内部で CreateRevision 比較を行う既知実装)。scheduler framework の拡張点一覧 (profile.go 等は未精読、概要のみ)。
- **low**: なし (推測は混ぜていない)。判断 (セクション 8) はエンジニアリング評価であり静的解析に基づく推定。実測 (起動・負荷・CVE 有無) は未実施。
- **未カバー (明示)**: e2e/integration test 網羅、scheduler/plugin 詳細、Windows 固有パス、kubeadm の内部、ドキュメント (docs/ は最小限、kubernetes.io は外部)、CVE 実態、性能ベンチマーク、1.38 系の新機能個別 (MutatingAdmissionPolicy、PodResizeValidator 等は plugins.go の列挙で確認のみ)、controller-manager の全 controller 一覧、クラスタネットワーク (kube-proxy 全モード)、Webhook のタイムアウト/リトライ定数。

## 次アクション

1. Supervisor (asagiri) は本レポートをレビューし、セクション 8 の「全面採用せずパターン模倣」方針とセクション 9 の Wave 2 候補優先順位を LunaLabs 側で確定する。
2. Wave 2 着手時の事前確認: クリーンルームの参考資料 (Kubernetes ドキュメント CC-BY 4.0, k8s.io/api の型定義利用可否) を LunaLabs の法務/運用ポリシーと照合。
3. 追加解析が必要な場合の候補 (本タスクでは未カバー): scheduler framework 詳細、ValidatingAdmissionPolicy (CEL admission) の評価機構、etcd txn compare の実装確認、kubeadm のクラスタ構築フロー、controller-manager の leader election 実装。
4. 本レポートは静的解析のみ。実行による検証 (ビルド・起動・負荷) は別タスクとして起票すること。
