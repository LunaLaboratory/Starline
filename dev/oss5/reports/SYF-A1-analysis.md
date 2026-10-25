# SYF-A1 Syft 解析・分析・リバースエンジニアリング・評価
- カテゴリ: A
- 対象: syft@schema-16.1.11 / commit 33419c8f397e8e3ec1df9570c10c320a67fd2bc5 / https://github.com/anchore/syft
- 実施日: 2026/10/10
- 実行者: asagiri-subagent (SYF-A1)
- clone: branch `main`・HEAD `33419c8f397e8e3ec1df9570c10c320a67fd2bc5`・clone日 2026/10/10 (git clone --depth 1)

## 要約 (3行以内)
- Syft はコンテナイメージ・ディレクトリ・ファイルシステムから SBOM を生成する Apache-2.0 の Go CLI/ライブラリ。`syft.CreateSBOM` が唯一のコア入口で、Cataloger は `file.Resolver` 抽象の上で動作する。
- Cataloger 登録は `internal/task/package_tasks.go` の `DefaultPackageTaskFactories()` という **静的スライス** (67 エントリ) で、プラグイン機構は無く image/directory はタグ選択で自動切替される。
- syft-json のスキーマは `internal/constants.go` の `JSONSchemaVersion` (16.1.11) 単一制御・SchemaVer 方式・公開後は不変。LunaLabs ではライブラリ埋込/バイナリ採用が最適で、クリーンルーム再実装するなら Package モデルと syft-json サブセットが最小候補。

## 1. ライセンス (LICENSE ファイル実読。SPDX ID を正確に)
- ルート `LICENSE` は Apache License **Version 2.0, January 2004** の全文 (Terms 1-9 + Appendix の boilerplate)。SPDX ID: **`Apache-2.0`**。
- `README.md:13,91` も `License: Apache-2.0` / `Apache-2.0 License` と一致。Go ライセンスヘッダ等の混在は確認されず、プロジェクト全体で Apache-2.0 共通。
- ロゴのみ CC BY 4.0 (README.md:92)。コードには影響なし。
- copyleft 条項は無く、permissive。商用利用・改変・再頒布・フォーク可 (Apache-2.0 の条件: NOTICE 保持・変更明記)。

## 2. モジュール構成
Go module `github.com/anchore/syft`・`go 1.26.8` (go.mod:1-3)。主なツリー:

- `syft/` — **ライブラリ** (import 可能な本体)。`CreateSBOM`(create_sbom.go), `CreateSBOMConfig`(create_sbom_config.go), `GetSource`(get_source.go)。
  - `syft/sbom/` — SBOM モデル (sbom.go: `SBOM{Artifacts, Relationships, Source, Descriptor}`)。`sbom/format.go` に `FormatEncoder`/`FormatDecoder`/`FormatID` インターフェース。
  - `syft/pkg/` — **パッケージモデル**。`package.go` (`Package` 構造体), `type.go` (44 種の `Type` 列挙 + PURL マッピング), `collection.go` (`Collection`), 各エコシステムの `*Metadata` 型 (apk.go, rpm.go, python.go 等 40+ ファイル), `cataloger.go` (`Cataloger` インターフェース)。
  - `syft/pkg/cataloger/` — 具体 Cataloger 実装をエコシステム別に集約 (alpine, debian, redhat, golang, java, python, javascript, binary, ai 等 39 ディレクトリ)。`generic/` (再利用フレームワーク), `common/` (fileLocation 共通処理), `internal/dependency/` (依存関係プロセッサ)。`capabilities.go` (`go:embed */capabilities.yaml`)。
  - `syft/cataloging/` — Cataloger 選択・タグ・実行の設定層。`pkgcataloging/` (tags.go の Installed/Declared/Image/Directory/Package/OS/Language/Deprecated タグ, cataloger_reference.go), `filecataloging/`, `executor.go`, `selection.go`, `symbols.go`, `search.go`, `relationships.go`。
  - `syft/source/` — スキャン対象抽象。`source.go` (`Source` インターフェース), `description.go`, `scope.go` (AllLayers/Squashed/DeepSquashed)。実装: `directorysource/`, `filesource/`, `stereoscopesource/` (OCI/Docker イメージ), `ocimodelsource/`, `snapsource/`, `sourceproviders/` (イメージ検出)。
  - `syft/format/` — 出力/入力フォーマット。`syftjson/`, `spdxjson/`, `spdxtagvalue/`, `cyclonedxjson/`, `cyclonedxxml/`, `github/`, `purls/`, `table/`, `text/`, `template/`, `cpes/`, `common/`, `internal/spdxutil`, `internal/cyclonedxutil`。`encoders.go`/`decoders.go` がレジストリ。
  - 他に `artifact/` (ID・Relationship), `cpe/`, `event/`, `file/` (Resolver・Location・Metadata・Digest), `license/`, `linux/`。
- `cmd/syft/` — CLI バイナリ。`main.go` (ldflags で version/buildDate/gitCommit/gitDescription 注入・既定は NotProvided), `cli/cli.go` (cobra + anchore/clio), `cli/ui/`, `internal/commands/` (scan, packages, cataloger, attest, convert, root, update, utils), `internal/options/`, `internal/test/integration/`。
- `internal/` — 非公開ロジック。`task/` (タスク化・並列実行・選択), `constants.go` (JSONSchemaVersion), `capabilities/`, `sbomsync/`, `licenses/`, `sourcemetadata/`, `packagemetadata/` (スキーマ生成用 AllTypes)。
- `schema/json/` — 公開済み JSON スキーマ全版 (schema-1.0.0.json 〜 schema-16.1.11.json・schema-latest.json・`vnd.syft+json` メディアタイプ名)。`schema/cyclonedx/`, `schema/spdx-json/`。
- `.make/` — Go モジュール化されたビルドツール群 (anchore/go-make 継承)。`.binny.yaml`, `.goreleaser.yaml`, `Taskfile.yaml`, `Makefile`, `Dockerfile*`, `.github/workflows/`, `.github/dependabot.yml`.

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.1 全体フロー
`cmd/syft` (cobra コマンド) → `syft.GetSource` (resolver 生成) → `syft.CreateSBOM(ctx, src, cfg)` → `cfg.makeTaskGroups()` でタスク群構築 → タスクグループを直列/タスク内は並列実行 (`internal/task`) → `sbomsync.Builder` が `sbom.SBOM` に集約 → `format.Encoders()` の `FormatEncoder.Encode` で出力。SBOM はインメモリの `sbom.SBOM` が唯一の中間表現で、全フォーマットはこれを入力にする (create_sbom.go:31-109)。

### 3.2 パッケージモデル (`syft/pkg/package.go`)
- `Package` (package.go:19-52) はフィールド: `Name, Version, FoundBy, Locations(file.LocationSet), Licenses(LicenseSet), Language, Type, CPEs([]cpe.CPE), PURL, Metadata(any)`。
- **コンテンツアドレス可能 ID**: 非公開 `id artifact.ID` を `artifact.IDByHash` で算出 (`SetID`/`ID`)。構造体タグ `hash:"ignore"` を `id, FoundBy, Language, CPEs, PURL` に付け、導出フィールドを ID ハッシュ対象から除外 (package.go:21-48)。= name/version/locations/licenses/type/metadata が等しければ同一 ID。
- `IsValid` は「Name 非空」のみ (package.go:104)。`Less`/`Sort` は Name→Version→Type→Location→Metadata 文字列で安定ソート (package.go:108-143)。
- `merge` は同 ID のみ Locations/Licenses/CPEs/PURL を統合 (package.go:77-95)。= 同一パッケージの重複検出は ID 一致ベース。
- `Metadata any` がエコシステム別詳細 (ApkDBEntry, RpmDBEntry, PythonPackage 等)。スキーマは `internal/packagemetadata` の `AllTypes()` で網羅 (schema/json/README.md:7)。
- `Collection` (collection.go:14-20) は `byID/idsByName/idsByType/idsByPath` + RWMutex。パッケージは序序を持たず ID で一意。

### 3.3 Cataloger 設計 (directory / image / package / 登録機構)
- **Cataloger インターフェース** (syft/pkg/cataloger.go:13-17): `Name() string` と `Catalog(context.Context, file.Resolver) ([]Package, []artifact.Relationship, error)` の 2 メソッドのみ。Cataloger は「ファイル解決器」だけを見て動作し、イメージ/ディレクトリの違いはResolver 実装差。
- **generic フレームワーク** (syft/pkg/cataloger/generic/cataloger.go): ほぼ全 Cataloger は `generic.NewCataloger(name)` の流れるインターフェースで組み立てる。要求 (requesters) = `WithParserByGlobs / WithParserByPath / WithParserByMimeTypes / WithParserByMediaType` (cataloger.go:62-137)。後処理 (processors) = `WithProcessors / WithResolvingProcessors` (cataloger.go:139-151)。`WithChecks` で事前検証も。`Parser` 型は `func(ctx, file.Resolver, *Environment, file.LocationReadCloser) ([]Package, []Relationship, error)` (generic/parser.go:16)。
- **具合例**: alpine は `NewDBCataloger = generic.NewCataloger("apk-db-cataloger").WithParserByGlobs(parseApkDB, pkg.ApkDBGlob).WithProcessors(dependency.Processor(...))` (syft/pkg/cataloger/alpine/cataloger.go:13-16)。ディレクトリ/イメージ両方を `**/lib/apk/db/installed` グロブで解決できるため同一 Cataloger で済む。
- **堅牢性**: `Cataloger.Catalog` はパーサ内・プロセッサ内の panic を `recover` し、1 ファイルの不正で SBOM 全体を落とさない (generic/cataloger.go:231-266)。パース失敗は `unknown.New(location, err)` として unknowns に記録。並列は `sync.Collect` + `ExecutorFile`。
- **タグ体系** (syft/cataloging/pkgcataloging/tags.go): `installed`(実インストール) / `declared`(宣言のみ) / `image` / `directory` / `package` / `os` / `language` / `deprecated`。エコシステム名 ("apk","rpm","python" 等) もタグ。
- **登録機構** (internal/task/package_tasks.go:68 `DefaultPackageTaskFactories()`): `[]factory` の **静的ハードコードリスト**。`newSimplePackageTaskFactory` 56 件 + 設定注入の `newPackageTaskFactory` 11 件 = 計 67 エントリ (うち DeprecatedTag 4 件: dotnet deps/PE・php pecl・nix store)。**動的プラグイン/init 自己登録は存在しない**。重複 task 名は `Factories.Tasks` がエラー化 (factory.go:16-40)。
- **task 化**: `NewPackageTask` が Cataloger を `task.Task` ラップ。Task は name + selectors(strset: 名前+全タグ) を持つ (internal/task/task.go:32-65)。
- **選択 (directory/image 自動切替)**: `CreateSBOMConfig.makeTaskGroups`→`selectTasks`→`allPackageTasks`+`fileTasks`→`task.SelectInGroups` (create_sbom_config.go:186-327)。既定タグは `findDefaultTags(src)` がソース種別で決定 (create_sbom_config.go:478-489): Image/OCIModel → `[image, file]`、File/Directory → `[directory, file]`、Snap → `[installed, file]`。ユーザ選択は `WithCatalogerSelection` (名前/タグの追加・除去・部分選択)。
- **タスクグループ順序** (makeTaskGroups, create_sbom_config.go:186-245): 先頭に environmentTasks (Linux リリース特定) → [全 pkg tasks + file tasks] → scope → relationships → unknowns → osFeatureDetection。**グループ間は直列、グループ内タスクは並列**。並列度は `setContextExecutors` (create_sbom.go:143-167): 0 で NumCPU*4、1(の意図)は直列、負値は無制限。

### 3.4 ソース抽象 (`syft/source`)
- `Source` (source.go:16-21): `Identifiable` + `FileResolver(Scope)(file.Resolver,error)` + `Describe() Description` + `io.Closer`。`Description.Metadata` の具體型 (ImageMetadata/DirectoryMetadata/FileMetadata/OCIModelMetadata/SnapMetadata, description.go) が既定タグ選択を駆動 (3.3 参照)。
- イメージは `stereoscopesource/` (anchore/stereoscope 使用)、ディレクトリは `directorysource/`。`sourceproviders/` が参照文字列からプロバイダを推定 (go-collections のタグ付き値, ImageTag="image": image_source_provider.go:12,55)。

### 3.5 SBOM モデル (`syft/sbom/sbom.go`)
- `SBOM{Artifacts, Relationships, Source, Descriptor}` (sbom.go:15-20)。`Descriptor{Name, Version, Configuration any}` はツール本体 + 実行時設定の監査証跡 (Configuration は configurationAuditTrail, create_sbom.go:56-65)。
- `Artifacts` (sbom.go:22-31): `Packages *pkg.Collection` + FileMetadata/FileDigests/FileContents/FileLicenses/Executables/Unknowns (全て `map[file.Coordinates]...`) + `LinuxDistribution *linux.Release`。
- `Relationships []artifact.Relationship` (From/To/Type)。`RelationshipsSorted` 等は非推奨で `relationship.Index` を推奨 (sbom.go:39-40,79-80)。

### 3.6 SBOM フォーマット出力 (`syft/format`, `syft/sbom/format.go`)
- 共通インターフェース (format.go:16-31): `FormatEncoder{ID() FormatID; Aliases() []string; Version() string; Encode(io.Writer, SBOM) error}`、`FormatDecoder{Decode(io.Reader)(*SBOM,...); Identify(io.Reader)(FormatID,string)}`。
- レジストリ (format/encoders.go:32-192): syft-json, table, text, purls, github, cyclonedx-xml, cyclonedx-json, spdx-json, spdx-tag-value, (template は TemplatePath 設定時)。SPDX/CycloneDX は `SupportedVersions()` を巡回し encoder を複数構築。`-o` 形式・`-o name=file` 複数出力・format 間 convert (decoders) に対応。
- **syft-json** (format/syftjson/): 出力 ID `syft-json` (aliases `json`,`syft`)。内部モデル `Document{artifacts, artifactRelationships, files, source, distro, descriptor, schema}` (model/document.go:17-25)。フィールド順依存: `schema` ブロックは**必ず末尾** (格式識別が tail read 依存: document.go:8-11)。`Encoder.Version() = internal.JSONSchemaVersion` (encoder.go:56-58)。Pretty オプションあり。Schema URL は `raw.githubusercontent.com/anchore/syft/main/schema/json/schema-<ver>.json` (to_format_model.go:48)。
- **SPDX**: versions 2.1/2.2/2.3 (既定 2.3)。JSON のみ 3.0 追加。ID `spdx-json` / `spdx-tag-value` (internal/spdxutil/versions.go:7-30)。lib は `github.com/spdx/tools-golang v0.6.0-rc4`・`github/go-spdx/v2`。
- **CycloneDX**: JSON 1.2-1.7 (既定 1.7)、XML 1.0-1.7。ID `cyclonedx-json`/`cyclonedx-xml` (internal/cyclonedxutil/versions.go:20-51)。lib は `CycloneDX/cyclonedx-go v0.12.0`。
- **purl / cpe / github**: PURL 一覧・CPE 一覧・GitHub 依存 JSON の軽量出力も提供。

### 3.7 syft-json スキーマのバージョン管理 (schema/json/README.md + internal/constants.go)
- 単一定数 `internal/constants.go` の `JSONSchemaVersion = "16.1.11"` (constants.go:6)。encoder・schema URL・`syft version` の SchemaVersion 出力 (cli/cli.go:64-66) 全てこれを参照。
- **SchemaVer** (`MODEL.REVISION.ADDITION`, README.md:15-21): MODEL=後方互換なしの破壊、REVISION=一部過去データと非互換、ADDITION=全過去データと互換。SemVer とは別。
- **原則: 公開後は不変** (README.md:37): 一度リリースした schema ファイルは削除も変更も禁止。全版を `schema/json/schema-<ver>.json` に保管 (1.0.0〜16.1.11 実在)。追加は新版のみ。唯一の例外は `description` のみの修正で、フィールド/型/enum/required/$ref が不変の場合 (README.md:39-49)。
- **生成**: `make generate-json-schema`。既存版と一致すれば no-op、不一致なら error で version bump を促す。整合検査 `make check-json-schema-drift`。入力は ① JSONSchemaVersion 定数 ② model/document.go の Document 構造 ③ `internal/sourcemetadata`・`internal/packagemetadata` の生成済み `AllTypes()` (README.md:5-7)。
- 現行 `schema-latest.json` の `$id = anchore.io/schema/syft/json/16.1.11/document`・`$schema = draft/2020-12` (schema-latest.json:2-3)。16.1.0-16.1.11 は全ていずれもメタデータ型追加 (ADDITION) で changelog は constants.go:9-20 に明記。
- 新 `pkg.*Metadata` 追加時は Cataloger + integration テスト + 新 schema 生成が必要 (README.md:23-27)。

### 3.8 CLI 構造 (`cmd/syft`, cobra + anchore/clio)
- `main.go`: version/buildDate/gitCommit/gitDescription は ldflags 注入・既定 `NotProvided` (main.go:15-20)。`main.go:4` で `modernc.org/sqlite` を blank import (カタログ用)。
- `cli/cli.go:32-62`: root = scan のエイリアス。サブコマンド: `scan`(root 同等), `packages`(scan の別名), `cataloger`(info/list), `attest`, `convert`, `version`(clio.VersionCommand + schemaVersion), `config`(clio.ConfigCommand), `login`(crane の auth コマンド流用)。
- `cataloger_info.go` / `cataloger_list.go`: 埋め込み `capabilities.yaml` から Cataloger の capabilities (license/dependency/file listing/integrity hash 等) を一覧・詳細表示 (capabilities.yaml 例: alpine/capabilities.yaml)。MANUAL で ecology+capabilities、AUTO-GENERATED で selectors/parsers/metadata_types/json_schema_types。
- `attest`: SBOM を in-toto attestation  predic te として外部 **cosign** バイナリでイメージレジストリへ登録 (commands/attest.go:104-128,205-236)。keyless (sigstore/fulcio) 対応。cosign 未インストールならエラー。= Syft は cosign を**外部実行**し署名機能は内蔵しない。
- 設定は anchore/clio + fangs (YAML/env/flag)。`update` コマンドは DB/CLI 自己更新。

## 4. 依存関係とサプライチェーン
- **Anchore エコシステ同一組織ライブラリ** (go.mod:14-25): clio/fangs (CLI・設定), go-logger, go-collections, go-homedir, go-sync (並列プリミティブ), go-rpmdb, go-macholibre (Mach-O), packageurl-go, stereoscope (イメージ層解析), bubbly (TUI), go-version。
- **SBOM コア lib**: CycloneDX/cyclonedx-go v0.12.0, spdx/tools-golang v0.6.0-rc4, github/go-spdx/v2, anchore/packageurl-go, invopop/jsonschema。
- **イメージ/OCI/アーカイブ**: google/go-containerregistry v0.22.1, diskfs/go-diskfs, mholt/archives, opencontainers/*, containers/*, docker/cli, go.podman.io/image (go.mod:5-101)。
- **ML/AI**: gpustack/gguf-parser-go (GGUF モデル)。**DB**: modernc.org/sqlite (Pure-Go)。
- **依存の広がり**: direct ~100、indirect は AWS/GCP SDK・grpc・otel e.t.c. まで巨大 (go.mod:110-351)。主原因は go-getter (go.mod:57) と go-containerregistry 周り。**バイナリ体積・サプライチェーン露出は大きい**。library import は stereoscope 等を巻き込む。
- **モジュール衛生**: go.mod:353-357 に `retract` (v1.25.0=replace 混在で API 利用者を混乱させる, v0.53.2/v0.53.1=誤ライセンス/誤公開)。公開物への配慮が読み取れる。
- **SBOM/attestation サプライチェーン**: リリースは SBOM 生成 → cosign で in-toto attestation (→ keyless sigstore)。quill で macOS notarize (.goreleaser.yaml:38)。上流は Syft 自身が SBOM/attestation を「出す側」でもある。
- **自動更新・解析**: dependabot.yml (gomod + github-actions, weekly・cooldown 7d・hand-picked ignore: aquasecurity/go-pep440/go-version・hashstructure semver-major は artifact ID 変動を嫌い凍結, dependabot.yml:19-26)。`zizmor.yml` (GitHub Actions セキュリティ静审)、`workflows/codeql.yaml` (CodeQL)、`validate-github-actions.yaml`。

## 5. ビルド・リレーズ構成
- **Go 1.26.8 必須** (go.mod:3)。**CGO_ENABLED=0・静的リンク** (.goreleaser.yaml:10,23)。
- **GoReleaser v2** (.goreleaser.yaml): linux = amd64/arm64/ppc64le/riscv64/s390x (tags: containers_image_openpgp, exclude_graphdriver_btrfs, goreleaser.yaml:18)、darwin = amd64/arm64 (quill sign/notarize)。ldflags で version/gitCommit/buildDate/gitDescription 注入 (goreleaser.yaml:20-27)。prerelease: auto。
- **ツールバージョン管理**: `.binny.yaml` (cooldown 7d) + `.make/` モジュール。anchore/go-make 継承で binny/chronicle/cosign/golangci-lint/goreleaser/quill/syft/task/gh を PIN。syft 固有: yajsv (スキーマ検証), oras (fixture cache アップロード), yq (fixture メタデータ) (.binny.yaml:8-29)。
- **Makefile** は `.make` モジュールへ委譲 (`go run -C .make`, Makefile:1-18)。スキーマ生成 (`make generate-json-schema`)・`make check-json-schema-drift`・snapshot/test も全て .make 経由。
- **Taskfile.yaml** (go-task)・`.golangci.yaml` (lint)・`.chronicle.yaml` (changelog 自動生成)・`.bouncer.yaml` (脆弱性 façade)、`artifacthub-repo.yml`。
- **コンテナ**: Dockerfile / Dockerfile.debug / Dockerfile.nonroot / Dockerfile.debug-nonroot (非 root 実行用)。
- **テスト**: snapshot は `gkampitakis/go-snaps` (go.mod:43)、integration は gold ファイル (`cmd/syft/internal/test/integration/`)。

## 6. 拡張点
1. **Cataloger 追加 (上流)**: `pkg.Cataloger` を実装 (通常は `generic.NewCataloger(name).WithParserByGlobs/ByPath/ByMimeTypes/ByMediaType` + `Parser` 関数 + optional `WithProcessors`)。`internal/task/package_tasks.go:DefaultPackageTaskFactories()` に 1 行追加 (tag 指定)。`capabilities.yaml` 追加。新しいメタデータ型なら `internal/packagemetadata` の `AllTypes()` 再生成 + schema bump + `cmd/syft/internal/test/integration/catalog_packages_cases_test.go` にケース追加 (schema/json/README.md:23-27)。**閉じた静的登録なので fork はこのファイルを編集する必要がある**。
2. **Library コンシューマ**: `syft.CreateSBOM` + `CreateSBOMConfig`。`WithCatalogers(...CatalogerReference)` でユーザ Cataloger を常時/タグ選択対象として追加 (create_sbom_config.go:170-180)、`WithoutCatalogers()` で全既定を落としてユーザ分のみ、`WithCatalogerSelection` でタグ/名の追加・除去・部分選択 (create_sbom_config.go:156-160)。**これがユーザ独自エコシステムを Syft に差し込む公式の窓口**。
3. **出力フォーマット追加**: `sbom.FormatEncoder`(+必要なら `FormatDecoder`) を実装し `syft/format/encoders.go` の `Encoders()` に登録 (encoders.go:56-74)。syft-json ライクな独自 schema を持つ場合、document モデル + `schema/json/schema-<ver>.json` + `internal/constants.go` bump は出版社の責任。
4. **ソース追加**: `source.Source` 実装 + `sourceproviders/` にプロバイダ登録 (image_source_provider.go 参照)。
5. **カスタムメタデータ型**: `pkg.Package.Metadata` に入れる具体型を `internal/packagemetadata`・`sourcemetadata` の `AllTypes()` に登録 (スキーマ/JSON 変換に載る)。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)
- SECURITY.md より: セキュリティ更新は**最新リリースのみ**。報告は security@anchore.com (緊急度 Critical/High/Medium/Low を明記)。
- **Trust boundary 明示** (SECURITY.md:18-36): Syft は「コンテンツをスキャンして SBOM を作る」ツールであり「悪意あるコンテンツをスキャンする」ツールではない。lock ファイル/RPM/DEB DB 改変・悪意アーカイブのスキップ・自己変更システムによる誤検知・非検知は**セキュリティ脆弱性と見なさない**。
- **スコープ内**: Syft 実行ホスト/オペレータへ危害を与えるもの — 一時領域永久枯渇、悪性産物をスキャンした際の任意コード実行、環境/設定ファイルの秘密がログ/SBOM に漏洩、想定外パスへの directory traversal (SECURITY.md:30-36)。
- 実装面の防御 (コードから確認): パーサ/プロセッサの panic recover (generic/cataloger.go:231-266)、不正ファイルを unknowns に隔離。ただし上流自身が「データ混乱」を非脆弱性と宣言しているため、**信頼できない入力に対するセキュリティコントロールとしては使わないこと**。
- CodeQL・zizmor・dependabot により CI 静的解析と依存更新を継続 (第 4 章)。

## 8. LunaLabs での評価 (採否・方式・リスク)
- **採否: 採用 (ただし「全面的な自前再実装」は非推奨)**。Syft は Apache-2.0 (permissive) で、かつこのリポジトリ (CometOS/Bang!/Lang を抱える LunaLabs/Alice) に対して「ビルド産物・独自ディストロ・独自ランタイムの SBOM 生成」という明確な用途がある。
- **推奨方式 (優先度順)**:
  1. **バイナリ/コンテナとして利用** (非 root イメージ Dockerfile.nonroot あり)。CI で `syft <artifact> -o cyclonedx-json/spdx-json/syft-json` を叩き SBOM を吐く。最小の統合コスト・最大の網羅性。
  2. **Go ライブラリ埋込** (`import "github.com/anchore/syft/syft"`)。`CreateSBOMConfig.WithCatalogers(...)` で LunaLabs 独自エコシステム (Lang の独自パッケージ形式・CometOS の独自 pkg DB・Bang! の依存マニフェスト) の Cataloger を**追加**すれば Syft の全基盤 (source/format/task/purl/cpe) を再利用できる。最も効く拡張点。
  3. SBOM 相互変換 (format↔format) が必要なら `format.decoders` + `convert` コマンドをそのまま利用。
- **リスク/留意点**:
  - 依存ツリーが巨大 (AWS/GCP SDK 等 indirect)。library import は binary size・ビルド時間・サプライチェーン面を拡大。standalone generator を書くなら依存は CycloneDX-go / spdx-tools-golang 程度に絞れる。
  - スキーマ運用の規律: fork する場合 `internal/constants.go` の JSONSchemaVersion 管理・「公開 schema は不変」・`make generate-json-schema` 整合を守らないと SBOM 互換が壊れる。
  - Go 1.26.8 要求。ビルド環境を合わせる必要。
  - attestation は外部 cosign 依存 (cosign 無しでは `syft attest` 不可)。
  - **信頼境界**: SBOM をセキュリティゲートの入力にする場合、Syft は「データ混乱」を非脆弱性と宣言している点を理解した上で、別途 validation を重ねること。
- **総評**: SBOM「生成」能力は買う価値が高い。SBOM「モデル・フォーマット変換・source/resolver」もパターンとして良質で流用可。逆に個別エコシステムの parser だけが要るなら Syft 全体は過重。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)
上流コードはコピーせず file:line 参照と**構造の要約のみ**で再設計する前提。「再実装して十分な価値が出る=小さく明確」なものだけを選ぶ。

1. **`syft/pkg.Package` 詳細モデル + `syft/pkg.Type`/PURL/CPE マッピング** (package.go, type.go)。「パッケージ同一性=フィールドハッシュ ID」「Type↔PURL 変換」「Metadata は any」という設計は小さく自己完結し、LunaLabs 独自 SBOM の中核として clean-room 化しやすい。(package.go:19-52, type.go:14-109)。
2. **syft-json document のサブセット** (format/syftjson/model/document.go)。Document{artifacts, artifactRelationships, files, source, distro, descriptor, schema} はコンパクト。CycloneDX/SPDX 互換の JSON を吐く最小 generator として clean-room 候補。
3. **generic Cataloger フレームワークのパターン** (generic/cataloger.go: requesters(globs/path/mimetype/mediatype)+parsers+processors+checks, panic recover)。**ライブラリ機能そのものではなく「設計パターン」を模倣**して LunaLabs の cataloger runner を小規模に作る価値あり。
4. **`sbom.SBOM` 中間表現 + artifact.ID/Relationship の粒度設計** (sbom/sbom.go, syft/artifact/)。format 非依存の中間モデルは SBOM ツールの背骨。
- **clean-room 非推奨 (既存 lib を vendoring/利用せよ)**: SPDX/CycloneDX encoder・decoder (spdx/tools-golang・cyclonedx-go を直接使用が妥当)、イメージ层解析 (stereoscope)、40+ エコシステム parser (網羅性が必要なら Syft 本体を使う)。
- **再利用価値が高い他ツリー** (流用参照として記録): `file.Resolver` 抽象 (syft/file/)、source scope 制御 (syft/source/scope.go)、configurationAuditTrail による SBOM 内への設定監査証跡記録 (create_sbom.go:56-65)。

## 出典 (URL・commit・ファイルパス)
- URL: https://github.com/anchore/syft・https://oss.anchore.com/docs/guides/sbom/
- commit: 33419c8f397e8e3ec1df9570c10c320a67fd2bc5 (branch main)・schema 16.1.11
- LICENSE / README.md / SECURITY.md / go.mod / go.sum (retract)
- syft/create_sbom.go / syft/create_sbom_config.go / syft/get_source.go
- syft/sbom/sbom.go / syft/sbom/format.go
- syft/pkg/package.go / syft/pkg/type.go / syft/pkg/collection.go / syft/pkg/cataloger.go
- syft/pkg/cataloger/generic/cataloger.go / syft/pkg/cataloger/generic/parser.go
- syft/pkg/cataloger/alpine/cataloger.go / syft/pkg/cataloger/alpine/capabilities.yaml
- syft/pkg/cataloger/capabilities.go
- syft/cataloging/pkgcataloging/tags.go / syft/cataloging/pkgcataloging/cataloger_reference.go
- internal/task/package_tasks.go / internal/task/task.go / internal/task/factory.go
- internal/constants.go
- syft/source/source.go / syft/source/description.go / syft/source/stereoscopesource/image_source_provider.go
- syft/format/encoders.go / syft/format/syftjson/encoder.go / syft/format/syftjson/to_format_model.go / syft/format/syftjson/model/document.go
- syft/format/internal/spdxutil/versions.go / syft/format/internal/cyclonedxutil/versions.go
- schema/json/README.md / schema/json/schema-latest.json
- cmd/syft/main.go / cmd/syft/cli/cli.go / cmd/syft/internal/commands/attest.go
- .goreleaser.yaml / .binny.yaml / Makefile / .github/dependabot.yml / .github/zizmor.yml

## 確信度 (high/medium/low) と未検証事項
- 確信度: **high** (ライセンス・version commit・中核構成・format version・schema version 管理・CLI 構成・build config は全て原ファイル実読で確認)。
- 未検証 / 未カバー (推測で埋めていない):
  - **正確なツールリリース version 文字列** — main.go は ldflags 注入でソース非埋込のため「16.1.11 (schema) + commit hash」で識別。`git tag` は本タスクの git 制約で未使用。
  - 個別 40+ エコシステム parser の**内部実装** (alpine と generic のみ代表的確認)。他は capabilities.yaml・登録行で存在と役割を確認したのみ。
  - `internal/task/selection.go` / `expression.go` / `symbols.go` / `relationships.go` の選択式セマンティクス詳細 (名前/タグベース選択の骨格は確認、CEL 的式の詳細は未追跡)。
  - stereoscope による containers-storage・Windows/macOS 固有の source 分岐の詳細。
  - `internal/licenses` (license scanner) のアルゴリズム詳細 — capability 名 `license` の存在のみ確認。
  - attest の end-to-end (cosign 実行・keyless フロー) — CLI 層の記述のみ。
  - 性能・ベンチマーク・実測バイナリサイズ。
  - Wave 2 の LunaLabs 側の具体的実装コスト見積 (本レポートは Syft 側解析に限定)。

## 次アクション
1. ライブラリ埋込の初期検証: `go get github.com/anchore/syft` + `syft.CreateSBOM` で CometOS/Bang の 1 ディレクトリをスキャン → `-o cyclonedx-json`/`syft-json` の出力確認 (別 worker または次ターン)。
2. LunaLabs 独自エコシステム (Lang パッケージ形式・CometOS pkg DB・Bang! manifest) 用 `pkg.Cataloger` を `generic.NewCataloger` で試作し、`WithCatalogers` で差し込めるか検証 (=拡張点 2 の実地確認)。
3. Go 1.26.8 対応と巨大間接依存 (go-getter/AWS/GCP) が LunaLabs のビルド・頒布に与える影響を、バイナリのみ利用 vs library import で比較採点。
4. clean-room 候補 (第 9 章 1/2/4) について Wave 2 で必要最小の定義 (Package モデル + syft-json subset 中間表現) を設計起票。SPDX/CycloneDX encoder は vendoring 方針で確定とする。
5. 本レポートを Supervisor [asagiri](agents/list/asagiri.md) が統合し `projects/software/oss5/reports/` に配置後、`SYF-A1` タスクの採否フィードバックを待つ。


