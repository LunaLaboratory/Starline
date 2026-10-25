# TRV-A1 Trivy 解析・分析・リバースエンジニアリング・評価
- カテゴリ: A
- 対象: trivy@0.75.0 / commit 7c1b1fa19f1628132a9e8377fed127682500d87d (main) / https://github.com/aquasecurity/trivy
- 実施日: 2026/10/10〜10/11
- 実行者: asagiri-subagent (TRV-A1)
- clone: branch `main`・HEAD `7c1b1fa19f1628132a9e8377fed127682500d87d`・clone日 2026/10/10 09:13 (UTC+9、`git clone --depth 1`)。`go 1.27.0`・総 Go ファイル 1634 (うちテスト 590)

## 要約 (3行以内)
- Trivy は Apache-2.0 の統合セキュリティスキャナ。`cmd/trivy` → `pkg/commands/artifact` → `pkg/scan` → `pkg/fanal` (解析) → `pkg/detector` (脆弱性判定) → `pkg/report` の流れで、image/fs/rootfs/repo/sbom/vm/k8s を共通パイプラインで処理する。
- 脆弱性 DB は OCI アーティファクト (`ghcr.io/aquasecurity/trivy-db:<SchemaVersion>` / GCR ミラー) として取得し bbolt を **ReadOnly** で開く。`pkg/db/db.go`・`pkg/policy/policy.go` (checks バンドル)・`pkg/javadb`・`pkg/oci` が取得層。
- CLI は cobra + viper のフラググループ方式 (`pkg/flag` に 20 群) で、コマンドは 17 種 + 動的 plugin コマンド。拡張点は 4 系統 (analyzer 登録 / extension フック / WASM モジュール / 外部 plugin)。

## 1. ライセンス
- ルート `LICENSE` を実読 (201 行)。先頭 2 行が `Apache License` / `Version 2.0, January 2004`、末尾に APPENDIX boilerplate (`http://www.apache.org/licenses/`)。**SPDX ID: `Apache-2.0`**。
- `NOTICE` (Trivy / Copyright 2019-2020 Aqua Security Software Ltd.) が同梱。Apache-2.0 の NOTICE 保持条件に対応。
- `goreleaser.yml:88` の nfpms `license: "Apache-2.0"` と一致。`CONTRIBUTING.md` にも Apache-2.0 の記載。
- 混在ライセンスは検出されず (プロジェクト全体で Apache-2.0)。copyleft 条項なし・permissive。
- 依存側の注意: 埋め込む IaC チェック集 `trivy-checks` と `trivy-db` は別 Repo だが同プロジェクト (Aqua Security)。`pkg/iac/rego/embed.go:14` が `checks.EmbeddedPolicyFileSystem` を参照。

## 2. モジュール構成
Go module `github.com/aquasecurity/trivy` / `go 1.27.0` (go.mod:1-3)。直接 require は 478 行・go.mod 全 490 行。Go ファイルは **1634** (テスト 590)。

### 2.1 トップレベル
| パス | Go ファイル | 役割 |
|---|---|---|
| `cmd/trivy` | 1 | `main.go` (49 行)。TRIVY_RUN_AS_PLUGIN 分岐と signal 設定のみ |
| `pkg` | 1583 | 本体。以下に集約 |
| `internal` | 18 | テストユーティリティのみ (`testutil`, `dbtest`, `cachetest`, `registrytest`, `gittest`, `hooktest`, `cryptotest`) |
| `rpc` | 5 | Twirp 生成物。`cache/`・`common/`・`scanner/` の 3 サービス |
| `magefiles` | 10 | mage ビルドタスク (`magefile.go` 14.6KB, `vex.go` 11.8KB, `spdx.go`, `helm.go` 等) |
| `integration` / `e2e` | 13 / 1 | 結合・E2E テスト |
| `misc` | 2 | 補助 |

### 2.2 pkg 配下 (Go ファイル数)
- `fanal` 278 — ファイル解析層。`analyzer/` (アナライザ登録・実行、`all/import.go` が 55 パッケージを一括 import)、`artifact/` (image/local/repo/sbom/vm)、`applier/` (レイヤマージ)、`walker/` (fs/tar/vm 巡回)、`secret/` (シークレットスキャナ、`builtin-rules.go` 40.7KB)、`handler/` (`sysfile`/`unpackaged` の 2 post-handler)、`image/`、`types/`、`vm/`
- `iac` 771 — IaC スキャン (Trivy 最大のサブツリー)。`scanners/` (ansible, azure/arm, cloudformation, dockerfile, generic, helm, kubernetes, terraform, terraformplan)、`providers/` (aws, azure, google, kubernetes, github, oracle, digitalocean, openstack, cloudstack, nifcloud, dockerfile)、`rego/` (OPA 連携・`builtins.go` が trivy-checks の独自ビルトインを init 登録)、`detection/` (ファイル種別推定)、`state/`、`adapters/`、`ignore/`、`framework/`、`rules/` (登録のみ 3 ファイル、実体は trivy-checks)
- `detector` 79 — 脆弱性判定。`ospkg/` (OS 別 driver 21 種 + supplier 3 種) と `library/` (言語エコシステム 17 種 + supplier)
- `dependency` 129 — ロックファイルパーサ (c, conda, dart, dotnet, golang, gradle, hex, java, julia, nodejs, nuget, php, python, ruby, rust, sbt, swift, frameworks, utils)
- `flag` 28 — フラグ群 (下記 3.3)
- `report` 26 — 出力形式 (table, json, sarif, template, cyclonedx, spdx, github, predicate/cosign-vuln) + `compliance/report`
- `k8s` 16 — Kubernetes クラスタスキャン (`scanner/`, `report/`, `commands/`)
- `vex` 17 / `sbom` 18 / `compliance` 13 / `licensing` 17 / `purl` 2 / `oci` 4 / `policy` 2 / `plugin` 6 / `module` 11 / `extension` 2 / `notification` 6 / `cache` 15 / `rpc` 12 / `scan` 10 / `types` 11 / `x` 28 / `result` 5 / `misconf` 4 / `fanal` 系の他
- 小規模: `attestation` 4, `crypto` 11, `downloader` 3, `fingerprint` 2, `javadb` 1, `mapfs` 4, `parallel` 3, `rekor` 2, `remote` 2, `semaphore` 1, `set` 5, `uuid` 1, `clock` 1, `version` 5, `db` 2, `vulnerability` 2, `config` 1, `digest` 1, `log` 5, `utils` 2, `scan/utils`

### 2.3 ディレクトリ関係の要点
- `pkg/fanal/analyzer/all` は `pkg/scan/local/service.go:32-33` が blank import する。**アナライザは init() 自己登録方式**で、`RegisterAnalyzer` は二重登録で `log.Fatal` (analyzer.go:98-102)。
- `pkg/detector/library/all` も supplier を init 登録 (`scan/langpkg/scan.go:18`)。
- `pkg/fanal/handler/all` も `service.go:33` が blank import。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.0 全体フロー (1 回の `trivy image` / `trivy fs`)
```
cmd/trivy/main.go:32 run()
  └─ commands.Run (pkg/commands/run.go:21)            … cobra app 構築・実行・集中エラー処理
       └─ NewApp() (pkg/commands/app.go:68)
            ├─ NewRootCommand (app.go:180)            … PersistentPreRunE で viper バインド・logger 初期化
            └─ NewImageCommand 等 17 コマンド (app.go:88-106)
                 └─ artifact.Run (pkg/commands/artifact/run.go:379)
                      ├─ NewRunner (run.go:121)      … HTTP transport・DB 初期化・VEX・WASM モジュール
                      │    ├─ initDB (run.go:325)    → operation.DownloadDB + db.Init(ReadOnly)
                      │    └─ module.NewManager + m.Register()  (WASM)
                      └─ run (run.go:422)
                           ├─ NewRunner → scanArtifact (run.go:298) → r.scan (run.go:699)
                           │    ├─ initScannerConfig (run.go:573)  … analyzer の enable/disable 決定
                           │    └─ initializeService (artifact/scanner.go:38〜) … standalone or remote
                           │         └─ scan.Service.ScanArtifact (pkg/scan/service.go:51)
                           │              ├─ artifact.Inspect (fanal/artifact/*)  … 解析・キャッシュ書込
                           │              └─ backend.Scan (local/service.go:56 or rpc/client)
                           │                   ├─ applier.ApplyLayers (fanal/applier/docker.go)
                           │                   └─ Service.ScanTarget (local/service.go:137)
                           │                        ├─ scanVulnerabilities (ospkg + langpkg driver)
                           │                        ├─ misconfsToResults / secretsToResults
                           │                        ├─ scanLicenses / CryptoAssets / CustomResources
                           │                        └─ vulnClient.FillInfo (severity・PrimaryURL 補完)
                           ├─ result.Filter (pkg/result)
                           └─ pkgReport.Write (pkg/report/writer.go:30)
                                └─ initWriter (writer.go:68) … フォーマット別 Writer
                      └─ operation.Exit (run.go:419)  … exit code 決定
```

### 3.1 スキャンパイプラインの本体 (`pkg/scan/local/service.go`)
- `Service.Scan` (service.go:56) が `applier.ApplyLayers(artifactKey, blobKeys)` でキャッシュ上の Blob を 1 つの `ArtifactDetail` にマージ。`analyzer.ErrUnknownOS` / `ErrNoPkgsDetected` は特別扱い (service.go:59-87) — OS 未知でもパッケージ情報は返し、`detail.OS.Family="none"` または repository から OS を推定する。
- `--distro` 指定時は `detail.OS` を上書きし、OS パッケージの PURL を再計算 (service.go:89-110)。
- `ScanTarget` (service.go:137) が結果の中枢。`extension.PreScan` フック → パッケージ除外 → 各スキャナ → `extension.PostScan` フック。
- `vulnClient.FillInfo` (service.go:181-184) は全結果の脆弱性に対して **共通** に severity・status・PrimaryURL・Vulnerability 詳細を補完 (後述 3.4)。
- レイヤ・OS・リポジトリ・ライセンス・暗号資産・カスタムリソースがすべて `types.Results` に集約される。

### 3.2 ファイル解析層 (`pkg/fanal`) — artifact/walker/analyzer/handler の4層
1. **Walker** (`fanal/walker/fs.go:25`): `filepath.WalkDir` で 1 ファイルずつ `WalkFunc(filePath, info, opener)` を呼ぶ。`SkipFiles`/`SkipDirs` は `BuildSkipPaths` (fs.go:99) が **絶対パス・ルート相対・CWD 相対の 3 記法** をルート相対に正規化する。権限エラーは `onError` (fs.go:80) が握りつぶす。
2. **AnalyzerGroup** (`fanal/analyzer/analyzer.go:396`): `NewAnalyzerGroup(opts)` が `--file-patterns` (`fileType:regex` 形式) を解析し (analyzer.go:407-421)、登録済み全アナライザのうち group 一致・disabled でないものを `Initializer.Init(opts)` して保持する。
3. **AnalyzeFile** (analyzer.go:474): ファイルごとに全アナライザの `Required(path, info)` または filePattern マッチを判定し、該当アナライザを `eg.Go` + `semaphore` (`limit.Acquire`, analyzer.go:500) で**並列実行**。結果は `result.Merge` (analyzer.go:279、Mutex 保護) で集約。
   - エラー分類 (analyzer.go:518-533): `fos.AnalyzeOSError` は無視、`context.DeadlineExceeded` は中断、`types.UserError` (例: リモート 429) は**スキャン全体を中断**、その他は debug ログのみ。
4. **PostAnalyze** (analyzer.go:561): post-analyzer 用に `CompositeFS` (fs.go:18) へ必要ファイルを仮想 FS として集約し、`SystemInstalledFiles` とSBOM 由来ファイルを `Filter` で除外してから実行。detection priority が `comprehensive` の場合は除外しない (analyzer.go:570-574)。
   - `StaticPaths` (analyzer.go:612): 全有効アナライザが `StaticPathAnalyzer` を実装していれば**全 FS 巡回をスキップ**して静的パスのみ解析 (`artifact/local/fs.go:217`)。
5. **PostHandler** (`fanal/handler/handler.go:22`): `Type()/Version()/Handle()/Priority()`。優先度降順に実行 (`sysfile` = システムファイル除外、`unpackaged` = 未パッケージファイル検出)。**`Version()` がキャッシュキーに載る**ため後方互義でない変更はキャッシュ無効化になる。
6. **Artifact.Inspect** (`fanal/artifact/local/fs.go:169`): キャッシュキー計算 → キャッシュ hit ならそれで返す → さもなければ解析 → `blobInfo` を `cache.PutBlob`。git repo と判定され clean ならコミットハッシュをキャッシュキーに使い、dirty ならランダムキー (fs.go:84-96)。

### 3.3 脆弱性検出 (vuln / library) — driver の二層解決
**OS パッケージ** (`pkg/scan/ospkg/scan.go:29` → `pkg/detector/ospkg/detect.go:108`):
- `driver` テーブルが `ftypes.OSType` → `driver.Driver` の 21 エントリ (detect.go:47-70: alpine, alma, amazon, azure, bottlerocket, cbl-mariner, debian, ubuntu, redhat, centos, rocky, oracle, opensuse 系, photon, wolfi, chainguard, echo, minimos, coreos)。
- **supplier 3 種が OS driver より優先** (detect.go:74-78: `rapidfort`, `rootio`, `seal`)。`resolve` (detect.go:155) は supplier を先に試し、未一致なら OS 別 driver にフォールバック。未知 OS は `ErrUnsupportedOS` を返し、呼び元 (`local/service.go:206`) は無視して他スキャナ結果を継続。
- `Detect` (detect.go:128) が EOSL 判定 (`IsSupportedVersion`) と `gpg-pubkey` 除外 (detect.go:135)・サードパーティ repo パッケージの既定 drop (`driver.DropThirdPartyPackages`, detect.go:142) を行う。driver が `driver.PackageFilter` を実装する場合はその `FilterPackages` を使う。
- `WithDriver` / `WithSupplier` (detect.go:92, 101) は**ライブラリ利用者向けの公開拡張点** (Trivy 本体は未使用)。

**言語パッケージ** (`pkg/scan/langpkg/scan.go:42` → `pkg/detector/library/detect.go:14`):
- `NewDriver(libType)` (driver.go:25) が 40 超の `ftypes.LangType` を 17 エコシステム + comparer にマップ (rubygems, cargo, composer, go, maven, npm, nuget, pip, pub, erlang, conan, swift, cocoapods, bitnami, kubernetes, julia)。Conda は SBOM 専用で脆弱性対象外 (driver.go:76)。
- バケット接頭辞方式: `d.dbc.GetAdvisories("<eco>::", name)` (driver.go:165)。eco が `pip` なら `pip::` バケット。新データソース追加はバケット追加で済む (driver.go:111-114 のコメント)。
- `comparer.IsVulnerable(pkgVer, adv)` で判定。comparer はエコシステム別 (pep440, npm, maven, rubygems, bitnami, generic)。
- supplier (例 Seal Security) は `lookupSupplier` (supplier.go:78) で `Matched`/`Candidate`/`NoMatch` の 3 値を返し、`Candidate` の場合はサプライヤバケットに実体があるときだけ採用し、なければ既定バケットへフォールバック (driver.go:153-170)。`RegisterSupplier`/`DeregisterSupplier` (supplier.go:62, 69) が公開登録 API。
- `createFixedVersions` (driver.go:172) は `PatchedVersions` が空なら `VulnerableVersions` の `<x` から推定。

### 3.4 脆弱性 DB・severity・URL (`pkg/vulnerability/vulnerability.go`)
- `FillInfo` (vulnerability.go:64): 全脆弱性に status (`FixedVersion` があれば `fixed`) を設定し、`c.dbc.GetVulnerability(vulnID)` で詳細を取得。CVE rejected 等で取れない場合は severity を `UNKNOWN` にフォールバック (vulnerability.go:79-85)。
- severity 選択 (vulnerability.go:129-174): `--severity-sources` (既定 `auto`) を順に引き、`auto` の場合は dataSource → (GHSA- なら GHSA) → NVD → 他 vendor severity の順でフォールバック。他 vendor severity に落ちた場合は**警告を 1 回だけ**出す (`onceWarn`, vulnerability.go:48)。
- パッケージ固有 severity (例 Debian の mongodb/pcre3 差) は `vulns[i].SeveritySource != ""` で保持 (vulnerability.go:103-113)。
- `PrimaryURL` (vulnerability.go:176): ID プレフィックス (CVE-/RUSTSEC-/GHSA-/TEMP-) で決定し、残りは dataSource 別の URL  prefix リストから参照を選択。

### 3.5 設定ミス (misconfig) とシークレットの検出フロー
**misconfig** (`pkg/misconf/scanner.go`):
- `ScannerOption` (scanner.go:58) に policy パス・namespace・data パス・Helm/Terraform/Ansible 固有オプション・`RegoScanner` が入る。
- `NewScanner(t, opt)` (scanner.go:106) が `detection.FileType` (11 種: azure-arm, cloudformation, terraform, dockerfile, kubernetes, helm, terraform plan json/snapshot, yaml, json, ansible) ごとに IaC スキャナを選択。`scanners.FSScanner` の `ScanFS(ctx, fsys, ".")` を呼ぶ (scanner.go:159)。
- `filterFS` (scanner.go:181): `mapfs.FS` を対象に、`detection.IsType` や JSON Schema マッチでファイルを絞り込む。`foundRelevantFile` が false なら走査自体をスキップ (scanner.go:220-222)。CloudFormation の不正コンテンツは `InvalidContentError` として warn して続行 (scanner.go:161-166)。
- Rego は 2 段構け: `InitRegoScanner` (scanner.go:226) で `rego.NewScanner(...).LoadPolicies(nil)`。組み込みは `WithEmbeddedPolicies` / `WithEmbeddedLibraries` (scanner.go:242-243) で `trivy-checks` の embed FS を読む。checks バンドルのダウンロードが成功した場合のみ `DisableEmbedded{Policies,Libraries}=true` にしてディスク版を優先 (`commands/artifact/run.go:729-735`)。
- `ResultsToMisconf` (scanner.go:496): Rego 結果を `Failed`/`Passed` に分類し、失敗は `scan.Highlight` (DarkTheme) でレンダリング、`GetCode()` でコードスニペットを付与。組み込み namespace の場合は `https://avd.aquasec.com/misconfig/<id lowercase>` を PrimaryURL として参照に追加 (`scan/local/service.go:423-426`)。
- local/service.go 側では Failures=CRITICAL, Warnings=MEDIUM, Successes=UNKNOWN に severity マッピング (service.go:246-252)。

**secret** (`pkg/fanal/secret/scanner.go`):
- ストリーミングスキャン: 64KB チャンク (`DefaultBufferSize`, scanner.go:65) + 4KB オーバーラップ (`DefaultOverlap`, scanner.go:71) でチャンク境界の秘密を見逃さない。バイナリファイルはスキップ、不正 UTF-8 は 1 回だけ warn して空文字置換 (scanner.go:28-30)。
- **Aho-Corasick によるキーワードプリフィルタ** (`keyword.go`): 全 rule のキーワードから 1 つのオートマトンを構築 (256 エントリ/状態の密遷移表 `trans`、`premultiply` 済み)。マッチした keyword を持つ rule だけが実行される (`hasKeyword`, keyword.go:298)。キーワードが空・非 ASCII 大文字対応の rule は常時実行 (keyword.go:326-335)。
- 長いコンテンツは 2 本のチェーンで前半/後半を同時走査する分割 (keyword.go:227-269)。
- 既定スキップパターン (`defaultSkipPatterns`, scanner.go:34-58) は `**/.git/**`, `**/node_modules/**`, ロックファイル、画像/バイナリ。`--secret-config` で上書き可能 (nil で既定、空リストで全スキップ無効)。
- ルールは `builtin-rules.go` (40.7KB) にハードコード、`enable-builtin-rules`/`disable-rules`/`disable-allow-rules`/`rules`/`allow-rules`/`exclude-block` で調整。

### 3.6 CLI 構造 (`pkg/commands/app.go` + `pkg/flag`)
- cobra の `Command` グループを 3 つ定義 (`groupScanning`/`groupManagement`/`groupUtility`, app.go:61-65)。`cobra.EnableTraverseRunHooks = true` (app.go:69) で親の PersistentPreRunE も必ず実行される。
- ルートサブコマンド 17 種 (app.go:88-106): `image, filesystem, rootfs, repository, client, server, config, convert, plugin, module, kubernetes, sbom, version, vm, clean, registry, vex`。
- **プラグインコマンドは動的** (app.go:108-114): `plugin.DirExists()` が true のときだけ `plugin.Manager.LoadAll` で `Plugin Commands` グループを追加。各 plugin は `DisableFlagParsing: true` の薄い cobra コマンド。
- フック実行順: `PersistentPreRunE` (app.go:198) で viper バインド → `initConfig` (app.go:159) → `log.InitLogger`。`--generate-default-config` は非表示フラグを除いて `trivy-default.yaml` を書き出す (`artifact/run.go:383-400`)。
- フラグ体系 (`pkg/flag/options.go:411-450`): `Flags []FlagGroup` と 19 個の Options 構造体 (Global/AWS/Cache/Clean/DB/Image/K8s/License/Misconf/Module/Package/Registry/Rego/Remote/Repo/Report/Scan/Secret/Vulnerability) を embed した `Options`。`Flag[T]` (options.go:37) は generics + viper バインド・`Alias` (options.go:88)・`isSet()` (options.go:204)・telemetry safety 判定を持つ。`Options.Align` (options.go:453) がフラグ間の整合チェック (例: `--pkg-relationships` と SBOM/VEX/dependency-tree の排他)。
- `disabledAnalyzers` (`commands/artifact/run.go:490-558`) が analyzer の ON/OFF を**スキャナ機能から導出**する中枢。例: `--scanners secret` が無効なら `analyzer.TypeSecret` を disabled に、vuln 無効なら jar analyzer を disabled に (実行時エラー防止のため)、license-full でなければ `TypeLicenseFile` を disabled。
- シグナル: `NotifyContext` (`commands/signal.go:19`) が SIGINT/SIGTERM でグレースフル shutdown、2 回目で即時終了。`Cleanup` は一時ファイル削除。

### 3.7 プラグイン / WASM モジュール / レポート出力
**外部プラグイン** (`pkg/plugin/`):
- `plugin.yaml` を持つディレクトリを `~/.trivy/plugins/<name>` にインストール (manager.go:26-28)。`Platforms` (plugin.go:44) の `os`/`arch` selector で実行ファイルを選択し、`exec.CommandContext` で起動 (plugin.go:63-81)。
- **パストラバーサル対策**: `Manager.root` が `xos.Root` (`pkg/x/os/root.go:15`)。`os.Root` を embed し、`Join` は `filepath.IsLocal` とシンボリックリンク検証を経て名前に閉じ込める (root.go:41-49)。TOCTOU の注意も doc に明記。
- `TRIVY_RUN_AS_PLUGIN` 環境変数で Trivy 本体がプラグインとして振る舞う (`cmd/trivy/main.go:34`)。
- 実行時は stdin/stdout/stderr をそのまま透過 (plugin.go:72-78) — 出力プラグインは stdin で JSON レポートを受け取る設計。

**WASM モジュール** (`pkg/module/`):
- wazero サンドボックス。`env` host module に `debug/info/warn/error` の 4 ログ関数のみ提供 (module.go:30-35, 294-302)。WASI (`wasi_snapshot_preview1`) も有効化。ファイル I/O は `memFS` (module.go:265, `memfs.go`) で制限。
- モジュールは `Analyzer` または `PostScanner` の 2 役割 (api.go:21-28)。`isAnalyzer` なら `analyzer.RegisterAnalyzer`、さもなければ `extension.RegisterHook` (module.go:411-417)。`Deregister` (module.go:168) も対称。
- `api.Version = 1` (api.go:9)。`ActionInsert/ActionUpdate/ActionDelete` の PostScan アクション。

**レポート出力** (`pkg/report/`):
- `Writer` インターフェースは `Write(ctx, report)` のみ (writer.go:153-155)。`initWriter` (writer.go:68) が `Format` で 9 種を切替: `table, json, github, cyclonedx, spdx/spdx-json, template, sarif, cosign-vuln`。
- `SchemaVersion = 2` (writer.go:26)。
- テンプレートは Go text/template。`--template @sarif.tpl` は非推奨で sarif writer へ自動転換 (writer.go:101-108)。
- **SARIF の資格情報除去**: `sarifTarget` (writer.go:127-138) が fs/repo 対象の URL からユーザー情報を除去。
- Compliance は `--compliance` 指定時に別経路 (`complianceWrite`, writer.go:140)。
- SBOM 系 (cyclonedx/spdx) は `Option.FileChecksum` が真のときだけ発動 (`artifact/run.go:629-633`)。`cosign-vuln` は in-toto predicate 形式。

### 3.8 脆弱性 DB・チェックバンドルの取得とキャッシュ・バージョン管理
**脆弱性 DB** (`pkg/db/db.go`):
- 取得元は **OCI アーティファクト**。既定は 2 レジストリ (db.go:30-36):
  - GHCR: `ghcr.io/aquasecurity/trivy-db:<db.SchemaVersion>`
  - GCR ミラー: `mirror.gcr.io/aquasec/trivy-db:<db.SchemaVersion>`
  - 順序は `defaultGCRRepository` → `defaultGHCRRepository` (db.go:86-89)。`--db-repository` で上書き。
  - メディアタイプ `application/vnd.aquasec.trivy.db.layer.v1.tar+gzip` (db.go:26)。
- 保存先は `<cacheDir>/db` (db.go:79-81)。既定 cacheDir は `~/.cache/trivy` (`pkg/cache/dir.go`)、Windows では `%LocalAppData%`。
- 配置は `trivy.db` (bbolt) + `metadata.json` (`pkg/db` 経由で trivy-db の `metadata.Client` が読む)。`metadata.json` は `Version` (DB スキーマ版)・`NextUpdate`・`DownloadedAt`・`UpdatedAt` を保持。
- **bbolt は ReadOnly で開く** (db.go:43-46: `bolt.Options{ReadOnly: true}`)。スキャン時の DB 書込は起こらないため、複数プロセス/ロック競合が起きにくい。ロック競合時は `commands/run.go:27-29` が troubleshooting doc へのポインタを出し `bberrors.ErrTimeout` を通知。
- バージョン/更新判定 (`NeedsUpdate`, db.go:105-161):
  1. `trivy.db` または `metadata.json` が無い → 更新必要。ただし `--skip-db-update` 時は「初回実行では skip 不可」でエラー (db.go:121-126)。
  2. `meta.DownloadedAt` がゼロ (oras 手動投入・破損) → 警告して再ダウンロード (db.go:134-137)。
  3. `db.SchemaVersion < meta.Version` → **CLI が古い**としてエラー (db.go:139-143)。新 DB・旧 CLI は動作しない。
  4. `--skip-db-update` → スキーマ版一致を検証してスキップ (db.go:145-152)。
  5. スキーマ版不一致 → 更新 (db.go:154-158)。
  6. `isNewDB` (db.go:172-184): `now < meta.NextUpdate` または `now < DownloadedAt + 1h` なら最新とみなしてスキップ。
- `Download` (db.go:187) は OCI ダウンロード後に `updateDownloadedAt` で metadata を更新 (db.go:205)。`ShowInfo` (db.go:243) は debug ログで schema/updated_at/next_update/downloaded_at を出力。
- 上流は DB を **タグに SchemaVersion を埋めて immutable** にしており、`go-containerregistry` の tag 参照で引くため digest ピン留めは行わない。

**Java DB** (`pkg/javadb/client.go`):
- 依存は `github.com/aquasecurity/trivy-java-db` (go.mod)。`javadb.Init(cacheDir, repos, skip, noProgress, registryOpts)` で遅延初期化 (`commands/artifact/run.go:367`)。`--download-java-db-only` で単独更新可能 (run.go:368-372)。
- vuln スキャン・SBOM 出力のどちらも無効ならダウンロードしない (run.go:359-363)。

**Checks バンドル (IaC ポリシー)** (`pkg/policy/policy.go`):
- `BundleRepository = "mirror.gcr.io/aquasec/trivy-checks"` + tag `BundleVersion = 2` (policy.go:24-25)。`--checks-bundle-repository` で上書き。
- メディアタイプ `application/vnd.cncf.openpolicyagent.layer.v1.tar+gzip` (policy.go:26)。保存先 `<cacheDir>/policy/content`。
- **キャッシュ無効化は digest ベース** (policy.go:241-252): 24h 経過後にのみ `artifact.Digest(ctx)` を引いて比較。不一致で更新。同一なら `DownloadedAt` だけ更新してネットワーク負荷を抑える (policy.go:257-263)。
- **メジャーバージョンによる無効化** (policy.go:210-233): キャッシュの `MajorVersion` が `BundleVersion` と不一致、または旧キャッシュで未設定なら更新。`org.opencontainers.image.version` アノテーションから semver の major を取る (policy.go:176-194)。annotations が無い/不正なら **カスタムビルド** と判定し major 検証をスキップ (policy.go:171-178)。
- metadata.json は `Digest`, `DownloadedAt`, `MajorVersion *int`, `CustomBuild bool` (policy.go:63-76)。
- `misconf.LoadConfigSchemas` と組み合わせで JSON Schema 検証もキャッシュ対象 (`commands/artifact/run.go:742`)。

**VEX リポジトリ** (`pkg/vex/repo`):
- `--vex repo` 指定時のみ `repo.NewManager(cacheDir).DownloadRepositories` を実行 (`commands/operation/operation.go:52-79`)。`--skip-vex-repo-update` でスキップ。

**OCI ダウンロード共通層** (`pkg/oci/artifact.go`: `Download`, `Manifest`, `Digest`) — `pkg/policy` と `pkg/db` と `pkg/vex/repo` が共有。

**その他キャッシュ** (`pkg/cache/`):
- `Cache` は `ArtifactCache` + `LocalArtifactCache` (cache.go:18-51)。bbolt の `artifact`・`blob` バケット。backend は `fs` (bbolt ファイル)・`memory`・`redis`・`remote` (クライアント/サーバ分離時)・`nop`。
- キャッシュキー (`key.go:19`): `CalcKey = sha256(artifactID + artifactVersion + analyzerVersions + hookVersions + SkipFiles/Dirs + FilePatterns + DetectionPriority + policy/data/secret-config の内容ハッシュ)`。**ポリシーや secret 設定を変えると解析結果キャッシュが自動無効化**される設計 (key.go:51-68)。ディレクトリは `dirhash.HashDir`、ファイルは `dirhash.DefaultHash` を使用。
- リモートキャッシュは `rpc/cache/service.proto` の Twirp サービス。

### 3.9 クライアント/サーバモードの分割
- `ScannerConfig.ServerOption` (artifact/run.go:73) が空なら standalone、非空なら remote (`scanner.go` の各 `*RemoteScanService`)。
- remote の場合も**アーティファクト解析 (walker/analyzer) はクライアント側**で行い、RPC では解析済み blob を送る。server 側は `local.Service` を backend に持ち (`rpc/server/server.go:41-49`)、DB とキャッシュを持つ。
- 重要な非対称性: `checkOptions` (`artifact/run.go:470-488`) は misconfig と secret は**クライアント側で実行される**ことを warning として明示 (C/S 間に機微情報が流れる可能性)。
- 通信は Twirp over HTTP、`pkg/rpc/convert.go` (43.8KB) が `types.*` ↔ protobuf の変換を一手に担う。

## 4. 依存関係とサプライチェーン
- Go module `github.com/aquasecurity/trivy`・`go 1.27.0`。go.mod は 490 行で直接 require ブロックに 478 行。`go.sum` で全依存をピン留め (コミット済み)。
- **同一組織依存** (go.mod):
  - `trivy-db` (脆弱性データ・バケット・bbolt スキーマ) — 脆弱性検出のコア
  - `trivy-checks` (埋め込み Rego ポリシー + 独自 builtin) — misconfig のコア
  - `trivy-java-db` (Java 脆弱性データ)
  - `trivy-kubernetes` (K8s スキャン)
  - `go-version`, `go-npm-version`, `go-gem-version`, `go-pep440-version` (バージョン比較)
  - `table` (テーブル描画), `tml` (ターミナルマークアップ), `iamgo`, `bolt-fixtures`, `testdocker`, `jfather` (indirect)
- 主要外部依存 (カテゴリ別):
  - OCI/コンテナ: `google/go-containerregistry`, `opencontainers/image-spec`, `containerd`, `knqyf263/nested`
  - IaC: `open-policy-agent/opa/v1` (Rego), `hashicorp/hcl/v2`, `zclconf/go-cty`, `sigstore` 系 (attestation), `google/jsonschema-go`
  - サンドボックス: `tetratelabs/wazero` (WASM モジュール)
  - DB/キャッシュ: `go.etcd.io/bbolt`, `modernc.org/sqlite` (RPM DB・Java DB の SQLite ドライバ、`cmd/trivy/main.go:15` で blank import), Redis クライアント
  - Git/VCS: `go-git/go-git/v5` (リポジトリメタデータ抽出、`fanal/artifact/local/fs.go:15`)
  - CLI: `spf13/cobra`, `spf13/viper`, `samber/lo`, `hashicorp/go-multierror`, `golang.org/x/xerrors`
  - SBOM: CycloneDX (cyclonedx-go), `spdx/tools-golang`, `package-url/packageurl-go`
  - 並列: `golang.org/x/sync` (errgroup, semaphore)
- 生成物は `rpc/*/service.pb.go` と `service.twirp.go` (buf で生成、`buf.gen.yaml`・`buf.yaml` がルート)。生成物はコミットされている。
- **上流のサプライチェーン開示**:
  - `.vex/trivy.openvex.json` — Trivy 自身の既知脆弱性に対する VEX ステートメント (例: GO-2024-2575 は not_affected)。`magefiles/vex.go` が生成ツール。
  - `.vex/oci.openvex.json` — OCI イメージ用。
  - `spdx-cron.yaml` workflow と `magefiles/spdx.go` で SBOM (bom.json) を定期生成し、リリースの extra_files に添付 (`goreleaser.yml:75-77`)。
  - `zizmor.yml` — GitHub Actions のセキュリティ静的解析設定。
  - `.golangci.yaml` — Go 静的解析。
- 自己スキャンCI の有無・内容は未検証 (下記「未カバー」参照)。

## 5. ビルド・リレーズ構成
- **ビルド**: `magefiles/magefile.go` (14.6KB) が mage ベースのビルドタスク。`magefiles/config_schema.go` は JSON Schema 生成、`magefiles/helm.go` は Helm chart 検証、`magefiles/terraformplan.go`・`magefiles/vex.go`・`magefiles/spdx.go`。
- **リリース**: goreleaser v2 (`goreleaser.yml`、193 行)。
  - ビルド ID は 4 種: `build-linux` (386/arm/amd64/arm64/s390x/ppc64le, goarm 7)、`build-bsd` (freebsd/amd64)、`build-macos` (darwin amd64/arm64)、`build-windows` (amd64/arm)。
  - 全て `CGO_ENABLED=0` + `-s -w` + `-extldflags '-static'` で**静的リンク**。バージョンは `-X .../version/app.ver={{.Version}}` で埋め込み。
  - 実行ファイルは `./cmd/trivy/`。
  - `nfpms` で deb/rpm も生成 (vendor aquasecurity, license Apache-2.0)。
- **Docker イメージ**: `Dockerfile` (6 行) — `alpine:3.24.2` ベースに `ca-certificates` と `git` を入れ、`contrib/*.tpl` をコピー。goreleaser の docker セクションで TARGETPLATFORM 別バイナリを COPY。
- **リリース自動化**: `release-please.yaml` (conventional commit によるバージョン決定・CHANGELOG 生成) → `release.yaml` (タグ `v*` push) → `reusable-release.yaml` (goreleaser 実行) → 続いて `deploy-packages` (apt/yum リポジトリへ GitHub App トークンでトリガ)・`update-chart-version` (Helm chart バージョン PR)。署名用 GPG key・Docker Hub・ECR の認証情報は secrets。
- **カナリア**: `Dockerfile.canary` + `goreleaser-canary.yml` + `canary.yaml`。
- **CI**: `test.yaml` (ユニット/結合)、`test-docs.yaml` (ドキュメントのコード例検証)、`cache-test-assets.yaml`、`release-pr-check.yaml`、`spdx-cron.yaml`、`mkdocs-projects/software/latest.yaml` (ドキュメントデプロイ)。

## 6. 拡張点
Trivy には複数系統の拡張機構があり、いずれも **init() 自己登録 + レジストリ** パターン。

### 6.1 Analyzer 登録 (ファイル解析の追加)
- `analyzer.RegisterAnalyzer(a analyzer)` (analyzer.go:98) — `Type()`, `Version()`, `Analyze(ctx, AnalysisInput)`, `Required(path, info)` の 4 メソッド。**二重登録は `log.Fatal`** (analyzer.go:100)。Deregister はテスト用 (analyzer.go:115)。
- `analyzer.RegisterPostAnalyzer(t, initializer)` (analyzer.go:107) — 仮想 FS 全体を受け取る後解析。`PostAnalyze(ctx, PostAnalysisInput)`。
- `Initializer` インターフェース (analyzer.go:72) — `Init(AnalyzerOptions)` でユーザ入力を受け取れる。
- `StaticPathAnalyzer` (analyzer.go:127) — `StaticPaths()` を実装すると全 FS 巡回を回避できる最適化パスに乗る。
- `CustomGroup` (analyzer.go:121) — `Group()` で analyzer をグループ分け (OSS では `builtin` 固定、商用製品向け)。

### 6.2 Extension フック (`pkg/extension/hook.go`)
- `RegisterHook(s Hook)` (hook.go:16)。3 種のフックインターフェース:
  - `RunHook` (hook.go:32): `PreRun(ctx, flag.Options)` / `PostRun` — 全体の前後
  - `ScanHook` (hook.go:43): `PreScan(ctx, *types.ScanTarget, types.ScanOptions)` / `PostScan(ctx, types.Results) (types.Results, error)` — スキャン対象と結果を改変可能。C/S モードでは**サーバ側で実行**される (hook.go:47 コメント)
  - `ReportHook` (hook.go:59): `PreReport` / `PostReport(ctx, *types.Report, flag.Options)` — クライアント側
- 実行は名前昇順 (`Hooks()`, hook.go:156)。フックの `Version()` がキャッシュキーに載る (cache/key.go:31 `HookVersions`)。
- WASM モジュールの PostScanner はこの機構に相乗りする。

### 6.3 PostHandler (`pkg/fanal/handler/handler.go`)
- `RegisterPostHandlerInit(t, init)` (handler.go:29)。`Type()`, `Version()`, `Handle(ctx, *AnalysisResult, *BlobInfo)`, `Priority()`。
- 優先度降順で実行 (handler.go:57)。`--disabled-handlers` で無効化 (handler.go:45)。
- 既存: `sysfile` (システムファイル除外)、`unpackaged`。

### 6.4 Driver / Supplier 登録
- `ospkg.WithDriver(family, drv)` / `ospkg.WithSupplier(supplier)` (detect.go:92, 101) — OS 脆弱性ドライバの差し替え・追加。**ライブラリ利用者向け** (Trivy 本体は未使用、detect.go:87-88 コメント)。
- `library.RegisterSupplier(v Supplier)` / `DeregisterSupplier(name)` (supplier.go:62, 69) — サードパーティ供給者 (Seal Security 等) の勧告バケットを優先させる。`BucketPrefix(eco)` で `"seal pip::"` のような prefix を返す。

### 6.5 外部プラグイン (`pkg/plugin`)
- ローカルバイナリを `plugin.yaml` 付きで配置。CLI コマンドとして動的追加。実行時の入出力は stdio 透過。

### 6.6 WASM モジュール (`pkg/module`)
- `pkg/module/api` の `Analyzer` / `PostScanner` を実装した `.wasm` を `--module-dir` に置く。`api.Version = 1` が唯一の ABI バージョン。
- malloc/free は Trivy Wasm SDK が export する規約 (module.go:279-280)。
- サンドボックス: host からは 4 つのログ関数のみ。ファイルアクセスは `memFS` 経由で検閲。

### 6.7 ライブラリ埋め込み
- `artifact.WithInitializeService(f InitializeScanService)` (artifact/run.go:113) — scan.Service の構築を完全に差し替え可能。Trivy を Go ライブラリとして使う際の正式な出入口。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)
- **ライセンス/保証**: `LICENSE` は Apache-2.0 (無保約)。`SECURITY.md:5` は "provided as-is without warranty or liability" と明記。
- **脆弱性報告**: `SECURITY.md:21` — GitHub の "Private vulnerability reporting" を使用。対象は **Trivy 本体**の脆弱性。
- **依存の脆弱性は報告対象外**: `SECURITY.md:26-27` — 依存モジュールの脆弱性は GitHub Discussions へ。上流が管理境界を明確化している。
- **ドキュメント化された security considerations** (SECURITY.md:10-19 が列挙):
  - 設定ファイル (`guide/configuration/#security-considerations`)
  - レポートテンプレート (`guide/configuration/reporting/#custom-template`)
  - クライアント/サーバデプロイ (`guide/references/modes/client-server/#security-considerations`)
  - プラグインとモジュール (`guide/plugin/`・`guide/advanced/modules/`)
  - Terraform リモートモジュールと filesystem 関数 (`guide/coverage/iac/terraform/#remote-modules`)
  - レジストリ資格情報と Maven ミラー資格情報 (`guide/advanced/private-registries/`)
  - VEX attestation (`guide/supply-chain/vex/oci/`)
  - HTTP リクエスト/レスポンストレース (`guide/references/troubleshooting/`)
- **コード上の対策** (上流コメント・doc から読み取れる範囲):
  - プラグインのファイルアクセスは `xos.Root` (os.Root) で閉じ込め、`Join` に `filepath.IsLocal` + シンボリックリンク検証。TOCTOU の注意が doc に明記 (`pkg/x/os/root.go:33-40`)。
  - WASM は wazero サンドボックス、host 関数はログ 4 つのみ、FS は `memFS` 仮想 (`pkg/module/module.go:284-302`)。
  - SARIF 出力で fs/repo 対象の URL からユーザー情報を除去 (`pkg/report/writer.go:130-136`)。
  - bbolt DB は ReadOnly オープン (`pkg/db/db.go:44`)。
  - 一時ファイルの権限は 0600 に明示 (`pkg/fanal/analyzer/fs.go:57-59`)。
  - シークレットスキャンはストリーミング + 既定スキップパターンで不要ファイルを読まない。
  - 解析エラーの扱い: `types.UserError` (リモート 429 等) はスキャン中断、それ以外は debug ログ (`analyzer.go:519-533`)。
- 上記はいずれも上流コード・コメント・SECURITY.md の記述に基づく。侵入テスト・監査は未実施。

## 8. LunaLabs での評価 (採否・方式・リスク)
### 評価: **採用 (条件付き)** — 用途を絞る
- **方式 A: 公式バイナリ/OSS イメージの利用 (推奨)**
  - `aquasec/trivy` イメージ、または goreleaser 成果物 (静的リンク・CGO なし) をそのまま使う。Apache-2.0 なので頒布・改変可。
  - 利点: DB・checks・Java DB・VEX の取得・キャッシュ・バージョン管理が全て上流に乗れる。
  - リスク: **起動ごとに `ghcr.io`/`mirror.gcr.io` へ DB 取得**。ネットワーク隔離環境では初回の `--skip-db-update` が不可で、ミラー設定が必要。Raspberry Pi (arm64) 向け成果物は `build-linux` に含まれる。
- **方式 B: Go ライブラリ埋め込み**
  - `artifact.WithInitializeService` と `pkg/scan` を直接 import。CLI を介さず自前パイプラインに組み込める。
  - リスク: API 安定性の保証が薄い。バージョン pinned 必須。
- **方式 C: クリーンルームリライト** — Section 9 参照。全面再実装は非推奨。

### リスク一覧
| リスク | 影響 | 緩和 |
|---|---|---|
| 外部レジストリ依存 (ghcr/mirror.gcr) | DB 取得失敗でスキャン不能 | `--db-repository` でミラー、または air-gapped に OCI artifact を配布 |
| DB スキーマ版と CLI 版の結合 | 新 DB・旧 CLI はエラー (`db.go:139-143`) | CLI と DB の同時更新運用 |
| `pkg/iac` が 771 ファイルで最大 | 改変時の把握コストが極大 | 触らない。checks バンドルも上流のまま |
| WASM モジュール機能 | 攻撃面が増える | 使わなければ `--module-dir` 未指定で無効 |
| 外部プラグイン | 任意バイナリ実行 | 使わない。`~/.trivy/plugins` を作らなければロードされない |
| 巨大な依存木 (478 直接 require) | SBOM・脆弱性監視の負荷 | 公式イメージを使う場合、上流 SBOM (bom.json) を参照 |

### 結論
LunaLabs の用途が「スキャンを実行したい」なら **方式 A (公式イメージ) が最適**。スキャナ部分だけを自前製品に組み込みたいなら方式 B。**全面リライトは採らない** (checks の網羅性と DB 運用が割に合わない)。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)
以下は「上流の設計を参考に、LunaLabs が独自実装しても価値がある」もの。優先度順。

### 9.1 最有力: ファイル走査 + Analyzer ディスパッチの中核
- **具体名**: `Walker` + `AnalyzerGroup.AnalyzeFile` の骨格 (`pkg/fanal/walker/fs.go`・`pkg/fanal/analyzer/analyzer.go:474`)。
- **理由**: Trivy の派生スキャナを自作するにはここが最小の母体。`Required(path, info)` によるファイル選別と、`errgroup` + `semaphore` による並列実行と、`AnalysisResult.Merge` による集約の 3 つだけで成立する。
- **Clean-room 範囲**: Walker の skip パス正規化 (3 記法 → ルート相対)・filePattern (`fileType:regex`)・並列セマフォ。`CompositeFS` と `mapfs` も仮想 FS として参考になる。
- **避けるべき**: `StaticPathAnalyzer` 最適化は後追いでよい。

### 9.2 有力: 脆弱性判定の driver/comparer 分離
- **具体名**: `pkg/scan/ospkg/scan.go` + `pkg/detector/ospkg/driver.go` と、`pkg/detector/library/driver.go` の `ecosystem + comparer` 構造。
- **理由**: 「OS 種別 → driver」「言語エコシステム → comparer」の二層解決は、脆弱性 DB のスキーマに依存せずに独自 DB へ差し替えられる設計。LunaLabs が独自アドバイザリ DB を持つなら、この骨格だけ Clean-room 化する価値が高い。
- **Clean-room 範囲**: `driver.Driver` インターフェース (`Detect`, `IsSupportedVersion`, 任意実装の `FilterPackages`)・`Supplier` の `Matched`/`Candidate`/`NoMatch` 3 値判定・`compare.Comparer` の `IsVulnerable(pkgVer, advisory)`。
- **参考になる仕組み**: supplier バケット prefix 方式 (`"pip::"`, `"seal pip::"`) と、Candidate のときは実体を見てから採用するフォールバック (driver.go:153-170)。

### 9.3 有力: severity 決定と URL 生成の純粋関数
- **具体名**: `pkg/vulnerability/vulnerability.go` の `getSeverity`・`autoDetectSeverity`・`getPrimaryURL` (vulnerability.go:129-196)。
- **理由**: 入力 (CVE/GHSA/RUSTSEC の ID・vendorSeverity マップ・dataSource) から severity と PrimaryURL を決めるだけの**純粋ロジック**。副作用なし。テストが書きやすく、LunaLabs のレポート品質に直結。
- **コピーしてはならない**: severitySources の優先順位ルールは上流の方針 (doc: severity-selection)。LunaLabs は独自方針を決めること。

### 9.4 有力: シークレットスキャンのストリーミング + キーワードプリフィルタ
- **具体名**: `pkg/fanal/secret/scanner.go` の chunk 走査 (64KB + 4KB overlap) と `pkg/fanal/secret/keyword.go` の Aho-Corasick プリフィルタ。
- **理由**: 巨大ファイルをメモリに載せず、かつ rule 数を絞ってから正規表現を回す二段構えは、独自ルールセットを持つ場合にそのまま使える。bitset + 密遷移表 (256/状態) の実装は高性能。
- **Clean-room 範囲**: chunk 分割戦略、KeywordIndex の構築 (`compile` = buildStates → foldUpperCase → premultiply)、2 チェーン並行走査。上流の 40KB rule ファイル (`builtin-rules.go`) は**絶対にコピーしない**。LunaLabs 独自ルールを書く。

### 9.5 中位: キャッシュキー設計
- **具体名**: `pkg/cache/key.go` の `CalcKey`。
- **理由**: 「解析器のバージョン + ポリシーファイルの内容ハッシュ + skip 設定」を混ぜて sha256 化するだけなので、再実装が容易で効果が大きい。ポリシー/secret-config を変えたら解析キャッシュが自動で無効化される点が重要。

### 9.6 低優先 (参考のみ): レポート Writer の切替骨格
- `pkg/report/writer.go` の `Writer` インターフェース + `initWriter` の switch は簡単だが、Trivy の価値は formats の中身 (SARIF の detail・SPDX の package 生成) にあるため、Clean-room の優先度は低い。LunaLabs が必要な形式 (例: 独自 JSON) だけ実装すればよい。

### 9.7 提案しない
- `pkg/iac/scanners/*` (771 ファイル) と `pkg/iac/providers/*`、`trivy-checks` の Rego ルール群。網羅性が価値の全てであり、Clean-room では再現不能。**上流の checks バンドルを取得して使う**こと。
- `pkg/db`・`trivy-db` の bbolt スキーマ。上流 DB を OCI artifact として取得するのが唯一の現実解。

## 出典
- 上流 URL: https://github.com/aquasecurity/trivy
- commit: `7c1b1fa19f1628132a9e8377fed127682500d87d` (refs/heads/main、`--depth 1` clone)・バージョン表記 0.75.0 (`.release-please-manifest.json:1`)
- clone 日時: 2026/10/10 09:13 (UTC+9、`.git/logs/HEAD:1` の clone エントリ)
- 主要参照ファイル:
  - `LICENSE` (201 行)・`NOTICE`・`SECURITY.md`・`go.mod`・`go.sum`・`goreleaser.yml`・`Dockerfile`・`buf.gen.yaml`・`.release-please-manifest.json`
  - `cmd/trivy/main.go`
  - `pkg/commands/{app.go,run.go,signal.go}`・`pkg/commands/artifact/{run.go,scanner.go}`・`pkg/commands/operation/operation.go`
  - `pkg/scan/service.go`・`pkg/scan/local/service.go`・`pkg/scan/{ospkg,langpkg}/scan.go`
  - `pkg/detector/ospkg/detect.go`・`pkg/detector/library/{detect.go,driver.go,supplier.go}`
  - `pkg/fanal/analyzer/{analyzer.go,fs.go,const.go,all/import.go}`・`pkg/fanal/artifact/{artifact.go,local/fs.go}`・`pkg/fanal/walker/fs.go`・`pkg/fanal/applier/{applier.go,docker.go}`・`pkg/fanal/handler/handler.go`・`pkg/fanal/secret/{scanner.go,keyword.go}`
  - `pkg/misconf/scanner.go`・`pkg/iac/rego/{embed.go,builtins.go,scanner.go}`・`pkg/iac/detection/`
  - `pkg/{db/db.go,policy/policy.go,javadb/client.go,oci/artifact.go,vulnerability/vulnerability.go}`
  - `pkg/cache/{cache.go,key.go,fs.go,redis.go,remote.go,memory.go}`・`pkg/report/writer.go`・`pkg/types/report.go`
  - `pkg/{extension/hook.go,plugin/manager.go,plugin/plugin.go,module/module.go,module/api/api.go}`
  - `pkg/rpc/{convert.go,server/server.go,client/client.go}`・`rpc/{scanner,cache,common}/service.proto`
  - `pkg/x/os/root.go`・`pkg/flag/options.go`・`pkg/utils/fsutils/fs.go`
  - `.github/workflows/{release.yaml,reusable-release.yaml,release-please.yaml,test.yaml,spdx-cron.yaml}`・`.vex/trivy.openvex.json`・`magefiles/{magefile.go,vex.go,spdx.go}`
  - `docs/` (mkdocs ソース・`guide/{scanner,target,supply-chain,coverage,advanced,plugin,compliance,configuration}/`)

## 確信度
- **license = high**: `LICENSE` を実読 (Apache License Version 2.0 の完全版・201 行)。SPDX `Apache-2.0` は `goreleaser.yml:88` と一致。
- **module 構成 = high**: `go.mod` の実値 (`go 1.27.0`, 478 直接 require) とディレクトリ走査での Go ファイル数 (1634/590) を実測。
- **スキャナパイプライン = high**: 主要ファイルを実読 (上記出典の通り)。ファイル・行番号は実読時点の値。
- **DB 取得・キャッシュ = high**: `pkg/db/db.go`・`pkg/policy/policy.go`・`pkg/commands/operation/operation.go`・`pkg/cache/key.go` を実読。
- **CLI 構造 = high**: `pkg/commands/app.go`・`pkg/flag/options.go` を実読。
- **レポート形式 = high**: `pkg/report/writer.go`・`pkg/types/report.go` を実読。
- **拡張点 = high**: 実読インターフェース列挙。網羅性は `Register*` 関数の grep で確認。
- **LunaLabs 評価 = medium**: 技術的事実は high だが、LunaLabs 側の要件 (ネットワーク隔離の程度・独自 DB の有無・組み込み先製品) が未知のため採否判断は条件付き。
- **総合 confidence = high (技術解析) / medium (LunaLabs への適用判断)**

## 未カバー・未検証事項
以下は推測で埋めていない。明示的に未実施。
1. **ビルド・実行未実施**: 静的解析のみ。`go build`・`mage build`・単体テスト・結合テスト・E2E は実行していない。CI workflow のジョブ詳細 (`test.yaml`、自己スキャンの有無) は未読。
2. **`pkg/iac` の深部**: 771 ファイルのうち `scanners/terraform` (50 ファイル)・`providers/*`・`state/`・`adapters/` は走査のみで中身未読。Terraform の HCL 解釈・モジュール解決・`--tfvars` の詳細は未検証。
3. **`pkg/dependency/parser/*` (129 ファイル)**: ロックファイルパーサ 18 エコシステムの個別実装は未読。lock ファイル→Package 変換の詳細は未検証。
4. **`pkg/iac/rego/*` の詳細**: `load.go`・`metadata.go`・`store.go`・`filter.go` は未読。OPA との連携 (query 生成・trace・metadata 抽出) の詳細は未検証。
5. **プラグインのリモートインストール**: `manager.go` の `parseArg`・`tryIndex`・index.yaml の取得元・`downloader` の詳細は未読。
6. **`pkg/vex/*`・`pkg/sbom/*`・`pkg/compliance/*`**: CycloneDX/SPDX のマーシャル・コンプライアンススペック (`docs/compliance/`) は未読。
7. **k8s スキャン** (`pkg/k8s/scanner`・`trivy-kubernetes` 連携): 未読。
8. **レポート詳細**: SARIF の rule 生成 (sarif.go 16.3KB)、SPDX/CycloneDX の package/relationship 生成は未読。table の描画 (`aquasecurity/table`・`tml`) も未読。
9. **DB スキーマの実体**: `trivy-db` リポジトリは本 clone に含まれない。バケット構造・bbolt のキー設計は依存先パッケージ未読のため未検証。
10. **checks バンドルの実体**: `trivy-checks` リポジトリは本 clone に含まれない。埋め込み Rego ルールの種類・数は不明。
11. **性能特性**: 実測していない。並列度 (`--parallel`) の実効値・メモリ使用量・スキャン速度は未測定。
12. **セキュリティ評価**: 監査・侵入テスト・依存の脆弱性スキャンは未実施。Section 7 は上流の文書化内容のみ。
13. **上流の既知脆弱性**: `.vex/trivy.openvex.json` の全ステートメントは未精査 (先頭のみ確認)。
14. **バージョン番号**: `0.75.0` は `.release-please-manifest.json` の値。HEAD commit が必ずしも v0.75.0 タグと一致する保証はない。

## 次アクション
1. **Wave 2 候補の選定**: Section 9 の 9.1〜9.5 から、LunaLabs の製品要件に照らして 1〜2 件を選定。最有力は **9.1 (Walker + Analyzer ディスパッチ骨格)** と **9.3 (severity/URL 純粋関数)**。
2. **実測の追加検証** (任意・時間次第):
   - `go build ./...` でビルド可能性確認 (Go 1.27.0 が必要)。
   - `trivy fs --scanners vuln` をこのリポジトリ自身へ実行し、`--format json` の `SchemaVersion`・`ReportID`・`Fingerprint` の実物を確認。
   - `--generate-default-config` でフラグの全体像を機械的にダンプ (全フラグの網羅確認)。
3. **深掘りが必要なら別タスクで**:
   - `pkg/iac/scanners/terraform` の HCL 解釈 (IaC 誤検知の原因分析用)
   - `pkg/report/sarif.go` (LunaLabs が SARIF を出力する場合)
   - `pkg/sbom/cyclonedx` と `pkg/sbom/spdx` (SBOM 生成を自前で行う場合)
4. **LunaLabs 側の要件確認** (Supervisor 照会): ネットワーク隔離の程度・独自アドバイザリ DB の有無・組み込み対象 (CLI かライブラリか)・必要なレポート形式。これにより Section 8 の方式 A/B が確定する。










