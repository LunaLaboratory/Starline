# GRP-A1 Grype 解析・分析・リバースエンジニアリング・評価
- カテゴリ: A (解析・分析・リバースエンジニアリング・評価)
- 対象: grype@v6 DB schema model=6 / commit e3e89ac36773fa93f64dfe4be7ebc9395a4ec6ea / https://github.com/anchore/grype
- 実施日: 2026/10/10 (clone・解析)
- 実行者: GRP-A1 subagent (Supervisor: asagiri v1)
- clone: default branch `main` / HEAD commit `e3e89ac36773fa93f64dfe4be7ebc9395a4ec6ea` (shallow `--depth 1`) / clone日時 2026-10-10 (JST)

## 要約 (3行以内)
- Grype は Anchore 製の Go 実装コンテナ/ファイルシステム/SBOM 脆弱性スキャナ。Apache-2.0。モジュール `github.com/anchore/grype`、`go.mod` の go 指示子は `1.26.8`、SBOM 生成に Syft v1.54.1 を依存。
- 中核は「Handle+Blob」パターンの SQLite 脆弱性 DB (現行スキーマ `vulnerability.db`、model=6/revision=1/addition=10) と、パッケージ種別でdispatchされる 16 個の matcher。distro/language/stock(CPE) の3系統で package→脆弱性を突合する。
- 拡張は matcher 実装 (`match.Matcher`) と `NewDefaultMatchers` 登録、presenter/format 追加、`pkg.Provide` の source 追加、DB build の processor/transformer 追加が公式な窓口。クリーンルームリライト候補は version 比較器・constraint 評価・Handle+Blob ストア層。

## 1. ライセンス (LICENSE ファイル実読・SPDX ID を正確に)
- LICENSE ファイルを実読。 Apache License, Version 2.0 (2004年1月) の全文 (定義〜第9条+APPENDIX の boilerplate 雛形)。
- **SPDX ID: `Apache-2.0`**。 README のバッジ表記 (`License: Apache 2.0`) および goreleaser の nfpm/homebrew `license: "Apache 2.0"` と一致。
- ロゴは CC BY 4.0 (README 末尾の RDFa メタデータ)、ただしロゴは本コードベースの再配布物ではない。 依存ライブラリの license 網羅は `go.mod`/vendor 依存で今回は未実施 (依存 LICENSE は個別確認が必要)。
- 派生著作物への要件は第4条 (LICENSE コピー保持・変更ファイルの注記・NOTICE 保持) のみで、strong copyleft 的な制約は無し。LunaLabs での組み込み制約は小さい。

## 2. モジュール構成
ルート (`github.com/anchore/grype`)。`test/` `schema/` `templates/` `.make/` は補助。主要ディレクトリ:
- `cmd/grype/` — CLI エントリ。 `main.go` (ldflags で version 等を注入、既定 `internal.NotProvided`)、`cli/` (clio/cobra 組み立て)、`cli/commands/` (root/db/completion/explain)、`cli/options/` (Grype/Database/Match 等の設定)、`cli/ui/` (進捗 UI)。
- `grype/` — コアライブラリ。 `vulnerability_matcher.go` (突合オーケストレーション)、`load_vulnerability_db.go` (DB ロード)、`lib.go`、`match/` (Match/Matches/Ignore・Matcher インターフェース)、`pkg/` (Syft 由来パッケージモデル+qualifier)、`version/` (版比較)、`search/` (criteria), `presenter/` (table/json/sarif/cyclonedx/template/explain)、`distro/`, `vulnerability/`, `vex/` (OpenVEX/CSAF)。
- `grype/matcher/` — 種別 matcher 実装と `internal/` (共有ロジック: distro/language/cpe/eol/ignores/only_*フィルタ、`result` パッケージ)。
- `grype/db/v6/` — 現行 DB スキーマ・ストア・プロバイダ・distribution・installation・diff・build。 `v5/` はレガシー (後述)。
- `internal/` — bus/log/redact/format/schemaver 等の横断関心事。
- 補助: `.goreleaser.yaml`, `Makefile` (`.make/` に委譲)、`Dockerfile*`, `install.sh`, `llms.txt`, `schema/`(JSON schema), `test/`(e2e/integration fixture)。

主要ファイルの関係 (file:line で参照):
- 依存関係の入口: `go.mod:3` (go 1.26.8)。
- バージョン注入: `cmd/grype/main.go:15` (`version/buildDate/gitCommit/gitDescription = internal.NotProvided`)。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.1 脆弱性 DB の構造 (Handle + Blob パターン)
- **ファイル/スキーマ**: DB ファイル名は `vulnerability.db` (`grype/db/v6/db.go:67`)。 既定スキーマは `db.DefaultSchemaVersion` → `grype/db/v6` の `ModelVersion` (`grype/db/default_schema_version.go:1`, `cli.go:133` は `v6.ModelVersion` を "Supported DB Schema" として表示)。
- **バージョン番号**: `grype/db/v6/db.go:21` に `ModelRevision`... 実体は `ModelVersion=6 / Revision=1 / Addition=10` (同 `db.go:16-27`)。 コメントにスキーマ変更履歴 (6.0.0 初期〜6.1.10 で KEV/EPSS/channel/fix detail/Unaffected/CWE/advisory ID/EOL/RpmArch→Architecture/ArchitectureAlias/GoImports/SSVC を追加) が明文化されている。 セマンティクスは SchemaVer (model=破壊的, revision=一部非互換の恐れ, addition=後方互換)。
- **アクセス層**: SQLite を **pure-Go ドライバ** `github.com/glebarez/sqlite` 経由で使用 (CGO 不要、`cmd/grype/main.go:4` の blank import、`.goreleaser.yaml` で `CGO_ENABLED=0`)。ORM は **GORM v2** (`go.mod:77`)。 接続は `gormadapter.Open` (`grype/db/v6/db.go:169`, `db/internal/gormadapter/open.go`)。 読み取りはバッチsize 300 (`db.go:74`, SQLite の SQL 変数上限 999 配慮)。
- **モデル一覧**: `grype/db/v6/models.go:33` (`Models()`) が全テーブルを列挙。 検索系テーブル (+ `Blob` への `blob_id` 外部参照) と、JSON を保持する `blobs` テーブル (`Blob{ID, Value}`, `models.go:75`) の二層構成:
  - 非ドメイン: `db_metadata` (build_timestamp, model, revision, addition) — `DBMetadata`, `models.go:91`。
  - データ出所: `providers` — 上流取得子 (Vunnel 等) の ID/version/processor/date_captured/input_digest。`Provider`, `models.go:107`。
  - 脆弱性: `vulnerabilities` (`VulnerabilityHandle`: name, status, published/modified/withdrawn, provider_id, blob_id) `models.go:172`、`vulnerability_aliases` (`VulnerabilityAlias`: name↔alias 上流名) `models.go:265`。
  - パッケージ: `affected_packages` (`AffectedPackageHandle`) / `unaffected_packages` (`UnaffectedPackageHandle`) — `models.go:366/397`。 共通 `packageHandle` (`models.go:277`) は vulnerability_id / operating_system_id / package_id / blob_id を保持。 `operating_systems` (`OperatingSystem`: name, release_id, major/minor/label, codename, channel, eol_date, eoas_date) `models.go:557`、`operating_system_specifier_overrides` `models.go:667`。 `packages` (`Package`: ecosystem, name, CPEs 多対多) `models.go:428`、`package_specifier_overrides` `models.go:530`、`architecture_aliases` `models.go:543`。
  - CPE: `affected_cpes` (`AffectedCPEHandle`) / `unaffected_cpes` (`UnaffectedCPEHandle`) `models.go:788/818`、`cpes` (`Cpe`: part/vendor/product/edition/... 列持ち) `models.go:848`、 join の `package_cpes` `models.go:917`。
  - 装飾 (decorator): `known_exploited_vulnerabilities` (KEV) `models.go:928`、`epss` + `epss_metadata` `models.go:962`、`cwes` `models.go:975`、`ssvc` `models.go:994`。
- **Handle + Blob の意味**: 検索は正規化されたインデックス列 (name/ecosystem/cpe/os/vuln_id) で行い、可変長でスキーマが発展する Rich な中身 (version range と constraint 文字列、severity/CVSS、aliases/CVEs、references、KEV/EPSS 詳細) は `blobs.value` の JSON (`VulnerabilityBlob` / `PackageBlob`) に退避。 これにより検索インデックスを安定させつつ payload を拡張できる。 blob は `xxh64` ダイジェストで重複排除 (`models.go:80`)。 fix 情報や architecture/rootio/goimports などの package qualifier は `PackageBlob` 側に載る。
- **ストア API**: `Reader` は各ストア reader の合成 (`db.go:84-97`)。 検索実体は `GetAffectedPackages/GetUnaffectedPackages/GetAffectedCPEs/GetUnaffectedCPEs/GetVulnerabilities/GetOperatingSystems` 等。

### 3.2 matcher の設計 (stock / distro / language 別)
- **契約**: `match.Matcher` インターフェース (`grype/match/matcher.go:12-21`)。 `PackageTypes() []syftPkg.Type` / `Type() MatcherType` / `Match(vp vulnerability.Provider, p pkg.Package) ([]Match, []IgnoreFilter, error)`。 matcher は panic しても致命扱いに包めて安全に呼ばれる (`grype/vulnerability_matcher.go:290` `callMatcherSafely`)。
- **登録と dispatch**: `grype/matcher/matchers.go:38` `NewDefaultMatchers` が 16 matcher を返す: `dpkg, ruby, python, dotnet, rpm, java, javascript, apk, golang, msrc, portage, rust, hex, stock, bitnami, pacman`。 dispatch は `newMatcherIndex` (`vulnerability_matcher.go:498`) で `syftPkg.Type → []match.Matcher` の索引を構築し、**stock matcher は type 未定義の package の既定 (fallback)** として分離 (`vulnerability_matcher.go:213`)。
- **3系統の設計思想**:
  - **language (言語エコシステム)** — `internal.MatchPackageByLanguage` (`grype/matcher/internal/language.go:16`)。 ecosystem/language + package name (+ `PackageSearchNames` で別名展開) + version で DB 検索。 unknown version はスキップ (`language.go:17`)。 顕示録 (`disclosures`) と非影響 (`unaffected`, NAK) を取得し `disclosures.Remove(unaffected)` で NAK を除外 (`language.go:54`)。 非影響は IgnoreRule (`UnaffectedPackageEntry`) として後段の位置ベース ignore に供給。
  - **distro (OS ディストロ)** — `grype/matcher/apk/matcher.go:47` が典型。 distro フィードを**権威 (authority)** とし、NVD/CPE は「フィードが沈黙する箇所のみ」で補完 (`apk/matcher.go:57-63`)。 上流 (origin) パッケージも検索し `markIndirect` で `ExactIndirectMatch` に (`apk/matcher.go:99,195`)。 NAK (`< 0`) は match を作らず ignore のみ (`apk/matcher.go:66-69,109-138`)。 rpm (`rhel_eus`/`almalinux` 等)・dpkg (ubuntu ESM)・portage・pacman もほぼ同型で `internal` 共有関数を利用。
  - **stock (CPE 汎用)** — `grype/matcher/stock/matcher.go:33` は `internal.MatchPackageByEcosystemAndCPEs` に委譲 (`cfg.UseCPEs` で CPE 探索の有無)。 ecosystem 名と CPE の両面で当たり、CPE は `cpe.Attributes` の列インデックスから引く。
  - 特殊系: `msrc` (Microsoft 製品, KB/Windows Update), `bitnami` (Bitnami パッケージ), `portage` (Gentoo)。
- **突合オーケストレーション**: `grype/vulnerability_matcher.go`。
  - `FindMatchesContext` (`:99`) → `findDBMatches` (`:144`) → `searchDBForMatches` (`:205`)。
  - パッケージごとに type 索引から matcher を選び `Match` を実行 (`:235-244`) → 結果に **explicit ignore** (DB の match exclusion + ハードコード補正) を適用 (`:257` `match.ApplyExplicitIgnoreRules`) → 集約 → matcher 提供の `IgnoreFilter` を位置/名前/CVE で索引化して適用 (`:276` `ApplyIgnoreFilters`) → 重複除去 (`match.NewMatches`)。
  - 任意で `NormalizeByCVE` (非 CVE ID を CVE に正規化) (`:161-174`)。
  - その後 `findVEXMatches` (OpenVEX/CSAF) (`:300`)、`FailSeverity` 判定 (`:132`)。 EOL ディストロ追跡 (`:223,727`)。

### 3.3 パッケージ→脆弱性の突合フロー (下位層)
- matcher は直接 SQL を叩かず `result.Provider.FindResults(criteria...)` (`grype/matcher/internal/result/provider.go:38`) を使う。
- `search.CriteriaIterator` が criteria 集合を**直積展開** (例: package 名の別名分) し、各展開を `vulnerability.Provider.FindVulnerabilities` に投げる (`result/provider.go:41`)。
- `vulnerabilityProvider.FindVulnerabilities` (`grype/db/v6/vulnerability_provider.go:229`):
  1. `search.ValidateCriteria` → `newSearchQuery(criteriaSet)` で criteria を `searchQuery{pkgSpec, osSpecs, vulnSpecs, cpeSpec, versionMatcher, unaffectedOnly}` に解析 (`:237`)。
  2. `fetchAndProcessPackages` (`:272`) — `unaffectedOnly` で affected/unaffected を切替。 affected は `GetAffectedPackages` 後に `filterAffectedPackageVersions` (version constraint で絞る) (`:302`)、`processAffectedPackageHandles` で `vulnerability.Vulnerability` 化 (`:308`)。
  3. `fetchAndProcessCPEs` (`:400`) — CPE spec がある場合。同上。
  4. 結合後 `filterVulnerabilities` (`:452`) が version 以外の残 criteria をメモリ上で適用 (`VersionConstraintMatcher` はDB詠め替え済でスキップ) (`:455`)。
- OS 未ヒットは `ErrOSNotPresent` として無害化 (`:349`)。

### 3.4 version / constraint の比較方法
- **バージョン表現**: `version.Version{Raw, Format, Config}` + format ごとの `Comparator` を遅延キャッシュ (`grype/version/version.go:10,41` `getComparator`)。
- **対応フォーマット** (`version.go:51-83`): `SemanticFormat` (厳密 semver 非強制, `v1.0`/`1.0a` も許容), `ApkFormat`, `BitnamiFormat`, `DebFormat`, `GolangFormat`, `MavenFormat`, `RpmFormat`, `PythonFormat` (PEP440), `KBFormat` (Windows 更新), `GemFormat`, `PortageFormat`, `JVMFormat`, `PacmanFormat`, `UnknownFormat` (fuzzy)。 右辺は `grype/pkg.VersionFormat(p)` で package 種別から決定。
- **比較アルゴリズム**: `Version.Compare` (`:117`) — まず `v.Format` の比較器を試し、失敗時に `other.Format` が異なればフォールバック (`:133`)。 rpm/deb の欠落 epoch は `Config.MissingEpochStrategy` で非対称に制御 (`:102` `compareUsing`, rpm/deb の `CompareWithConfig`)。
- **制約評価**: vuln の version range は `PackageBlob.Ranges[].Version{Type, Constraint, FixedVersion}` の形で JSON に保存。 検索時は `version.GetConstraint(constraint文字列, format)` で `Constraint` を組み立て、`constraint.Satisfied(pkgVersion)` で判定 (`grype/db/v6/vulnerability_provider.go:717` `filterAffectedPackageRanges`, `:742`)。
- **criteria 側の制約**: `search.VersionCriteria` (`grype/search/version_constraint.go:28`) は `constraint.Satisfied(&v.Version)` を呼ぶ (`:40`)。 エラー分類が重要: `UnsupportedComparisonError` → false で**エラーにしない** (`:45`)、`NonFatalConstraintError` → Warn, それ以外は致命 (`:52`)。 `ByFixedVersion` (`:64`) は「インストール版 ≥ fix版」なら fixed 判定。 `constraintFuncCriteria` は constraint 未設定を「不一致」として落とす (`:105`)。
- **NAK 制約**: apk は `< 0` を sentinel に「全版で無害」を表現 (`grype/matcher/apk/matcher.go:20`)。
- **range 無し vuln**: `Ranges` が空なら「全域に脆弱」扱い。空 constraint (`""`, UnknownFormat) を満たす恒真 constraint を作り matcher に委譲 (version-membership は温存、`<0` のような predicate は正しく除外) (`vulnerability_provider.go:717-737`)。

### 3.5 SBOM / Syft 入力の解釈
- 入力は `pkg.Provide(userInput, cfg)` (`cmd/grype/cli/commands/root.go:197`) が一元的に解釈。 scheme 判別 (`root.go:59-75` の usage と `grype/pkg/provider.go`):
  - 既定 (接頭辞なし) — Syft+stereoscope で**イメージ**を catalog (docker daemon / daemon 無しは registry)。
  - `docker-archive:` / `oci-archive:` / `oci-dir:` / `singularity:` — アーカイブ/レイアウト/SIF。
  - `dir:` / `file:` — ディレクトリ/ファイル。
  - `sbom:` — **Syft 形式の SBOM ファイル** (JSON 等)。
  - `purl:` / `cpes:` — 改行区切りの PURL / CPE 一覧ファイル。
  - 空入力 — stdin のパイプ入力を受け付ける。
- **Syft SBOM パス**: `syftSBOMProvider` → `getSBOM`/`readSBOM` で **Syft の `syft/format.Decode`** を使用しフォーマット自動判別 (`grype/pkg/syft_sbom_provider.go:85`)。 syft-json 以外なら **PURL エンハンサ**を適用 (`:42,62`)。 distro は SBOM から導出 (`distroFromSBOM`, `:39`)。 パッケージは `FromCollection(s.Artifacts.Packages, s.Relationships, ...)` で Grype の `pkg.Package` に合成 (`:46`)。
- **判定材料**: 入力ファイルが SBOM かどうかは mimetype で `text/plain` 系 (json/xml) のみ受け入れる前段検査 (`:172-196`)。
- **qualifier (package の精密化)**: `grype/pkg/qualifier/` に `gosymbols` (Go バイナリの使用シンボルで FP 抑制), `rpmmodularity`, `rootio`, `architecture` (architecture_aliases で方言吸収), `platformcpe`。 これらが一致条件を絞り込む。
- **distro と upstream**: `pkg.UpstreamPackages(p)` (origin 追跡) と `pkg.Context.Distro` が distro matcher の権威判定に使われる。

## 4. 依存関係とサプライチェーン
- **言語ツールチェーン**: `github.com/anchore/grype`, go `1.26.8` (`go.mod:3`)。 CGO_ENABLED=0・pure-Go SQLite (`glebarez/sqlite` → `modernc.org/sqlite`) のため移植性が高く、WSL/Pi でもビルド可。
- **同一組織 (Anchore) の主要依存**: `syft v1.54.1` (SBOM 生成/解析), `stereoscope` (コンテナイメージ読み出し), `clio`/`fangs` (CLI/設定), `go-logger`, `go-version`, `packageurl-go`, `bubbly`, `go-collections` (`go.mod:1-84`)。
- **脆弱性データのサプライチェーン (最も重要)**:
  - 実行時に `grype/db/v6/distribution` の HTTP クライアントが `DBDir` の `latest.json` を取得。 既定 base URL は **`https://grype.anchore.io/databases`** (`grype/db/v6/distribution/client.go:56`), 実際の取得は `.../v6/latest.json` (テスト期待値 `client_test.go:386-395`)。 DB と `latest.json` の整合で `schemaver.New(Model=6, Revision, Addition)` (`distribution/latest.go:94`)。
  - DB の**中身**は上流プロバイダ (NVD・GHSA/GitHub・OSV・ubuntu・rhel・debian・alma・bitnami・MSRC・OS・KEV・EPSS・CWE・CSAF VEX 等) を Vunnel 系 processor が取り込み `build/writer.go` でビルド。 provenance は `providers.input_digest` と `db_metadata`(build_timestamp/model/revision/addition) で追跡可能 (`DataProvenance`, `vulnerability_provider.go:141`)。
  - よって「コード」ではなく「**署名・取得される脆弱性 DB**」が主要サプライチェーン対象。 `latest.json` 経由で schema version を強制し、古い/新しすぎる DB は読めない設計。
- **SBOM/形式ライブラリ**: CycloneDX/cyclonedx-go, openvex/go-vex, gocsaf/csaf, facebookincubator/nvdtools (wfn), umisama/go-cpe — SBOM/VEX/CPE 解釈の供給元。
- **更新ポリシー依存**: installer は `install.sh` (get.anchore.io) と goreleaser/homebrew/nfpm。

## 5. ビルド・リレーズ構成
- **ビルドシステム**: `.goreleaser.yaml` (version: 2)。 各 OS は `cmd/grype` を `dir` にビルド。`env` で `CGO_ENABLED=0`, `DOCKER_CLI_EXPERIMENTAL=enabled` (`.goreleaser.yaml:10-11`)。
- **ldflags によるメタデータ注入** (`.goreleaser.yaml:26-33`): `-w -s -extldflags '-static'` と `main.version/gitCommit/buildDate/gitDescription`。 `mod_timestamp` はコミット時刻で再現可能ビルド。
- **成果物マトリクス**:
  - バイナリ: linux (amd64/arm64/ppc64le/s390x, static + containers_image_openpgp タグ), darwin (amd64/arm64), windows (amd64)。
  - アーカイブ: linux/darwin tar.gz・windows zip。**nfpm** で rpm/deb 生成。
  - **Docker イメージ**: production/nonroot/debug × 5 arch。非 root は `Dockerfile.nonroot`。 multi-arch manifest も定義。
  - **Homebrew cask** (tap `anchore/homebrew-grype`, 旧 formula と conflicts)。
- **署名/公証**: **cosign** で成果物を Sigstore bundle 署名 (`.goreleaser.yaml:359-368`, artifacts: checksum)。 macOS は **quill sign-and-notarize** (`.goreleaser.yaml:45-48`)。 DB 自体の署名方式は本スキーマでは `input_digest`+整合性で扱い、別途 `latest.json` の整合で検証される設計 (署名ロジックの詳細は未追跡)。
- **Makefile**: `Makefile` は薄い wrapper で `go run -C .make .` に全委譲 (`Makefile:1-18`)。 タスク定義は `.make/` 配下 (未詳追)。
- **スキーマ生成**: `grype/db/v6/schema/main.go` がスキーマ SQL を生成。

## 6. 拡張点
公式な拡張窓口は4系統。いずれも依存注入・レジストリ登録で完結する:
1. **新規 matcher 追加** (最も一般的): `match.Matcher` を実装 (`PackageTypes()/Type()/Match()`) し `grype/matcher/matchers.go:38` `NewDefaultMatchers` のスライスに追加。 `match.MatcherType` 定数を `grype/match/matcher_type.go` に、必要なら `MatcherConfig` を `matcher.Config` (`matchers.go:24`) に足す。 distro/language 系なら `matcher/internal` の `FindResultsByDistro`/`MatchPackageByLanguage`/`FindResultsByCPEs` を再利用可能。
2. **新規 source (入力) 追加**: `grype/pkg.Provide` (`grype/pkg/provider.go`) の入力 scheme 分岐と `pkg.Provider` 実装 (`syft_provider.go`/`purl_provider.go`/`cpe_provider.go`/`syft_sbom_provider.go` が見本)。
3. **新規出力 presenter/format 追加**: `internal/format/format.go` (`Format` 定数と `Parse`) と `internal/format/presenter.go` (`GetPresenter` の switch) に case 追加、`grype/presenter/<name>` を実装。 モデルは `grype/presenter/models`。
4. **DB 取り込み (processor/transformer) 追加**: `grype/db/v6/build/processors.go`・`build/transformers/**` (osv/nvd/github/msrc/os/csafvex/alma 等) に新しい上流データ変換を登録。 新フィールドは `models.go` の Blob 構造に追加し `db.go` の履歴コメントと (Model,Revision,Addition) を更新する運用。
- 注意点: 実際に新規 matcher type を有効化するには `match.MatcherType` と config・(将来)読み出し側 filter との整合が必要。 本課題では filter 実装が `only_qualified_packages` 等に分散しており、type 追加時の網羅性確認が要作業。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)
- `SECURITY.md` に明示: セキュリティ修正は**最新リリースのみ**対象 ("Security updates are applied only to the most recent release")。 報告先 `security@anchore.com`、重要度 Critical/High/Medium/Low を明記のうえ報告。 対応は best-effort。 詳細は oss.anchore.com の security policy へ誘導。
- 対象: default branch `main`。コミット `e3e89ac36773fa93f64dfe4be7ebc9395a4ec6ea` (shallow clone)。 リリース運用は最新版追従が前提。
- 防御機能として**文書化**されているもの: SBOM 入力対応、OpenVEX/CSAF VEX における抑制・補強、KEV/EPSS/CVSS によるリスクスコアリング、`--fail-on` severity による非0終了 (exit code 2) と `db check` の exit 100 (`cmd/grype/cli/cli.go:83-94`)。
- 成果物の完全性: cosign Sigstore 署名・macOS notarization (§5)。 SBOM からコンテナイメージへのストリーミング (`root.go:194` の注記どおり SBOM+CycloneDX-VEX 生成)。
- 未検証/未カバー: 特定脆弱性の有無、上流 repo の CI ポリシー詳細 (`.github/`)、DB 配信の TLS/証明書検証の実装、テレメトリの有無 — いずれもコード実読では未確認。

## 8. LunaLabs での評価 (採否・方式・リスク)
- **総合判定: 採用推奨** (Apache-2.0 の取り込み易さと純 Go 移植性が高い)。 ただし「脆弱性 DB をどこから引くか」が最大の設計依存。
- **方式の選択肢**:
  1. **バイナリ/ライブラリ取り込み** (`github.com/anchore/grype` を依存) — 最速。 Syft との連携も含めそのまま使える。実機 (Pi/aarch64, linux) は pure-Go でビルド可。
  2. **DB プロバイダ/ストア層のみ再利用** (v6 `Reader` 契約 + version 比較 + 検索 criteria) — LunaLabs 独自 UI/パイプラインに組み込む最小面。
  3. **クリーンルーム参考実装** (§9) — ライセンス的には不要だが、依存を減らしたい場合。
- **メリット**: matcher 設計 (distroフィード権威 + NVD 補完 + NAK/ignore の階層化) は実戦的で良質。 version 比較の format 別 comparator 設計は他プロジェクトでも流用価値が高い。 presenter が多形式 (JSON/SARIF/CycloneDX/table/template) を標準装備。
- **リスク/留意点**:
  - **外部依存の可用性**: 既定 DB を `grype.anchore.io` から引く。 オフライン/閉域の LunaLabs 機側では「DB のミラー/事前配布」が必須 (§4)。 自前 build には build パイプライン (Vunnel 系 processor) が必要で重い。
  - **スキーマ変更頻度**: v6 は model=6 で履歴が 6.1.10 まで積層。 Addition 追加は後方互換だが Revision/Model 更新時に DB 更新が強制される。 長期運用では DB 更新の属人性に注意。
  - **メンテナンス**: go `1.26.8` という新しいツールチェインを要求 (古い Go 1.x 環境ではビルド不可の可能性)。
  - **影響範囲**: Syft・stereoscope・clio 等への強い結合。 単体の「脆弱性照合のみ」が目的なら DB+matcher 層の切出し (§方式2) で十分。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)
優先度: P0=高価値/低結合, P1=中。
- **P0 `version` 比較ライブラリ** (`grype/version/*`): `Version{Raw,Format,Comparator}` + 14 format 別 comparator (semantic/apk/deb/rpm/maven/python-pep440/gem/portage/jvm/pacman/kb/golang/bitnami/fuzzy) + `Constraint` 評価 + 欠落 epoch の非対称比較。 仕様は明確・境界が明快で、他ツール (SBOM/パッケージ管理) でも普遍に必要。 **最も移植価値が高い**。
- **P0 Handle+Blob SQLite ストア層** (`grype/db/v6/store*.go`, `db/internal/gormadapter`): blob JSON + 正規化インデックスの二層アクセス、バッチ読み出し、xxhash 重複排除。 GORM を使わず素 `modernc.org/sqlite` 等で再実装すれば依存を大幅削減可。
- **P1 criteria/検索言語** (`grype/search/*`, `CriteriaIterator`, `newSearchQuery`): 型付き criteria → 直積展開 → (DB predicate + メモリ filter) の二段評価は突合エンジンの中核で仕様が小さい。
- **P1 distro/language/stock マッチャの突合パイプライン** (`grype/matcher/internal/result`, `grype/vulnerability_matcher.go`): type 索引 dispatch + explicit ignore / ignore filter (位置/名前/CVE インデックス) + NAK/Remove + direct/indirect 判定。 依存は `match` モデルのみ。
- **P1 SBOM (CycloneDX/SPDX/syft-json) 最小デコーダ + PURL 昇格**: Syft 全面依存を避け、`syft/format.Decode` 相当の「パッケージ一覧抽出」だけを自前化。
- **対象外/非推奨**: goreleaser・quill notarize・stereoscope のコンテナ取得・clio/cobra CLI は成熟 OSS の利用で足り、再実装メリット小。

## 出典 (URL・commit・ファイルパス)
- 上流 URL: https://github.com/anchore/grype (commit `e3e89ac36773fa93f64dfe4be7ebc9395a4ec6ea`, branch `main`, shallow clone 2026-10-10)。
- LICENSE: `LICENSE` (Apache-2.0)。 `go.mod:1` / `go.mod:3`。
- DB: `grype/db/default_schema_version.go`; `grype/db/v6/db.go:16,21,67,74,79,84,97,120,169`; `grype/db/v6/models.go:33,75,91,107,172,265,277,366,397,428,543,557,667,788,818,848,917,928,962,975,994`; `grype/db/v6/vulnerability_provider.go:141,229,272,289,302,400,452,717`; `grype/db/v6/distribution/client.go:56`; `grype/db/v6/distribution/latest.go:94`。
- matcher/突合: `grype/match/matcher.go:12`; `grype/matcher/matchers.go:24,38`; `grype/vulnerability_matcher.go:99,144,205,213,235,257,276,290,300,498`; `grype/matcher/apk/matcher.go:20,47,57,63,66,99,109,138,195`; `grype/matcher/stock/matcher.go:33`; `grype/matcher/internal/language.go:16,54`; `grype/matcher/internal/result/provider.go:38,41,65`。
- version/constraint: `grype/version/version.go:10,41,51,96,102,117,133,149`; `grype/search/version_constraint.go:24,28,40,45,52,64,105`; `grype/db/internal/versionutil/constraint.go`。
- 入力/SBOM: `cmd/grype/cli/commands/root.go:59-75,194,197`; `grype/pkg/syft_sbom_provider.go:39,42,46,62,85,172`; `grype/pkg/provider.go`。
- CLI/format: `cmd/grype/main.go:4,15`; `cmd/grype/cli/cli.go:83,97,109,133`; `internal/format/format.go:7,58`; `internal/format/presenter.go:22`; `cmd/grype/cli/options/database.go`。
- ビルド/リリース: `.goreleaser.yaml:10,26,45,359`; `Makefile:1`; `cmd/grype/cli/options/database.go:39` (AutoUpdate 既定 true)。
- セキュリティ: `SECURITY.md`。

## 確信度 (high/medium/low) と未検証事項
- **high**: ライセンス (Apache-2.0, LICENSE 実読)、DB スキーマ model=6/revision=1/addition=10 とテーブル構成 (models.go 実読)、matcher 一覧と dispatch 設計、version format 一覧と比較/制約ロジック、SBOM 入力の syft format.Decode 利用、CLI/format/goreleaser 構成。
- **medium**: 脆弱性 DB の配信 URL・更新フロー (既定値とテスト期待値から)、v6 への移行状況 (load path は v6 のみ import することを確認、`v5` は `grype/db/build.go`・`package_legacy.go` と v5 サブパッケージ内に限定)、SBOM 入力の scheme 判別細部。
- **未検証事項**: 実行時挙動 (本課題は静的解析のみ、未ビルド/未実行)、上流 CI・テスト成否、特定 CVE の誤検知/誤陰性、DB 配信の TLS 検証実装、telemetry、`.make/` タスク定義、Dockerfile の詳細、grype 本体のバージョン番号 (ldflags 注入のため静的には `NotProvided`)。
- **未カバー (推測で埋めていないもの)**: `test/`(e2e fixture) の網羅、`schema/`(JSON schema 生成物)、`.github/workflows`、presenter 内部 (table/sarif/cyclonedx の各レンダリング詳細)、`internal/format/writer.go` の並列出力制御、v6 `diff` コマンドの差分アルゴリズム詳細、各 OS の specifier override の実データ。

## 次アクション
1. **方式 (3) の前提確認**: LunaLabs が閉域/オフライン運用か、`grype.anchore.io` 参照可否を確定させる。 不可なら DB ミラー運用か自前 DB build の可否を決める (属人・コスト大)。
2. **方式 (2) 採用時**: `grype/db/v6` の `Reader` 契約・`version`・`search` のみを切出した最小モジュールの設計。GORM 依存を `gormadapter` 境界で隔離できるか検証。
3. **§9 P0 の具体化**: `version` 比較 + Handle+Blob ストアの Wave 2 クリーンルーム実装タスクへ起票。共通テストベクタ (semver/apk/deb/rpm/maven/pep440 の境界値) を別途用意。
4. 必要なら `go build ./cmd/grype` と `grype db check`、`grype <alpine image>` の実機スモーク (WSL または Pi) で静的解析の裏取りを行う (要 Supervisor 承認・破壊的でないこと)。
5. 依存ライセンス一覧の生成 (go-licenses 相当) と `syft` によるバイナリ自己スキャンを LunaLabs CI に組み込むかを検討。
