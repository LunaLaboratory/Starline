# MOB-A1 Moby 解析・分析・リバースエンジニアリング・評価

- カテゴリ: A (解析・分析・リバースエンジニアリング・評価)
- 対象: moby@master (commit `9fabd6dfbb926381278c436a866bc8d6ac222274`) / https://github.com/moby/moby
- 実施日: 2026/10/10
- 実行者: MOB-A1-worker (asagiri v1 派遣サブエージェント)
- clone: default branch `master` / HEAD `9fabd6dfbb926381278c436a866bc8d6ac222274` (`--depth 1`) / clone日時 2026/10/10 09:12 (JST, `.git/logs/HEAD`)
- 解析方式: 静的解析のみ (clone されたワークツリーの file:line 参照・読取)。ビルド・実行・上流改変は一切行っていない。

## 要約 (3行以内)

1. Moby v2 (module `github.com/moby/moby/v2`) は、`cmd/dockerd` → `daemon/server` (HTTP API) → `daemon` コア → containerd (埋め込み / 被 supervision / 外部) → shim → runc というほぼ完全な containerd 委譲型へ移行済みで、Moby 自身のコードは「Docker セマンティクスの翻訳層 + API 互換層」に縮小している。
2. ストレージは graphdriver (レガシー layer store) と containerd snapshotter の二系統が `imageStoreChoice` で選択され、既定は snapshotter 側 (`containerd-by-default`)。userns-remap とは排他。
3. ライセンスは Apache-2.0 (単一)。ただしコア機能の多くが別 repo (containerd / buildkit / profiles / swarmkit / moby-moby-api) に切り出されており、LunaLabs での「使う」判断はエコシステム全体のサプライチェーン評価を伴う。

## 1. ライセンス

- **SPDX ID: `Apache-2.0`** (根因は `LICENSE` の実読)。
  - `LICENSE` は 160 行、先頭に "Apache License / Version 2.0, January 2004 / https://www.apache.org/licenses/"、末尾に Apache-2.0 の標準付録 (APPENDIX: Copyright Licensed のテンプレート) を確認 (`LICENSE:1`, `LICENSE:160`)。
  - SHA-256 = `3F0CFDFD5C7AB8CFC8169A57384E297E60F4FE4E8D1060EC4C21C11435D89564`。
  - リポジトリ全体に `COPYING`/`LICENSE.*` 等の追加ライセンスファイルは見当たらず、ルート `LICENSE` が唯一 (root module 配下)。
- **NOTICE 実読による同梱物の明示** (`NOTICE:1-12`):
  - Docker, Copyright 2012-2017 Docker, Inc.
  - `github.com/creack/pty` (Keith Rarick) — **MIT**
  - `RackSec/srslog` (Rackspace, Go 標準 `log/syslog` 派生) — **BSD-3-Clause**
  - `golang/gddo` (The Go Authors) — **BSD-3-Clause**
  - ただし `NOTICE` の記述は 2017 年時点のままで、現状の膨大な依存 (vender ツリー、buildkit、containerd、swarmkit) を網羅しているわけではない。コンプライアンス用途では `NOTICE` 単体を根拠にしないこと。
- **module ごとの独立ライセンス**:
  - `api/go.mod` (module `github.com/moby/moby/api`)、`client/go.mod` (module `github.com/moby/moby/client`) にもそれぞれ `LICENSE` が存在 (`api/LICENSE`, `client/LICENSE` 未個別読取、root と同じ Apache-2.0 構成と推定するが未検証)。
- **実務的な含意**: Apache-2.0 は permissive で copyleft 伝播なし。NOTICE に載る MIT/BSD 許諾も伝播なし。Wave 2 (クリーンルームリライト) でもライセンスクリーナンスは容易な側。ただし「無断コピーがないこと」の証明は来歴記録で行う必要がある (上院方針の受け入れ条件と同じ)。

## 2. モジュール構成

### 2.1 Go module レイアウト

| module | 位置 | 役割 |
|---|---|---|
| `github.com/moby/moby/v2` | ルート (`go.mod`, `go 1.26.8`) | dockerd / docker-proxy を生成するエンジン本体。README 明示で「Go ライブラリとして import される用途ではない・API 安定性保証なし」(`README.md:55-56`) |
| `github.com/moby/moby/api` | `api/` | 共有 API 型。`api/templates/server`, `api/validate`, `api/pkg/{authconfig,stdcopy}` は各言語の API サーバ雛形・検証コード (`api/`, `api/go.mod`) |
| `github.com/moby/moby/client` | `client/` | Go クライアント SDK (`client/go.mod`, `client/pkg/*`) |
| `github.com/moby/moby/man` | `man/` | man ページ生成 (`man/go.mod`) |

- 旧 `github.com/docker/docker` module は非推奨 (Docker v29, 2025-11 リリース以降更新されない) (`README.md:46-47`)。Docker Engine は `docker-v29.x.x` タグで、root module からのみビルドされ `go get` 消費を禁じる (`README.md:60-62`)。
- `go.work` は存在しない (各 module 独立)。vendor ツリー (`vendor/`) あり。

### 2.2 ルート直下の主要ディレクトリ (責務)

| パス | 責務 |
|---|---|
| `cmd/dockerd/` | デーモンエントリポイント (`cmd/dockerd/main.go`, Windows リソース) |
| `cmd/docker-proxy/` | ポート公開用ユーザランドプロキシアクセラレータ (`userland-proxy`) |
| `daemon/` | デーモン本体 (中心) |
| `daemon/server/` | HTTP API サーバ・ルータ・middleware |
| `daemon/command/` | CLI フラグ・設定・起動シーケンス (dockerd の `main` 相当の実装) |
| `daemon/config/` | 設定構造体と既定値 (Linux/Windows 分割) |
| `daemon/containerd/` | containerd バックエンド経由のイメージ操作 (pull/push/save/load/tag/...) |
| `daemon/images/` | containerd イメージストア実装 (ImageService) |
| `daemon/internal/containerd/server/{embedded,supervisor}/` | 埋め込み containerd / 外部 containerd の管理 |
| `daemon/internal/libcontainerd/` | dockerd から見た containerd クライアント抽象 (remote/local) |
| `daemon/graphdriver/` | レガシー層ストレージ |
| `daemon/snapshotter/` | snapshotter からのマウントヘルパー (`mount.go`, `mount_unix.go`) |
| `daemon/libnetwork/` | ネットワーク (CNM) |
| `daemon/volume/` | ボリューム |
| `daemon/builder/` + `daemon/internal/builder-next/` | ビルド (BuildKit 統合とレガシー Dockerfile 実装) |
| `daemon/cluster/` | Swarm モード (swarmkit ベース) |
| `daemon/logger/` | ログドライバ群 |
| `daemon/pkg/` | プラグイン・OCI ヘルパ・レジストリ認証など |
| `daemon/internal/` | 内部ユーティリティ多数 (idtools, rootless, distribution, layer, mounttree, nri, otelutil, ...) |
| `extpoints/` | 外部拡張向け API ポイント (proto 定義つき) |
| `errdefs/`, `pkg/`, `internal/`, `integration/`, `integration-cli/`, `hack/`, `contrib/`, `releases/`, `project/`, `docs/` | 共通エラー型、共有ユーティリティ、テスト、ビルド/CI、パッケージング、プロジェクト運用ドキュメント |

### 2.3 規模の実測

- vendor を除く `.go` ファイル数 = **2287** (`Get-ChildItem -Recurse -Include *.go` から vendor 除外でカウント)。
- `daemon/` 直下の `.go` ファイルは 170 前後 (トップレベルのみ) で、`daemon/` サブパッケージが大半。旧 Moby の「`daemon/` に全部」構造から、containerd / buildkit / profiles / api types への外部委譲により Moby 自身のコードは縮小傾向にある (ROADMAP §1.1/§1.5 と整合)。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.1 起動シーケンス (dockerd)

1. `cmd/dockerd/main.go` → `daemon/command` パッケージ。`--containerd` アドレスの既定値は `<exec-root>/containerd/containerd.sock` (`daemon/command/daemon.go:1096`)。
2. `initContainerd` が containerd 供給モードを決定する (`daemon/command/daemon_unix.go:132-148`):
   - `daemon.json` の `features["embedded-containerd"]=true` → **埋め込み containerd**
   - `Config.ContainerdAddr != ""` → **外部 (system) containerd** をそのまま使用 (`nopWaitFunc`)
   - それ以外は supervisor で containerd プロセスを起こす。containerd バイナリが無ければ自動的に埋め込みへフォールバック (`daemon_unix.go:143-147`)
3. API サーバ構築 (`daemon/command/daemon.go:348-362`): ルータ集合生成 → gRPC サーバ生成 → BuildKit の gRPC ハンドラ登録 → 拡張の gRPC サービス公開 → `httpServer.Handler` に `apiServer.CreateMux(...)` を設定。HTTP/1・HTTP/2・h2c を有効化 (`daemon.go:341-346`)。

### 3.2 API サーバ層 (`daemon/server/`)

- `Server` は middleware 列を持つだけの薄い構造 (`daemon/server/server.go:39-47`)。
- ルーティングは `gorilla/mux`。`versionMatcher = "/v{version:[0-9.]+}"` (`server.go:22`)。`CreateMux(ctx, routers...)` が各 `router.Router` の `Routes()` を登録 (`server.go:123-`)。
- **middleware の順序と役割** (`initMiddlewares`, `daemon/command/daemon.go:875-888`):
  1. `experimental` — `--experimental` が false の実験的ルートを無効化 (`daemon/server/middleware/experimental.go`)
  2. `version` — API バージョン範囲チェック (`daemon/server/middleware/version.go`)
  3. `authorization` — 認可プラグイン (`pkg/authorization`)。
- **登録ルータ一覧** (`daemon/command/daemon.go:840-856`): checkpoint, container, image, system, volume, build, session (legacy), swarm, plugin, distribution, network, debug。`build.backend` があれば grpcrouter も (`daemon.go:858-860`)。実験的ルートは `router.ExperimentalRoute` を実装するものだけ `Enable()` (`daemon.go:862-870`)。
- API バージョン範囲: `MaxAPIVersion = "1.56"`、`MinAPIVersion = "1.24"`、既定の最小 (`defaultMinAPIVersion`) は `"1.40"` (`daemon/config/config.go:61-71`, `:386`)。1.24 未満のクライアントには JSON でなくプレーンテキストエラーを返す特別扱いあり (`daemon/server/server.go:96-104`)。
- 各ハンドラは `otelhttp` でラップされ、OTel baggage (`triggerKey=api`) を付与 (`server.go:52-62`)。
- リスナーは `daemon/listeners/`。unix ソケットは socket group (既定 `docker`) で GID 所有、`XDG_RUNTIME_DIR` 配下には sticky bit を付与 (`daemon/listeners/listeners_linux.go:26-55`)。`fd` (systemd socket activation) / `tcp` にも対応。

### 3.3 デーモンコア (`daemon/daemon.go`)

- `Daemon` 構造体 (`daemon/daemon.go:72-171` 付近) の主要フィールドから読み取れる境界:
  - `containers container.Store` / `containersReplica *container.ViewDB` / `execCommands *container.ExecStore`
  - `imageService ImageService` (containerd バックエンド実装は `daemon/containerd/service.go`)
  - `netController *libnetwork.Controller` + `netStore *boltdb.BoltDB`
  - `volumes *volumesservice.VolumesService`
  - `registryService *registry.Service`
  - `containerdClient *containerd.Client` (containerd v2 Go client・直接利用) と `containerd libcontainerdtypes.Client` (タスク/コンテナ操作用の薄い抽象)
  - `seccompProfile []byte` / `appArmorProfile *template.Template`
  - `usesSnapshotter bool` (`daemon.go:170`, `UsesSnapshotter()` at `:222-224`)
  - `PluginStore` / `pluginManager *plugin.Manager` / `extensionHost *host.Host`
  - `CDICache *cdi.Cache`、`nri *nri.NRI`
- `config()` は `atomic.Pointer[configStore]` を返すイミュータブルスナップショットで「再読み込みで原子的に入れ替わる」設計。`daemon.go:196-224` のコメントが「`context.Context` のように引き回せ」と明示しており、設定の伝達はポインタ渡し。

### 3.4 containerd 統合の 3 モード (最重要)

**(a) 埋め込み containerd** (`daemon/internal/containerd/server/embedded/`)
- `//go:build !no_embedded_containerd`。dockerd プロセス内で containerd のフル gRPC サーバを動かす (`embedded.go:3-13`)。
- 2 つのエンドポイント: exec-root 内の unix ソケット (プラグイン executor や `ctr` 用) と、in-memory pipe (dockerd 自身のクライアントがソケット syscall を避けるため) (`server.go:99`, `embedded.go:6-9`)。
- shim は別プロセスなので、dockerd 再起動後にコンテナが生存し続ける (`embedded.go:11-13`)。
- プラグインは containerd の plugin 機構 (blank import で自己登録) でロード。dockerd 向けに CRI / sandbox / streaming / transfer / NRI / restart monitor は除外された**刈り込み済みサブセット** (`server.go:20-48`)。
- ttrpc ソケットは shim からのタスクイベント受信用に**実ソケット必須** (`server.go:87-90`)。
- 有効化は `daemon.json` の `features["embedded-containerd"]` (`daemon/command/daemon_embedded_containerd.go:15-17`, `daemon_unix.go:135-136`)。起動時に "experimental embedded-containerd mode" 警告 (`daemon_embedded_containerd.go:23`)。info にも警告を出す (`daemon/info.go:258-259`)。
- ビルドタグ `no_embedded_containerd` で無効化ビルドが可能 (`daemon/command/daemon_no_embedded_containerd.go:1-13`)。

**(b) 被 supervision リモート containerd** (`daemon/internal/containerd/server/supervisor/`)
- `supervisor.Daemon` が containerd の**設定ファイル生成・プロセス起動・監視**を担う (`remote_daemon.go:35-55`)。contererd バイナリは `$PATH` の basename でもフルパスでも可 (`remote_daemon.go:45-47`)。
- 生成する設定: `containerd.toml`、pid file `containerd.pid`、state dir は `<stateDir>/daemon` (`remote_daemon.go:31-32`, `:68-79`)。Config Version = 2 (v3 は containerd v1 サポート廃止時に FIXME として残る) (`remote_daemon.go:67`)。
- タイムアウト系: 接続リトライ 3 回、health check 3s、shutdown 15s、startup 15s (`remote_daemon.go:26-30`)。
- **CRI は既定で無効**。理由として「TCP 0.0.0.0:10010 はセキュリティリスクでユーザコンテナポートと衝突しうる」と明記 (`daemon/command/daemon.go:902-909`)。
- `--cri-containerd` と `embedded-containerd` は同時指定不可 (`daemon/config/config.go:124-126`, `:745`)。

**(c) 外部 system containerd**
- `Config.ContainerdAddr` 非空ならその socktt に接続するだけ (`daemon_unix.go:138-140`)。Docker Engine のパッケージ service unit が既定 `--containerd` を渡すケースを想定 (`daemon_unix.go:134`, `daemon_windows.go:132`)。

### 3.5 dockerd → containerd → shim → runc の呼び出し層

- dockerd 側の抽象は `daemon/internal/libcontainerd/types/types.go`。`Client`/`Container`/`Task`/`Process` インターフェースが `containerd.Client` を薄く包む (`types.go:46-90`)。`Backend` コールバック (`ProcessEvent`) で exit/OOM/create/start/exec イベントを受け取る (`types.go:20-31`)。
- 実装は `daemon/internal/libcontainerd/remote/` (containerd v2 client 直接利用、`client.go:1-70` の import 参照) と `.../local/` (**Windows 専用**、containerd 無しで動かすレガシー実装) (`libcontainerd/local/local_windows.go`)。
- ラベル `com.docker/engine.bundle.path` に OCI bundle パスを載せる (`remote/client.go:42`)。
- イベントキューは `daemon/internal/libcontainerd/queue/`、runc 固有オプション変換は `.../shimopts/convert.go` (import `github.com/containerd/containerd/api/types/runc/options` at `remote/client.go:18`)。
- **runc そのものは Moby に含まれない**。`github.com/containerd/go-runc` は `// indirect` (`go.mod`)。実境界は shim (`io.containerd.runc.v2`) 越し。

### 3.6 コンテナ生成・起動 (OCI spec 変換)

- spec 組み立ては `daemon/oci_linux.go` の `coci.SpecOpts` 合成 (`daemon/oci_linux.go:33-46`)。`containerd/containerd/v2/pkg/oci` の opts を多用 (`daemon/oci_linux.go:18`)。
- 既定 capabilities は `daemon/pkg/oci/caps/defaults.go:5-20` の 14 個 (CHOWN, DAC_OVERRIDE, FSETID, FOWNER, MKNOD, NET_RAW, SETGID, SETUID, SETFCAP, SETPCAP, NET_BIND_SERVICE, SYS_CHROOT, KILL, AUDIT_WRITE)。
- seccomp / AppArmor / cgroup namespace / cdi などは `daemon/oci_linux.go`, `daemon/oci_opts.go`, `daemon/oci_windows.go` に分散。
- 注意: `daemon/container_operations_unix.go:305` に「userns-remap 時の root UID/GID を取得」コメントがあり、コンテナ起動パスも idtools 依存。

## 4. 依存関係とサプライチェーン (containerd/runc 境界)

### 4.1 直接依存のうち構造上重要なもの (`go.mod` の実読)

| 依存 | バージョン | 役割 |
|---|---|---|
| `github.com/containerd/containerd/v2` | v2.4.1 | コンテナランタイム管理 (Moby から委譲) |
| `github.com/containerd/containerd/api` | v1.12.0 | protobuf API 型 (including runc options) |
| `github.com/containerd/cgroups/v3` | v3.1.3 | cgroup 操作 |
| `github.com/containerd/plugin` | v1.1.0 | 埋め込み containerd の plugin ブートストラップ |
| `github.com/containerd/nri` | v0.12.3 | Node Resource Interface |
| `github.com/moby/buildkit` | v0.34.0 | `docker build` の実体 |
| `github.com/moby/moby/api` | v1.56.1 | 共有 API 型 |
| `github.com/moby/moby/client` | v0.6.2 | Go クライアント |
| `github.com/moby/profiles/seccomp` | v0.2.4 | **既定 seccomp プロファイル** |
| `github.com/moby/profiles/apparmor` | v0.2.2 | AppArmor プロファイル |
| `github.com/moby/swarmkit/v2` | v2.1.3-0.20260917... | Swarm mode の実体 |
| `github.com/moby/sys/{user,userns,mount,mountinfo,reexec,signal,...}` | 各種 | 分離されたユーザ/id/mount 処理 |
| `github.com/opencontainers/runtime-spec` | v1.3.0 | OCI runtime spec 型 |
| `github.com/opencontainers/image-spec` | v1.1.1 | OCI image spec 型 |
| `github.com/opencontainers/cgroups` | v0.1.0 | 旧 cgroup API (併存) |
| `github.com/opencontainers/selinux` | v1.15.1 | SELinux ラベル |
| `github.com/containerd/go-runc` | v1.2.1 (**indirect**) | runc 呼び出しラッパ (shim 側) |
| `github.com/containerd/stargz-snapshotter/estargz`, `nydus-snapshotter` | (**indirect**) | lazy pull / 代替 snapshotter |

- **seccomp / apparmor の既定プロファイルは Moby リポジトリから外部 repo へ移動済み**。旧来 `profiles/seccomp/default.json` は存在しない (`profiles/` ディレクトリは現状空)。既定プロファイルの内容を監査したい場合は `github.com/moby/profiles` を別途取得する必要がある。同様に `contrib/apparmor/template.go` は `github.com/moby/profiles/apparmor` を参照する形 (`daemon/apparmor_default.go`, `contrib/apparmor/main.go`)。
- **API 型・クライアントも外部 repo 化** (`github.com/moby/moby/api`, `.../client`)。Moby リポジトリの `api/` `client/` はテンプレート・SDK・検証コードのみ。

### 4.2 containerd 境界の整理

- **Moby が直接持つもの**: containerd に対するタスク/コンテナ/イメージ/スナップショット/リース/コンテントストアの操作。`daemon/containerd/*` (イメージ系 40+ ファイル) と `daemon/internal/libcontainerd/remote/*`。
- **Moby が委譲するもの**: 実際のプロセス生成・exec・kill・pause・統計・イベント配送。shim 経由で OCI runtime (runc) に委譲。Moby に runc 実装コードは無い。
- **Moby に残る重複の吸収**: `daemon/graphdriver/overlay2` は「レガシー layer store」用の overlay 実装であり、snapshotter 側 (`overlayfs` snapshotter) とは別物。移行期の二重実装。

### 4.3 サプライチェーン上の注意点

1. **1 回の `go build` で押し寄せる依存数**。vendor ツリーには 80 組織超 (containerd, opencontainers, aws, cloudflare, hashicorp, sigstore, in-toto, spdx, prometheus, ...) が存在。セキュリティレビュー対象は Moby 単体で閉じない。
2. **v2 移行期の並存**。`containerd/containerd/api` (v1 protobuf module) と `containerd/containerd/v2` が同時依存。設定 Version=2 但し v3 は FIXME (`supervisor/remote_daemon.go:67`)。チャネルが多く、更新追跡コストが高い。
3. **埋め込み containerd は「サブセット」**。CRI・NRI・sandbox・streaming・transfer を除外済 (`embedded/server.go:20-48`)。この刈り込みリストは vendored containerd の更新で変化しうるため、アップグレード時の差分確認が必要。
4. `NOTICE` が 2017 年以降更新されておらず、依存の帰属表示として不完全 (前述)。

## 5. ビルド・リリース構成

### 5.1 ビルド

- ルート `Dockerfile` (+ `Dockerfile.simple`, `Dockerfile.windows`) と `Makefile`。`make` はコンテナ内で `hack/make.sh` を実行する形式 (`hack/make.sh:1-25`)。
- デフォルト bundle: `binary-daemon`, `dynbinary`, `test-integration`, `test-docker-py` (`hack/make.sh:33-38`)。
- 実ビルドは `hack/make/.binary` → `go build -o $DEST/... -ldflags "$LDFLAGS..." -gcflags="$GCFLAGS" "$GO_PACKAGE"`。PIE を既定で付与 (linux/mips*, ppc64be は除外) (`hack/make/.binary:37-48`)。`DOCKER_STATIC=1` で static。クロスコンパイル対応 (linux/arm v5-v7 で CFLAGS 調整) (`hack/make/.binary:20-35`, `:70-79`)。
- **重要**: `DOCKER_GITCOMMIT` / `VERSION` / `PLATFORM_NAME` / `PRODUCT` はビルド時変数。ルートに `VERSION` ファイルは**存在しない** (要確認事項)。`dockerversion` パッケージの既定値は `"library-import"` (`dockerversion/version_lib.go:5-12`) で、ビルド時に ldflags で上書きされる。
- `DOCKER_BUILDTAGS` で `no_embedded_containerd` 等の build tag を渡せる (`docker-bake.hcl` に変数定義)。

### 5.2 ビルドオーケストレーション (docker-bake.hcl)

targets: `docker-metadata-action`, `_common`, `_platforms`, `binary`, `dynbinary`, `binary-cross`, `binary-smoketest`, `all`, `all-cross`, `test-integration-deps`, `bin-image`, `bin-image-cross`, `dind`, `dev`, `govulncheck`。変数: `DOCKER_DEBUG`, `DOCKER_STATIC`, `DOCKER_LDFLAGS`, `DOCKER_BUILDTAGS`, `DOCKER_GITCOMMIT`, `VERSION`, `PLATFORM`, `PRODUCT`, `DEFAULT_PRODUCT_LICENSE`, `PACKAGER_NAME`, `SYSTEMD`, `FIREWALLD`, `GOVULNCHECK_FORMAT`, `DESTDIR`。→ Buildx bake による多プラットフォーム同時ビルド構成。

### 5.3 CI (`.github/workflows/`)

`.ci.yml`, `.test.yml`, `.test-unit.yml`, `.vm.yml`, `.windows.yml`, `bin-image.yml`, `buildkit.yml`, `codeql.yml`, `zizmor.yml`, `windows-2022.yml`, `windows-2025.yml`, `windows-integration-flaky.yml`, `validate-pr.yml`, `validate-milestone.yml`, `merge-queue.yml`, `pr-review*.yml`, `labeler.yml`, `.dco.yml`, `.windows.yml`
- **CodeQL** (静的解析) と **zizmor** (GitHub Actions セキュリティ) と **govulncheck** (依存脆弱性) が明示的に用意されている。上流としてのセキュリティ検証の入口は、CodeQL + govulncheck + サプライチェーン (`hack/vendor.sh`, `hack/dockerfiles/govulncheck.Dockerfile`)。

### 5.4 リリース

- **Docker Engine のリリースタグは `docker-` プレフィックス** (`README.md:58-64`, 例 `docker-v29.0.0`)。`client` と `api` module は独立にタグ (`client/v1.x.x`, `api/v1.x.x`)。
- `releases/versions.yaml`: `docker.last = "29.9.0"`, `docker.next = "29.9.1"`。よって本 clone の master は Docker 29.9.0 以降・29.9.1 以降の開発先端。
- API module のリリース宣言: `api/releases/v1.52.0-beta.toml` (`previous = "v28.2.2"`, `pre_release = true`)。**API module のバージョン体系 (v1.52.0-beta) と MaxAPIVersion (1.56) は別物**であり混同しないこと。
- プロセス文書: `project/RELEASE-PROCESS.md` (9 週間サイクル、6 週開発 + 3 週フリーズ、RC は 7 週目)、`project/PATCH-RELEASES.md`, `project/PACKAGERS.md`, `project/BRANCHES-AND-TAGS.md`。
- リリース用スクリプト: `releases/scripts/sync-branch`, `releases/scripts/unmerged-tags`。

## 6. 拡張ポイント

### 6.1 Moby 内の extpoint (`extpoints/`)

| extpoint | 内容 |
|---|---|
| `extpoints/servicegrpc/v0` | 拡張が gRPC サービスを dockerd の API ソケットに公開するためのポイント (`servicegrpc.go`, `servicegrpc_test.go`) |
| `extpoints/daemonconfig/v0` | 拡張へ daemon 設定スナップショットを提供 (`daemon_config.proto` + `protogen/`) |
| `extpoints/containernamegenerator/v0` | コンテナ名生成の差し替え (`container_name_generator.proto` + `protogen/`、`wire.gen.go`) |
| `extpoints/servicenamegenerator/v0` | サービス名生成の差し替え (`protogen/`、`wire.gen.go`) |
| `extpoints/storage/kv/v0` | kv ストレージ拡張 (`storage.proto`, `README.md`) |

- 各 extpoint は **proto + wire 生成コード (`protogen/.../wire.gen.go`)** を持ち、`github.com/moby/extensions/cmd/mobyextgen` で生成 (`go.mod` の `tool (...)` ブロック)。

### 6.2 Extension ホスト (`daemon/extensions.go` + `github.com/moby/extensions`)

- `Daemon.newExtensionHost` が `github.com/moby/extensions/host` を構築 (`daemon/extensions.go:19-38`)。runtime dir は `<exec-root>/extensions`、**0o700 で作成・chmod を明示** (`daemon/extensions.go:23-26`)。
- 登録源: `builtinExtensions`、`daemon.daemonExtensions()`、`extensionDirs(&cfg)` (ディレクトリスキャン)、`clientProviders()`、`dependencyProviders()`。
- 拡張が提供できるポイントは `host.WithProviderPolicy` の `PointPolicyFunc` で**許可判定**。現状の既定実装は常時 `Allow()` (`daemon/extensions.go:31-33`) — ポリシーフックは存在するが既定は全許可。
- 拡張の gRPC サービスは `Daemon.ExposeExtensionServices(gs)` で API ソケットに publish (`daemon/command/daemon.go:357`)。
- 拡張設定プロバイダは `daemon/internal/extensionconfig.New` (`ID = "org.mobyproject.daemon.config.v0"`) (`extensionconfig/config.go:11-19`)。

### 6.3 プラグインシステム (`daemon/pkg/plugin/`)

- **plugin v2** (`daemon/pkg/plugin/v2/`) が本体 (`plugin.go`, `plugin_linux.go`, `settable.go`, `mediatype.go`)。v1 は系譜のみ。
- プラグインの起動 executor は **containerd** (`daemon/internal/plugin/executor/containerd/containerd.go`)。プラグイン自体がコンテナとして動く。
- 差し替え可能な具体種別: ネットワークドライバ (`libnetwork/drivers/remote`)、IPAM (`libnetwork/ipams/remote`)、ボリュームドライバ (`daemon/volume/drivers/{proxy,adapter,extpoint}`)、ログドライバ (`daemon/logger/plugin.go` + `daemon/logger/*`)、**認可 (authz)** (`pkg/authorization`)、レジストリ。
- `daemon/daemon.go` の `PluginStore *plugin.Store // TODO: remove` (`daemon.go:74-75` 付近) — 旧来 API 互換のために残る。

### 6.4 ネットワーク・ストレージ・ログの差し替え面

- ネットワークドライバ: `bridge`, `host`, `null`, `macvlan`, `ipvlan`, `overlay`, `windows`, `remote` (`daemon/libnetwork/drivers/`)。登録は `drvregistry.Networks.RegisterDriver` (`daemon/libnetwork/drvregistry/networks.go:62-63`)。IPAM は `defaultipam`, `null`, `remote`, `windowsipam` (`daemon/libnetwork/ipams/`)。portmapper は `nat` と `routed` (`daemon/libnetwork/portmappers/`)。
- ストレージ: レガシー側 `daemon/graphdriver/{overlay2,vfs,btrfs,zfs,fuse-overlayfs,windows}` + `register/` で OS 別登録。snapshotter 側は containerd の `io.containerd.snapshotter.v1` プラグインをイントロスペクションで列挙 (`daemon.go:1296-1322`)。
- ログドライバ: `json-file`, `local`, `journald`, `syslog`, `gelf`, `fluentd`, `awslogs`, `gcplogs`, `splunk`, `etwlogs` (Windows) (`daemon/logger/` 各ディレクトリ)。
- ランタイム差し替え: `--add-runtime` (`daemon/command/config_unix.go:26`)、`StockRuntimeName` (`daemon/config`)。
- OCI 差し替え: `--init` / `--init-path` (`config_unix.go:57-58`)。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)

### 7.1 上流の自己規定

- **README.md "Principles"**: 「*Usable security*: Moby provides secure defaults without compromising usability.」(`README.md:22`)。「セキュアな既定値を提供する」ことを明示的に掲げている。
- **SECURITY.md**: 脆弱性報告は公開 issue ではなく `security@docker.com` へ。72 時間以内に受領応答。 draft advisory によるエンバーゴ運用。**有償バグバウンティプログラムは現状なし**、氏名は秘匿可能 (`SECURITY.md:1-42`)。
- **project/PRINCIPLES.md**: 「*Usable security*」以前は `Don't do later what you can do now`、`No is temporary, Yes is forever`、`Don't merge it unless you document it`、`Don't merge it unless you test it` (`PRINCIPLES.md:11-18`)。設計判断の規範として読める。

### 7.2 コード・config から確認できる既定値 (すべて file:line で裏付け)

**seccomp**
- daemon の既定プロファイルは **`SeccompProfileDefault = "builtin"`** (`daemon/config/config.go:72-73`)。`setPlatformDefaults` で `cfg.SeccompProfile = SeccompProfileDefault` (`daemon/config/config_linux.go:150`)。
- `--seccomp-profile` で上書可、`"unconfined"` で無効化 (`daemon/command/config_unix.go:50`)。
- 適用ロジック (`daemon/seccomp_linux.go:19-57`):
  - `unconfined` → 何もしない
  - `--privileged` → カスタム指定がなければ無効 (seccomp をかけない)
  - カーネルが seccomp 非対応なら default/custom 指定時は**エラー**、無指定なら警告して unconfined にフォールバック
  - それ以外は `seccomp.GetDefaultProfile(s)` または `LoadProfile(...)`
- **プロファイル実体は `github.com/moby/profiles/seccomp` (v0.2.4)** にあり本 repo 外 (`daemon/seccomp_linux.go:12`)。

**AppArmor**
- 既定テンプレートを `daemon/apparmor_default.go` / `apparmor_profile_linux.go` が参照。実体は `github.com/moby/profiles/apparmor` (v0.2.2)。

**capabilities**
- `daemon/pkg/oci/caps/defaults.go:5-20` の 14 個を既定。`--privileged` / `--cap-add` で変更。

**その他の既定**
- `no-new-privileges` は**既定 false** (`daemon/command/config_unix.go:59`)。有効化は `--no-new-privileges` または `--security-opt no-new-privileges=true` (`daemon/daemon_unix.go:198-247`)。daemon 既定値より per-container 指定が優先 (`daemon/daemon_unix_test.go:176-201`)。
- `--iptables` / `--ip6tables` / `--ip-forward` / `--ip-masq` / `--icc` は既定 **true** (`config_unix.go:29-36`)。`--ipv6` は既定 false (`config_unix.go:35`)。
- `--userland-proxy` は既定 **true** (`daemon/config/config_linux.go:161`)。
- `--selinux-enabled` は既定 **false** (`config_unix.go:27`)。
- `--cri-containerd` は既定 **無効** (`daemon/command/daemon.go:902-909` — 過去に TCP 0.0.0.0:10010 を listen していたセキュリティ上の理由を明記)。
- userns-remap (`--userns-remap`) は既定**空文字** (無効) (`config_unix.go:44`)。`dockremap` ユーザを自動作成して remap (`daemon/daemon_unix.go:1298`)。
- unix ソケットの GID 所有: 既定 `docker` グループ、`XDG_RUNTIME_DIR` 配下は sticky bit (`daemon/listeners/listeners_linux.go:33-54`)。
- 拡張 runtime dir は 0o700 で作成・chmod (`daemon/extensions.go:23-26`)。

### 7.3 上流自身が矛盾・制約として記録している点

- **userns-remap × containerd-snapshotter の非互換**: BuildKit が壊れるため、明示的に snapshotter を有効化した状態で userns-remap を併用するとエラー。既定 (暗黙有効) の snapshotter の場合は警告付きで snapshotter を自動無効化。参照: moby#47377 (`daemon/command/daemon_linux.go:28-43`)。テストケースも存在 (`daemon_linux_test.go:99-133`)。
- **埋め込み containerd は実験モード**。起動時 warning (`daemon_embedded_containerd.go:23`) と `docker info` の warnings (`daemon/info.go:258-259`)。将来デフォルト化・オプション名変更の可能性ありと明記。
- **swarm と nftables の非互換**: `--firewall-backend=nftables` は swarm 未対応 (`daemon/config/config_linux.go:129-140`)。
- **CRI と embedded-containerd の同時指定不可** (`daemon/config/config.go:745`)。
- **設定 config Version が v2 のまま** (v3 は containerd v1 サポート廃止時まで FIXME) (`supervisor/remote_daemon.go:67`)。

### 7.4 未確認・上流文書なし

- Moby リポジトリには侵入テスト、脅威モデル、セキュリティアーキテクチャ文書に相当するものは見当たらない (唯一 `SECURITY.md` = 報告プロセス)。
- `docs/` は `docs/api/README.md`, `docs/contributing/`, `docs/static_files/`, `docs/cluster_volumes.md` のみ。セキュリティ設計文書なし。
- API 認証の既定: TLS/認証なしソケットモードが既定。上流のアクセス制御戦略は authorization plugin の差し替え点 (`pkg/authorization`) を提供するにとどまる。

## 8. LunaLabs での評価 (採否・方式・リスク・エージェント環境分離での使い方)

### 8.1 採否: **限定的採用 (一部コンポーネントのみ) / 全体は不採用**

**全体不採用の根拠**
1. **規模と結合度**: vendor を除く 2287 ファイル、80 組織超の依存。LunaLabs のエージェント用途に対し過剰。
2. **ライブラリとしての位置づけが明確に否定されている**: root module は「バイナリのみ生成・import 想定なし・API 安定性保証なし」(`README.md:55-56`)。SDK として使うなら `moby/moby/client` + `moby/moby/api` を直接使うべき。
3. **root 権限モデルの不一致**: デフォルトの dockerd は root 実行を前提。LunaLabs の「エージェントが安全に使う隔離実行環境」という要件に対して、プロセス分離・権限分離の方向が逆。

**限定的採用の候補**
| 候補 | 方式 | なぜ |
|---|---|---|
| `github.com/moby/moby/client` (v0.6.2) + `api` (v1.56.1) | 依存として追加 (Apache-2.0) | API 互換クライアントが必要になった場合に車輪の再発明を避けられる。**ただし Wave 2 のクリーンルーム方針と衝突しうる** |
| Dockerfile パーサ/ビルダ | **不採用** (buildkit v0.34.0 を直接使うべき) | Moby の `daemon/builder/dockerfile` は BuildKit へのアダプタ |

### 8.2 方式 (採用する場合)

- **推奨しない**: dockerd を丸ごと LunaLabs に組み込む。理由: root 実行、`/var/run/docker.sock` アクセス、host network 変更 (iptables/bridge) を伴う。
- **推奨する場合の方式**: dockerd を **rootless モード** (`--rootless`, RootlessKit 併用) で、**dedicated user** 下で起動し、unix ソケットの group をその user に閉じる。ただし rootless × snapshotter の非互合的制約 (§7.3) のため、rootless では snapshotter 利用時に制約を受ける可能性がある (userns-remap とは別経路だが要検証)。
- **エージェント向けには**: API ソケットを per-agent 起動 dockerd (または rootless + `--root`/`--exec-root` 分離) にして、ソケットを 0o700 所有の独立パスに置く。エージェント間はソケットを渡さない。

### 8.3 リスク

| リスク | 内容 | 軽減 |
|---|---|---|
| 特権の横展開 | dockerd ソケットアクセス ≈ host root (`/var/run/docker.sock` は等価な権限基盤) | エージェントごとに独立 dockerd、ソケット 0o700、group 分割 |
| 既定値の緩さ | seccomp は既定有効 (良い) だが `no-new-privileges` は既定 false、`--privileged` 相当の操作は API から可能 | daemon.json で `no-new-privileges: true` を既定化 |
| 実験機能の境界 | embedded containerd は実験 (`daemon/info.go:259`) | 本番用途では外部 containerd (`--containerd`) を使う |
| 二重実装 | graphdriver と snapshotter が並存、userns-remap と snapshotter が非互換 | 既定 (snapshotter) のまま運用し userns-remap は使わない |
| サプライチェーン | 1 PR で 80 組織超の依存樹が動く | govulncheck を自前 CI に組み込む (`hack/dockerfiles/govulncheck.Dockerfile`) |
| Windows | `local` containerd 実装は Windows 専用 (`libcontainerd/local/`) | Windows は別系統と認識 |

### 8.4 エージェント環境分離での使い方

LunaLabs の文脈で「エージェントがコードを実行する隔離環境」として Moby を使う場合の具体的形:

1. **per-agent rootless dockerd**: 各エージェントセッションに独立 `--root`/`--exec-root`/`--host` (unix socket) を持つ dockerd。rootlesskit 前提。これによりエージェント A のコンテナは B から見えない。
2. **コンテナ既定の硬化**: `docker run` 既定が seccomp builtin + 14 caps + `--init` 相当。LunaLabs 側では追加で `--security-opt no-new-privileges=true` と network `none` をラップ関数で強制。
3. **ボリュームの扱い**: ローカルドライバは bind mount が主流 (`daemon/volume/local/`)。エージェントの成果物ディレクトリは **read-only バインド + 書き込み用 named volume** の二段構えにすると安全。
4. **ネットワーク**: `bridge` 既定で NAT。エージェント間通信は不要なので network `none` か per-task bridge。`--icc` は既定 true なので**明示的に無効化する**か network を分ける (`config_unix.go:35`)。
5. **観測**: BuildKit ビルド・daemon 双方が OTel 出力を持つ (`daemon/internal/otelutil`, `daemon/info.go`)。既存 LunaLabs のテレメトリに流せる。

### 8.5 総評

「Docker 相当の機能が欲しい」という要求なら Moby をそのまま使うのが正解だが、それは **能力 (container exec) と 権限基盤 (root) を引き換えにする**選択。LunaLabs が求めるのが「安全なコード実行」なら、Moby の API/SDK を借用しつつ実行基盤は別设计 (もっと軽い隔離) を選ぶべき。Moby は**参照実装**として最大の価値を持つ。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)

「上流コードをレポートにコピーしない (file:line 参照と要約のみ)」を厳守。以下はクリーンルーム実装時に**どこを見るべきか**の指定であり、コピペ対象の指定ではない。

### 9.1 推奨候補 (優先度順)

| 優先度 | コンポーネント | Moby 内の実装場所 (参照のみ) | クリーンルームの切り口 | 難易度 |
|---|---|---|---|---|
| 1 | **Unix ソケット API サーバ + バージョン交渉 middleware** | `daemon/server/{server.go,middleware/*,router/*}` | HTTP ミドルウェアチェーン (experimental → version → authz) + JSON エラーマッピング (`httpstatus.FromError`)。route テーブル + `gorilla/mux` 同等の path 解決を再設計。**Moby に依存しない HTTP 層** | 低 |
| 2 | **API バージョン互換判定** | `daemon/internal/versions/` | 1.24〜1.56 の範囲判定・順序比較関数。純粋関数で小さい。テスト駆動に向く | 低 |
| 3 | **seccomp プロファイル適用 + フォールバック判定** | `daemon/seccomp_linux.go` | `unconfined` / カーネル非対応 / 既定の3分岐の**判定ロジックのみ**。プロファイル JSON 本体は `moby/profiles` を別途参照。`GetDefaultProfile(spec)` の arch 依存の吟味 | 中 |
| 4 | **ImageStore 選択 + 移行判定** | `daemon/image_store_choice.go`, `daemon.go:923-1338` | 「snapshotter / graphdriver / 旧 graphdriver から移行」の状態機械。containerd の根無しでは動かせないので、**判定部分のみ**を純関数として抽出 | 中 |
| 5 | **containerd クライアント抽象 (libcontainerd Client/Task/Process)** | `daemon/internal/libcontainerd/types/types.go` | インターフェース設計 + in-memory テストダブル。containerd の gRPC を**そのまま**使うかどうかの判断ポイント | 中 |
| 6 | **IPAM アドレス割り当て** | `daemon/libnetwork/ipams/defaultipam/` | サブネット内アドレス割り当て (allocation bitmap)。既に単体テスト多数。**DB を捨ててインメモリ実装**にすると数百分で行ける | 低〜中 |
| 7 | **ポートマッピング (iptables 生成)** | `daemon/libnetwork/drivers/bridge/internal/iptabler/` + golden テスト (`testdata/` の .golden) | golden テスト資産が上流にあるため**差分検証しやすい**。ただし iptables 規則生成はホスト依存があり、nftables 化との競合にも注意 | 中〜高 |

### 9.2 非推奨 / 避けるべき候補

- **`daemon/graphdriver/overlay2`, `vfs`, `btrfs`, `zfs`** — Linux カーネルの mount/overlayfs/quotactl 直扱い。上流自体が snapshotter 側へ移行している。移植の価値が低い。
- **`daemon/libnetwork/` 全体** — サイズが大きく host 名空間を直接操作。`bridge` ドライバだけで golden テストが60ファイル超。スコープが Wave 2 単体を超える。
- **`daemon/cluster/` (swarmkit)** — 独立 repo `moby/swarmkit/v2` であり、Moby に閉じてない。Moby 側から触るべきではない。
- **`daemon/builder/` + `daemon/internal/builder-next/`** — buildkit を直接使うか、buildkit の frontend を差し替えるべき。Moby 内はアダプタ層。
- **埋め込み containerd** — containerd そのものが必要であり Moby 固有の実装ではない (blank import + ブートストラップのみ)。

### 9.3 Wave 2 スコープ提案

- **MOB-B1 (first component)**: §9.1 の 1〜3 (API サーバ骨格 + バージョン交渉 + seccomp 判定)。純粋関数寄りでクリーンルーム/差分検証が効く。
- **MOB-B2 (second component, 追加検討)**: IPAM アドレス割り当て (インメモリ) + ポートマッピング golden 検証。
- 方針確認: ライセンスは Apache-2.0 なので copyleft 伝播の問題は**ない**。ただし「無断コピーがない」証明のため、clean-room であることを README と各ファイルヘッダに明記し、本レポートの参照一覧を来歴として保持する (TASK-BOARD.md の受け入れ条件と整合)。

## 出典 (URL・commit・ファイルパス)

### 上流 URL

- https://github.com/moby/moby (clone URL)
- https://github.com/moby/moby/releases/tag/docker-v29.0.0 (README.md:79 参照)
- security@docker.com (SECURITY.md:11)

### commit / clone

- HEAD commit: `9fabd6dfbb926381278c436a866bc8d6ac222274` (`.git/shallow`, `.git/logs/HEAD`)
- 分岐: `master` (`.git/HEAD` = `refs/heads/master`, shallow clone)
- clone: `git clone --depth 1 https://github.com/moby/moby.git` (本タスクで許可された唯一の git コマンド)
- リポジトリ管理者 user: `Nekomakura <boomer.sizable0x@icloud.com>` (`.git/logs/HEAD` の clone 記録より)

### ファイルパス (実読したもの)

ライセンス: `LICENSE` (Apache-2.0, SHA-256 `3F0CFDFD...D89564`, 160行), `NOTICE`, `SECURITY.md`
構成: `go.mod`, `api/go.mod`, `client/go.mod`, `man/go.mod`, `README.md`, `ROADMAP.md`, `AGENTS.md`, `CLAUDE.md`, `Makefile`, `Dockerfile`, `docker-bake.hcl`, `hack/make.sh`, `hack/make/.binary`, `hack/vendor.sh`
API/デーモン: `daemon/server/server.go`, `daemon/server/middleware/*.go`, `daemon/server/router/router.go`, `daemon/command/daemon.go`, `daemon/command/daemon_unix.go`, `daemon/command/daemon_linux.go`, `daemon/command/daemon_embedded_containerd.go`, `daemon/command/daemon_no_embedded_containerd.go`, `daemon/command/config_unix.go`, `daemon/listeners/listeners_linux.go`, `daemon/config/config.go`, `daemon/config/config_linux.go`, `daemon/daemon.go`
containerd 境界: `daemon/internal/containerd/server/embedded/{embedded.go,server.go,embedded_linux.go}`, `daemon/internal/containerd/server/supervisor/remote_daemon.go`, `daemon/internal/libcontainerd/types/types.go`, `daemon/internal/libcontainerd/remote/client.go`
ストレージ: `daemon/image_store_choice.go`, `daemon/daemon.go:923-1338` (image store 決定・snapshotter 初期化), `daemon/graphdriver/driver.go`, `daemon/graphdriver/register/*`, `daemon/graphdriver/overlay2/overlay.go`, `daemon/snapshotter/mount*.go`, `daemon/internal/layer/layer_store.go`
ネットワーク: `daemon/libnetwork/controller.go`, `daemon/libnetwork/drivers/`, `daemon/libnetwork/ipams/`, `daemon/libnetwork/drvregistry/`, `daemon/network.go`, `daemon/libnetwork/portmappers/`
セキュリティ: `daemon/seccomp_linux.go`, `daemon/daemon_unix.go`, `daemon/pkg/oci/caps/defaults.go`, `daemon/oci_linux.go`, `daemon/info.go`, `daemon/info_unix.go`, `daemon/internal/rootless/rootless.go`, `daemon/extensions.go`
拡張点: `extpoints/**`, `daemon/internal/plugin/executor/containerd/containerd.go`, `daemon/pkg/plugin/v2/*`, `daemon/internal/extensionconfig/config.go`
ビルド・リリース: `dockerversion/version_lib.go`, `releases/versions.yaml`, `api/releases/v1.52.0-beta.toml`, `project/RELEASE-PROCESS.md`, `project/PATCH-RELEASES.md`, `project/PRINCIPLES.md`, `.github/workflows/` (一覧)

## 確信度 (high/medium/low) と未検証事項

### high

- ライセンス = Apache-2.0 (LICENSE 実読)
- module 構成・branch・HEAD commit・clone 日時 (ファイル実読)
- MaxAPIVersion=1.56 / MinAPIVersion=1.24 / defaultMin=1.40 (`daemon/config/config.go:61-71`)
- containerd の 3 モード (embedded / supervised / external) の分岐 (`daemon/command/daemon_unix.go:132-148`, `daemon_embedded_containerd.go`)
- 既定 seccomp = "builtin" (外部 repo `moby/profiles/seccomp`)、profiles/ が空であること
- userns-remap × containerd-snapshotter 非互換 (`daemon/command/daemon_linux.go:28-43`)
- 既定 capabilities 14 個 (`daemon/pkg/oci/caps/defaults.go`)
- CI に CodeQL / zizmor / govulncheck が存在 (`.github/workflows/` 一覧)
- `docker-` プレフィックスタグ運用 (`README.md:60-64`)

### medium

- **version 識別**: `releases/versions.yaml` の `last: "29.9.0" / next: "29.9.1"` と release note `v1.52.0-beta` と MaxAPIVersion 1.56 から「post-29.9.0 の開発先端」と推定。**厳密なバージョン番号は未確定** (root に `VERSION` ファイルが無く、git tag 取得は禁止のため)。root module は version を持たない運用 (`README.md:60-62` で `docker-vX.Y.Z` タグ運用) で、これは上流の意図的な設計と思われる。
- ゴールデンテストの iptables golden が**60ファイル超存在**とカウント (`drivers/bridge/internal/iptabler/testdata/TestIptabler/` を `-Recurse` で観測)。厳密カウントは未実施。
- userns-remap と snapshotter の非互換が BuildKit 側の問題であるという記述は上 issue `moby#47377` への言及のみ (`daemon_linux.go:30`)。issue 本文は未取得。
- rootless モードと snapshotter の相互作用は明示的文書が見つからず未検証。

### low / 未カバー (推測で埋めていない)

1. **provider 構成の詳細**: `daemon.go:1330-1348` 前後の snapshotter 初期化 (`IntrospectionService().Plugins` 列挙 → driver 名決定 → `snapshotter.NewMounter`) の流れは読取済みだが、**snapshotter ごとの性能特性・要件 (overlayfs の検出条件)** は未調査 (containerd 側 repo のため深追い禁止)。
2. **runc / containerd / buildkit の内部**: 別 repo のため境界と参照のみ。`io.containerd.runc.v2` shim の起動引数、runcoptions の詳細 (`remote/client.go:18` の import) は未追跡。
3. **seccomp / apparmor のプロファイル実体**: `github.com/moby/profiles` リポジトリを未取得。既定プロファイルの syscall 許可集合は未確認。Wave 2 §9.1-3 で検討すべき。
4. **Windows 完全性**: `daemon/command/daemon_windows.go`, `daemon/oci_windows.go`, `daemon/libnetwork/drivers/windows*`, `daemon/volume/*_windows.go`, `cmd/dockerd/main_windows.go` の存在確認と軽い読取のみ。Windows 動作の詳細は未検証。
5. **Swarm mode の網羅性**: `daemon/cluster/` と vendored `swarmkit/v2` の存在確認と `daemon/network.go` の ingress 関数名の把握のみ。RAFT/Raft 相当の内部は未追跡。
6. **NRI (Node Resource Interface) との関係**: `daemon.nri *nri.NRI`, `daemon/internal/nri/` の存在は確認。利用箇所・順序は未精査。
7. **`integration/` と `integration-cli/` のテスト範囲**: ディレクトリ存在のみ。カバレッジ実測なし。
8. **脆弱性・CVE の有無**: 本 clone のコードに対する独自スキャンは未実施 (govulncheck 未実行。上流 CI に workflow があることのみ確認)。Wave 3 (MOB-S1) は自前クリーンルーム実装に対するテストを目的とするため、上流 CVE 分析は Wave 1 スコープ外 (依頼「静的解析のみ」)。
9. **`hack/dind` / `hack/dind-systemd` の内容**、`contrib/` 以下 (apparmor main.go 等) は未精査。
10. **ベンチマーク/性能**: 一切計測していない。
11. **{embedded,supervisor} の Windows 差異**: `embedded_windows.go`, `remote_daemon_windows.go` の存在確認のみ。
12. **`daemon/snapshotter/mount_unix.go` の refcount mount 機構**: ファイル名からの推測のみ。

## 次アクション

1. **[Wave 2 / MOB-B1]** §9.1 優先度1〜3 を `projects/software/oss5/projects/moby-clean/` 配下にスキャフォールド。最初に `daemon/server` の HTTP 骨格 + version middleware を clean-room 実装 (差分対象は上記 file:line 参照のみ)。
2. **[確認]** 厳密な上流バージョン文字列が必要になったら、Supervisor (asagiri v1) に判断を委ねる。`tools rpi --cmd` 等の実機接続は本タスクでは禁止なので、repo 内に `VERSION` ファイルが存在しない事実を Supervisor に伝えるか、GitHub API (read-only) での tag 取得を別途許可要請する。
3. **[Wave 3 / MOB-S1]** MOB-B1 完了後、§7.2 の既定値 (seccomp builtin, 14 caps, no-new-privileges=false) を基準に自前実装の差分テストを設計。
4. **[横展開]** MOB-A1 レポートと既存の TRV/SYF/GRP/SEM/OTL/PRO/GRA/KUB-A1 レポートの間で、共通して「root/sockt ベースの実行基盤」の扱いがテーマになっているはず。KUB-A1 (kubelet) と併せて LunaLabs の隔離戦略として横串で整理する価値がある。
5. **[未カバー解消]** `github.com/moby/profiles` (seccomp/apparmor プロファイル実体) を別 clone して `MOB-A1` 追補レポート化するか、Wave 2 で必要になった時点で取得する。
6. **[ログ記録]** 本レポートの作成事実は Supervisor (asagiri v1) 側の `projects/software/oss5/TASK-BOARD.md` 履歴・`agents/docs/cmdlog.md` 等の共有ログに記録すること。本サブエージェントは出力先ファイル以外を書くことを禁止されているため、**記録は Supervisor 側で実施する**。
7. **[REVIEW]** 本レポートは実行者 (MOB-A1-worker) と Supervisor (asagiri v1) で自己完結している。母方針 §7 に従うなら別エージェントによる REVIEW が未実施。REVIEWER 派遣を Supervisor に要請する。

## ファイル来歴 (重複防止・上書き防止の記録)

- 本ファイル (`projects/software/oss5/reports/MOB-A1-analysis.md`) は**新規作成**。作成前に glob で既存の `MOB-A1*.md` が存在しないことを確認 (`reports/` 配下は TRV/SYF/GRP/SEM/OTL/PRO/GRA/KUB/NIX-A1 のみ)。
- 分割書込で作成: (1) header〜§3、 (2) §4〜§6、 (3) §7〜§8、 (4) §9〜末尾。各段階で `## 次アクション` をアンカーに使用。
- 上流コードのコピーは**一切行っていない**。引用したのは data 値 (capabilities 名、バージョン文字列) と API/構造の file:line 参照のみ。
- git 操作: `git clone --depth 1` のみ。add/commit/push/checkout 等は一切未実行。共有ログへの書込も未実行。
