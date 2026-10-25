# NIX-A1 Nix 解析・分析・リバースエンジニアリング・評価

- カテゴリ: A
- 対象: nix@2.36.0 (開発版 `.version`) / https://github.com/NixOS/nix
- 実施日: 2026/10/10
- 実行者: NIX-A1 作業エージェント (Supervisor: asagiri v1 派遣)
- clone: default branch `master` / HEAD `9bf3582eafaa03e484bd086f6cccc8ea08621460` (shallow) / clone 2026/10/10 (UTC) `git clone --depth 1`

## 要約 (3行以内)

Nix 2.36.0 は「Nix 言語評価器 (libexpr) + ストア (libstore) + フェッチャ (libfetchers) + flake (libflake) + CLI (src/nix)」の多層構成で、サイズは `src/` 全体で約 836 ファイル・約 14.6 万行 (コメント・空行含む概算)。
ストアは `/nix/store/<hash32>-<name>` の content-addressed パスを基盤とし、`source:`/`text:`/`output:` の 3 種のフィンガープリント型でパスを決定する (仕様は doc/manual/source/protocols/store-path.md:1 に EBNF で明文化)。
ビルドは「derivation (ATerm の .drv) → goal グラフ → derivation builder (Linux では namespace + seccomp + landlock + cgroup サンドボックス) → 出力登録・署名」という流れで、サンドボックス設計は doc/manual/source/store/building.md に上流自身が仕様として文書化している。

## 1. ライセンス (LICENSE 実読。SPDX ID を正確に)

- ルート `COPYING` は **GNU Lesser General Public License Version 2.1, February 1999** の全文 (verbatim)。最初のパラグラフに "Version 2.1, February 1999" および "This is the first released version of the Lesser GPL. It also counts as the successor of the GNU Library General Public License, version 2" と明記。
- `README.md:36-38` は "Nix is released under the LGPL v2.1"。
- 一方、meson 各プロジェクトは SPDX 式 **`LGPL-2.1-or-later`** を宣言 (例: `src/libutil/meson.build:12`, `src/libstore/meson.build:13`, `src/libexpr/meson.build:12`, `src/nix/meson.build:12`)。
- **採用すべき SPDX ID は `LGPL-2.1-or-later`** (上流ビルドシステムの自己申告に一致。COPYING は "version 2.1, or (at your option) any later version" の条文を含む)。
- 例外 (vendored 依存): `src/libutil/widecharwidth/LICENSE` は **CC0-1.0** (public domain dedication, author: ridiculous_fish)。ライセンス混在はこの 1 箇所のみ (`src/**` 配下で他に LICENSE/COPYING ファイルは検出されず)。
- copyleft 注意: LGPL 2.1 はライブラリとして動的リンクする用途には寛容だが、**派生物の頒布ではソース提供・リリンク可否・変更表示**が義務。`libutil`・`libstore` 等は pkg-config で "public dependency" をエクスポートするため、AGPL/GPL 非互換プロプライエタ製品への静的リンクは避けるべき。

## 2. モジュール構成 (src/libexpr・libstore・libutil 等)

トップ `meson.build` が各 `src/*` を meson **subproject** として束ねる構成 (`meson.build:12-33`)。各 subproject は独立した meson project + 独自 `.version` を持ち、`nix-meson-build-support/` への相対シンボリックリンクを `subdir()` で読み込む (Windows の `core.symlinks` 無し clone ではリンクが通常ファイル化される点に注意。`src/libstore/nix-meson-build-support` の内容は `../../nix-meson-build-support`)。

| subproject | 役割 | 主ファイル |
|---|---|---|
| `libutil` | 基盤ユーティリティ (hash・serialise・archive/tar・compression・config・logging・source-accessor・signature) | `hash.cc`, `serialise.cc`, `archive.cc`, `compression.cc`, `configuration.cc`, `signature/` |
| `libstore` | ストアモデル・ビルド・GC・デーモン・バイナリキャッシュ・ substitutions | `store-api.cc`, `local-store.cc`, `derivations.cc`, `build/`, `daemon.cc`, `gc.cc` |
| `libfetchers` | 入力取得 (tarball / git / github / hg / path / indirect registry) | `git.cc`, `tarball.cc`, `registry.cc`, `fetch-to-store.cc` |
| `libexpr` | Nix 言語の字句・構文・評価・値表現・primop | `lexer.l`, `parser.y`, `eval.cc`, `primops.cc`, `value.hh` |
| `libflake` | flakes の ref・lockfile・評価 | `flakeref.cc`, `lockfile.cc`, `flake.cc`, `flake-primops.cc` |
| `libmain` | プロセス初期化・プログレスバー・**プラグイン (dlopen)** | `shared.cc`, `plugin.cc`, `loggers.cc` |
| `libcmd` | 新しい `nix` CLI のコマンド基盤・installable 抽象 | `command.cc`, `installables.cc`, `repl.cc` |
| `nix` | `nix` 単一バイナリのエントリポイントと全サブコマンド | `main.cc`, `app.cc`, `store.cc`, `build.cc`, `flake.cc`, … |
| `lib*-c` | C API ラッパ (外部ツール連携用、将来安定予定) | `libstore-c`, `libexpr-c`, … |
| `nswrapper` | setuid ラッパ (Linux のみ) | `nswrapper/` |
| テスト系 | `lib*-tests`, `lib*-test-support`, `tests/functional` (278 シェル), `tests/fuzzing-engine` | |

プラットフォーム分化: `libstore` は `unix/`, `linux/`, `darwin/`, `windows/` を持ち、builder 実装も `unix/build/`・`linux/build/` (chroot + namespace + seccomp)・`darwin/build/` (Sandbox `.sb` profile)・`windows/` に分岐 (`src/libstore/meson.build:352-368`)。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.1 式評価器 (src/libexpr)

- **フロントエンド**: 字句解析 `lexer.l` (flex) と構文解析 `parser.y` (bison) は meson `custom_target` で生成 (`src/libexpr/meson.build:107-130`)。演算子優先順位は `parser.y:208-219` (`->` > `||` > `&&` > 比較 > `//` > `!` > `+ -` > `* /` > `++` > `?` > unary 否定)。AST は `Expr*` クラス階層 (`include/nix/expr/nixexpr.hh:99-822`: ExprInt/String/Path/Var/Select/Attrs/List/Lambda/Call/Let/With/If/Assert/Op*/ConcatStrings/Pos/BlackHole)。
- **値表現** (`include/nix/expr/value.hh`): `Value` は `InternalType` タグ付きの単一ストレージ。**ポインタのアライメントビットを内部型タグに使い**、`sizeof(void*)` のストレージに複数表現を押し込む設計 (`value.hh:34-68` のコメントがこれを明示)。型は `tInt/tBool/tNull/tFloat/tAttrs/tString/tPath/tExternal/tPrimOp` (単一フィールド)、`tListSmall/tPrimOpApp/tApp/tThunk/tLambda` (ポインタ対)、`tListN/tString/tPath` (untaggable 単一) の 3 レイアウト群。
- **遅延評価**: thunk は `ClosureThunk{env, expr}` (`value.hh:1423-1426`)、未評価の関数適用は `PrimOpApplicationThunk` / `FunctionApplicationThunk` (mkApp/mkPrimOpApp)。`forceValue` は thunk を **blackhole** に書き換えてから `expr->eval()` し、無限再帰を検出 (`include/nix/expr/eval-inline.hh:95-123`)。`isWHNF()` (`value.hh:1331-1358`) が WHNF 判定。
- **関数適用**: `EvalState::callFunction` (`eval.cc:1578-1816`) が自動関数呼び出し (functor: `__functor`) と位置引数・名前付き引数の両方を処理。`autoCallFunction` (`eval.cc:1845`) は attrset 引数のデフォルト補完。
- **primop**: `primops.cc` に約 150 個の `prim_*` があり、`RegisterPrimOp` で名前・arity・experimental feature と共に登録 (`primops.cc:49`)。`derivation` は Nix コード (`primops/derivation.nix`) が `derivationStrict` primop を包む薄いラッパ (`primops/derivation.nix:36`)。
- **評価の補助**: `eval-gc` (Boehm GC は任意)、`eval-profiler`、`eval-cache` (sqlite の `eval-cache-v6` に属性値をキャッシュ、`eval-cache.cc:37-46`)、`function-trace`、`diagnose` (エラー診断)。
- **安全/制限設定**: `eval-settings` に `restrictEval` (パスアクセス制限) と `pureEval` がある。`main.cc:247-248` ではヘルプ生成時に pure-eval を強制、`main.cc:429` で全体既定 pure。`peelToStringOutPath` (`eval-inline.hh:164-235`) が `__toString` / `outPath` による文字列強制の再帰 Peel を実装。

### 3.2 derivation の仕組み

- `builtins.derivationStrict` → `derivationStrictInternal` (`primops.cc:1506-1950`)。属性名は **辞書順** に処理 (`primops.cc:1550`)。特殊属性: `__structuredAttrs`, `__ignoreNulls`, `__contentAddressed`, `__impure`, `outputHashMode` (recursive/nar/flat/text/git), `outputHash`, `outputHashAlgo`, `passAsFile`, `exportReferencesGraph`, `impureEnvVars`, `unsafeDiscardReferences`, `preferLocalBuild`。
- 出力モデルは `derivation::Output` の variant: `InputAddressed`, `CAFixed`, `CAFloating`, `Deferred`, `Impure` (`libstore/derivation/output.cc:10-30`)。CAFloating / Deferred / Impure はビルドまでパス不明 (`std::nullopt`)。
- 直列化は **ATerm** (`libstore/derivation/aterm.cc`)。`.drv` ファイルは `Derive([out],[...],[...],[...])` 形式の ATerm として `.drv` 拡張子付き store path に保存 (`store-dir-config.cc` と `derivations.cc:110-143` の `writeDerivation` は Flat/Text/SHA256 で fixed-output path 化)。`src/libstore/derivation/` に `aterm.cc`, `json.cc`, `masked.cc` (dynamic derivations 用の中間形), `resolution.cc` (入力解決), `full-inputs.cc`。
- `doc/manual/source/protocols/derivation-aterm.md` に ATerm エンコーディング仕様あり。

### 3.3 ストアモデル (`/nix/store`)

- `StorePath` (`libstore/include/nix/store/path.hh`): ハッシュ部は **base-32 (Nix32) 32 文字 = 160 bit** (`HashLen = 32`)。名前部は最大 211 文字で `/nix/store/` 込み 255 バイトに収まるよう設計 (`path.hh:41-53`)。使用文字は `[0-9a-zA-Z+-._?=]`、ハッシュ部は `e,o,u,t` を除外 (`libstore/path.cc:35-58`)。
- **パス計算の仕様** (`libstore/store-dir-config.cc:78-155`、仕様は `doc/manual/source/protocols/store-path.md`):
  - 入力アドレス出力 (`type = "output:<id>"`): フィンガープリントは ATerm 化された「マスク済み derivation」(fixed-output 入力は CA に置換、自出力は空化)。上流ドキュメントが、この仕様が input-addressing の resolution 等価性を破る「不適切な解決」になることを明示 (`store/building.md:59-64`)。
  - `source:` 型: NAR + SHA-256 の content-addressed (参照パスを type に埋め込む)。`text:` 型: 生テキスト + SHA-256。
  - その他 (`flat`・`git`・NAR+非SHA256) は `"fixed:out:<ingestion prefix><hash>:"` 形式の内部ダイジェストを使う `output:out` 型。
  - いずれも最終ダイジェストは SHA-256 を **160 bit に圧縮** して Nix32 化 (`compressHash(..., 20)`、圧縮アルゴリズムは Nix 論文 5.1 節参照)。
- **NAR (Nix Archive)**: `nix-archive-1` マジック + 8 バイトアライメントの padded string (`"(" "type" "regular" "executable" "" "contents" <len> <bytes>`)。Kaitai 仕様が `doc/manual/source/protocols/nix-archive/nar.ksy` にあり、`libutil/archive.cc:45-120` の `dumpPath` が実装。ディレクトリエントリは名前辞書順。
- **ストア実装階層**: `Store` 抽象 (`store-api.hh:394`) → `GcStore` / `IndirectRootStore` / `LocalFSStore` / `RestrictedStore` / `SubmitStore` / `LocalStore` / `LocalOverlayStore` / `BinaryCacheStore` (http/s3/local) / `LegacySSHStore` / `SSHStore` / `UDSRemoteStore` / `RemoteStore` / `LogStore` / `DummyStore`。`StoreConfig` + `StoreReference` (URI スキーム選択) で外部から選択 (`store-registration.cc`)。
- **ローカルストア書き込みフロー** (`libstore/local-store.cc:1078-1330`): ストリーミングで NAR を `HashSink` に流しつつ `narBufferSize` までメモリにバッファ。溢れたらストア内の一時ディレクトリに `restorePath`。replacement 用 `PathRefScanSink`、mismatch 時は `hashPath` で再ハッシュ。`makeFixedOutputPathFromCA` → パス確定 → `PathLocks` で排他 → `deletePath` → move。
- **DB**: sqlite (`libstore/sqlite.cc`)。`local-store` のパス情報 (`schema.sql`) と `nar-info-disk-cache`、`profiles`、`build-trace` (Realisation)。
- **GC**: `libstore/gc.cc` + `local-gc.cc`。gc-root (`indirect-root-store`)・プロファイル・参照グラフから到達可能性を判定。
- **署名**: libsodium の `crypto_sign_ed25519` (`libutil/signature/local-keys.cc:111-125`)。PathInfo と Realisation に署名し、`narinfo` の `Sig:` フィールドで配布 (`doc/manual/source/protocols/binary-cache/narinfo.md`)。

### 3.4 builder とサンドボックス (src/libstore/build, unix/build, linux/build)

- **goal グラフ** (`build/goal.cc`): `Worker` が `Goal` をスケジュール。`DerivationTrampolineGoal` (外側: drv 読み込み・出力解決) → `DerivationGoal` (共通) → `DerivationBuildingGoal` (実ビルド) の 3 層。加えて `SubstitutionGoal` / `DrvOutputSubstitutionGoal` / `DerivationResolutionGoal` / `DerivationCheck` (determinism チェック) が並行する。
- **builder 起動** (`unix/build/unix-derivation-builder.cc`): `startBuild()` (擬似 tty を確保) → `initEnv()` (`unix-derivation-builder.cc:579-670`: PATH を `/path-not-set`、HOME、NIX_STORE、NIX_BUILD_CORES、NIX_BUILD_TOP、TMPDIR、NIX_LOG_FD=2、TERM を設定。structured attrs なら `.attrs.sh`/`.attrs.json` を書き `NIX_ATTRS_*_FILE` を指す) → `runChild()` → `execBuilder()`。`derivation-env-desugar.cc` が `passAsFile`・`exportReferencesGraph` を環境変数/ファイルに展開。
- **Linux サンドボックス** (`linux/build/linux-derivation-builder.cc`): `clone()` で `CLONE_NEWPID | CLONE_NEWNS | CLONE_NEWIPC | CLONE_NEWUTS` (+sandboxed なら `CLONE_NEWNET`、user namespace 対応なら `CLONE_NEWUSER`) を付与 (`linux-derivation-builder.cc:579-583`)。`seccomp` BPF で xattr 系 syscall を `ENOTSUP` に落とし他は許可 (`:79-176`)、NO_NEW_PRIVS を `prctl` 設定 (`:405-410`)。**Landlock** LSM (`:201-228`) で filesystem アクセスを制限。`pivot_root` + `MS_PRIVATE` recursive + 必要最小 `/dev` (null, zero, random, urandom, full, tty, /projects/software/shm, /projects/software/pts, /proc/self/fd リンク) を構築 (`:688-777`)。cgroup v2 (`:449-508`) で CPU/メモリ/PIDs を制限 (uid range 使用時は experimental feature `cgroups` 必須)。user namespace の uid/gid マップを親から書き込む (`:627-646`)。build user (`nixbld`) の `UserLock` を事前取得 (`:443-447`)。固定出力 (network 必要) 時のみ `CLONE_NEWNET` を外す。impure derivation は非 sandboxed。
- **Darwin**: `darwin/build/*.sb` (sandbox-minimal / -network / -defaults) の Seatbelt profile。
- **FreeBSD**: `libjail` ベース (2.35 でデフォルト有効化)。
- **出力処理** (`build/derivation-builder-impl.cc:106-713`): `registerOutputs()` が (1) 出力存在確認、(2) group/world writable でないこと・build user 所有の検証 (`:185-197`)、(3) `canonicalisePathMetaData` (タイムスタンプ・uid/gid 正規化、`/etc/shadow` 等へのハードリンク防止)、(4) `scanForReferences` で参照スキャン (CA/入力アドレス時)、(5) `bmCheck` なら既存出力と NAR ハッシュ比較して非決定性検出、(6) 読取専用化、(7) `optimisePath` (ハードリンク化)、(8) `signPathInfo` + `registerValidPaths`、(9) CA 派生時は `Realisation` を署名・登録。
- **再帰 Nix / 外部 builder**: `RestrictedStore` (`restricted-store.cc`) はビルド中に再起動した Nix が触れるパスを入力 closure のみに制限。`ExternalBuilders` experimental feature で外部 builder プロトコル。`submit-store` で recursive nix 出力の即時申請。

## 4. 依存関係とサプライチェーン

外部依存は全 meson ファイルの `dependency()` 宣言から抽出 (探索範囲: `src/**/meson.build`)。

| 依存 | 要求バージョン | 使用侧面 | 宣言箇所 |
|---|---|---|---|
| Boost (context, coroutine, iostreams, url, container) | >= 1.87.0 | libutil (asio/url)・libstore・libexpr (stackful coroutine) | `libutil/meson.build:87-99`, `libstore/meson.build:107-118`, `libexpr/meson.build:40-49` |
| OpenSSL libcrypto | >= 1.1.1 | ハッシュ (SHA系)・ランダム | `libutil/meson.build:101-106` |
| libsodium | 任意 | Ed25519 署名 (`crypto_sign_ed25519`) | `libutil/meson.build:115-116` |
| libarchive | >= 3.1.2 | tar・圧縮 (xz/bzip2/gzip/zstd 展開・圧縮) | `libutil/meson.build:108-113` |
| libbrotli (common/dec/enc) | 任意 | brotli 圧縮 | `libutil/meson.build:118-123` |
| libzstd | >= 1.4.0 | zstd 多フレーム圧縮 | `libutil/meson.build:126-127` |
| libblake3 | >= 1.8.2 | BLAKE3 ハッシュ (experimental) | `libutil/meson.build:80-85` |
| nlohmann_json | >= 3.9 | JSON 入出力・lockfile・C API | 各所 (`libutil/meson.build:142`) |
| libcurl | >= 8.17.0 | HTTP/HTTPS 転送・バイナリキャッシュ・HTTP/3 | `libstore/meson.build:120-125` |
| sqlite3 | >= 3.6.19 (libexpr は >= 3.35) | パス情報 DB・eval cache・narinfo disk cache | `libstore/meson.build:156-157`, `libexpr/meson.build:54-56` |
| libseccomp | >= 2.5.5 (Linux) | サンドボックス BPF | `libstore/meson.build:133-145` |
| libgit2 | >= 1.9 | git フェッチャ・bare git repo (tarball cache) | `libfetchers/meson.build:39-40` |
| lowdown | 任意 | markdown ヘルプ描画 | `libcmd/meson.build:35` |
| libeditline | >= 1.14 | REPL 行編集 | `libcmd/meson.build:54` |
| bdw-gc (Boehm GC) | 任意 (option `gc`) | 評価器 GC | `libexpr/meson.build:58-80` |
| toml11 | >= 3.7.0 (cmake) | `fromTOML` primop | `libexpr/meson.build:82-94` |
| libcpuid | >= 0.7.0 (任意) | CPU フィーチャ検出 | `libutil/meson.build:133-140`, `libexpr/meson.build:96-98` |
| aws-crt-cpp (任意, cmake) | 任意 | S3 バイナリキャッシュ認証 | `libstore/meson.build:160-171` |
| mimalloc (任意) | 任意 | 高速アロケータ | `nix/meson.build:45-48` |
| rapidcheck / gtest / gmock / benchmark | テストのみ | 単体テスト | `libstore-tests`, `libexpr-tests`, `libflake-tests`, `libutil-tests` |
| LLVM (>= 16, 任意) | clang-tidy プラグイン | `clang-tidy-plugin/meson.build:19` |
| ws2_32 / ntdll / wsock32 | Windows | ソケット・NT API | `libutil/meson.build:65-73`, `libstore/meson.build:100-103` |
| busybox | 任意 (sandbox-shell) | サンドボックス内 `/bin/sh` | `libstore/meson.build:173-182` |

- **内部生成物**: `bison` (`parser.y`)・`flex` (`lexer.l`)・`python` (doc 生成・clang-tidy ランナ)・`nix` 自体 (dev shell ブートストラップ)。
- **ビルド時の Nix ブートストラップ**: `flake.nix` は `inputs.nixpkgs.url = "https://channels.nixos.org/nixos-26.05/nixexprs.tar.xz"` をはじめ、nixpkgs-regression / nixpkgs-23-11 / flake-compat / flake-parts / git-hooks-nix を入力に持つ (`flake.nix:1-21`)。つまり **Nix のビルドには Nix + nixpkgs チャンネルが必要**で、nixpkgs への強い依存がある。
- **配布物**: `packaging/installer` (伝統的な POSIX shell インストーラ) と `packaging/rust-installer` (Rust 製インストーラ、`ci.yml:205-209`) 。Hydra (`packaging/hydra.nix`) と GHA (`upload-release.yml`) が binary tarball と docker image を生成。
- **サプライチェーン所見**: vendored コードは `src/libutil/widecharwidth` (CC0) のみで、それ以外の外部コードのコピーは確認できない。依存は pkg-config ベースで明示的にバージョン下限が指定されており、バージョン管理は概ね良好。ただし autotools 時代の遺産 (`configure` スクリプト) は 2.36 では姿を消し meson へ完全移行している。

## 5. ビルド・リレーズ構成 (meson/ninja・autoconf の現状)

- **ビルドシステム**: **Meson (>= 1.8) + Ninja**。言語は **C++23** (`cpp_std=c++23`、各 project の default_options)。autoconf/automake は**完全に廃止済み** (リポジトリ内に `configure.ac`・`Makefile.am` は存在しない。`subproject_dir : 'src'` で `src/*` がサブプロジェクト)。
- 1 プロジェクト = 1 ディレクトリ (`src/libutil`, `src/libstore`, …)。各 `meson.build` は `project()`・独自 `.version`・`meson.options` を持ち、`nix-meson-build-support/` への相対 symlink を `subdir` で読む共通ルール (`libstore/meson.build:18`)。support モジュールは `deps-lists` (依存の分類リスト)・`subprojects` (meson wrap fallback)・`export` (pkg-config 生成)・`libatomic`・`default-system-cpu`・`fuzz`・`generate-header`・`clang-tidy`・`windows-version`。
- **生成物**: bison/flex による parser/lexer (`libexpr/meson.build:107-135`)、`configure_file` による `*-config-private.hh` (`NIX_STORE_DIR`, `NIX_STATE_DIR`, `NIX_CONF_DIR`, `HAVE_SECCOMP`, `HAVE_LANDLOCK`, `NIX_USE_BOEHMGC`, `NIX_SUPPORT_ACL` 等)。`libstore/meson.build:227-235` で store dir 等をコンパイル時定式化 (Windows のみ実行時に ProgramData から決定)。
- **ABI/API**: 共有ライブラリは `soversion` (`nix_soversion`) 付きで install (`libstore/meson.build:373-384`)。pkg-config ファイルを生成し、private/public 依存を区別してエクスポート (`nix-meson-build-support/export`)。
- **ドキュメント生成**: `doc/manual` は mdBook (`book.toml.in`) ではなく meson ベース。`doc/manual/generate-manpage.nix` は Nix 言語で manpage/help を生成し、`src/nix/main.cc:259-289` が `#embed` でそれを埋め込み help 表示に使う。builtins・settings・store types・xp features の一覧も Nix コード生成 (`generate-builtins.nix`, `generate-settings.nix`, `generate-store-types.nix`, `generate-xp-features.nix`)。
- **テスト**: meson `unit-tests` オプション (rapidcheck/gtest/gmock)・`functional-tests` (オプション)・`json-schema-checks`・`fuzzers` (`meson.build:46-78`)。`tests/functional/` に **278 個** のシェルベース結合テスト。`tests/nixos/`, `tests/filetransfer-retry-backoff/`, `tests/installer/`。
- **CI**: `.github/workflows/ci.yml`。macOS/Linux マトリクス、インストーラテスト (shell・rust の 2 シナリオ)、flake regressions (`ci/gha/tests/prepare-installer-for-github-actions`)。
- **リリース**: `packaging/release-jobs.nix`・`hydra.nix` (クロス/static/LLVM ビルド行列)・`maintainers/release-process.md`。対象システムは `x86_64-linux`, `aarch64-linux`, `i686-linux`, `aarch64-darwin` + クロス 7 系統 (`flake.nix:35-56`)。
- **開発フロー**: `nix develop` / `nix-shell` で dev shell (`packaging/dev-shell.nix`)、`nix-build` でリリースビルド、`nix flake check` で CI (`doc/manual/source/development/building.md:20-80`)。

## 6. 拡張点

1. **プラグイン (dlopen)**: `libmain/plugin.cc:75-118`。`plugin-files` 設定に列挙した DSO を `dlopen(RTLD_LAZY|RTLD_LOCAL)`。エントリシンボル `nix_plugin_entry()` があれば呼ぶ、無ければ静的初期化に任せる。登録可能: `RegisterPrimOp` (言語への primop 追加)、`RegisterStoreImplementation` (新ストア種別)、`RegisterCommand` (新サブコマンド)、`RegisterSetting` (新 nix.conf 設定)。設定値は plugin 読み込み後に `reapplyUnknownSettings` で再適用。**注意**: 同一アドレス空間にロードされるため DSO は Nix と同一ヘッダでビルドする必要があり、API は不安定と明示。Windows は未実装 (`plugin.cc:95-107`)。
2. **ストア実装の追加**: `Store` 抽象クラス (`store-api.hh:394-1114`) の純粋仮想 (`queryPathFromHashPart`, `registerDrvOutputUnchecked`, `getFSAccessor`, `isTrustedClient`) を実装 + `StoreConfig` (`store-api.hh:212-390`) を実装 + `StoreReference` (URI スキーム) を登録。`Implementations::registered()` (`main.cc:204-210`) が `__dump-cli` で一覧化。既存実装が豐富 (Local, LocalOverlay, Dummy, UDSRemote, LegacySSH, SSH, MountedSSH, BinaryCache×3, Log, Restricted, Submit) ためテンプレートとして使える。
3. **フェッチャの追加**: `libfetchers` の input scheme (`getAllInputSchemes()`、`main.cc:216-226`)。既存: `path`, `file`, `tarball`, `http(s)`, `git`, `github`, `gitlab`, `sourcehut`, `hg`, `indirect`。
4. **C API**: `libutil-c`/`libstore-c`/`libfetchers-c`/`libexpr-c`/`libflake-c`/`libmain-c`。`nix/meson.build:33-43` の `plugin-c-api` オプションで whole-archive リンクし、外部プラグインから C ABI 経由で利用可能。「将来的に安定させる予定」とコメント (`nix-meson-build-support/deps-lists/meson.build:19-21`)。
5. **フック類**: post-build-hook (`misc/store-api` 周辺、`doc/manual/source/advanced-topics/post-build-hook.md`)、diff-hook (`derivation-builder-impl.cc:34` `handleDiffHook`)、build hook (nix.conf `builders`/`build-hook` → `nix __build-remote`)。
6. **設定システム**: `libutil/configuration.cc` の `Config` 階層。環境変数・nix.conf・CLI フラグ・JSON (`__dump-cli`) の 4 入力源を統合。`RegisterSetting` でプラグインから追加。
7. **experimental feature ゲート**: 21 種 (`include/nix/util/experimental-features.hh:19-41`)。`experimentalFeatureSettings.require(Xp::...)` で新機能を門前払いする設計が全コードベースに徹底。新しい破壊的変更はまずここに登録する運用。
8. **サブコマンド追加**: `src/nix/*.cc` で `registerCommand<CmdX>("name")` + 対応 `.md` (doc) を置くだけ。`nix.cc` 類の `NixMultiCommand` (`store.cc`, `flake.cc`, `derivation.cc` 等) で階層化。
9. **builder 差し替え**: `makeDerivationBuilder` (`unix/build/unix-derivation-builder.cc:1055`) と OS 別 `*-derivation-builder` の差し替え点。外部 builder (`ExternalBuilders`) で独自 builder プロセスも可能。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ・サンドックス設計)

以下はすべて上流のドキュメント/コードコメントに基づく記述。独自の脆弱性評価は行っていない。

- **ビルド分離の仕様**: `doc/manual/source/store/building.md` が「ビルダープロセスから見て何が観測可能か」を仕様として定義。ファイルシステムは「入力 closure のみを含むストア」+ 一時ビルドディレクトリ + 最小 `/dev` + `/proc` + 最小 `/etc/passwd`・`/etc/group` + loopback のみの NW (`building.md:74-142`)。
- **Linux サンドボックス**: `linux/build/linux-derivation-builder.cc`。namespace (`CLONE_NEWPID|NEWNS|NEWIPC|NEWUTS|NEWNET|NEWUSER`)・seccomp BPF (xattr 系のみ ENOTSUP、後は allow)・Landlock LSM・NO_NEW_PRIVS・cgroup v2・pivot_root・build user 分離 (`:399-777`)。固定出力のみ非 sandboxed ネットワーク。
- **上流の自己評価**: 「unsandboxed ビルドは推奨されないが、store path の予測不能性から良識的な derivation にはそれなりに頑健」 (`building.md:89-95`)。「OS のプリミティブが向上したのでサンドボックス無効化の必要性は年々減っている」と明言。
- **ネイティブコード実行の本質的リスク**: `doc/manual/source/store/secrets.md` は「ストアは全ユーザから読めるため、ストアに秘密を置かない」ことを明示。sandbox は secrecy ではなく **impurity 防止**が目的。
- **multi-user モデル**: `daemon.cc` が `TrustedFlag` を伝播 (`:235`, `:320`, `:1194`)。信頼済みクライアントのみ repair 等を許可 (`:599`, `:617`)。`trusted-users` nix.conf と daemon の UDS 権限が境界。
- **再帰的な Nix 呼び出しの封じ込め**: `RestrictedStore` (`restricted-store.cc:41-45`) はビルド内 Nix が入力 closure 外のパスへアクセスするのを禁じる。
- **サプライチェーン/整合性**: PathInfo・Realisation への Ed25519 署名 (`libutil/signature/local-keys.cc:111-125`)、`narinfo` の `Sig:` による配布物検証。store path の衝突防止設計 (source vs output の別 type) は `protocols/store-path.md:131-142` に歴史的経緯として記録。
- **既知の制限事項**: 上流ドキュメントは「input-addressed derivation の resolution が resolution 等価性を破る」ことを `building.md:59-64` で明示。unsandboxed ビルド、`impureEnvVars`、`__impure`、`allowNewPrivileges` はいずれも opt-in で緩和。
- **脆弱性報告プロセス**: GitHub private advisory + Matrix の非公開チャネル (`maintainers/security-reports.md:1-30`)。security release の手順も `maintainers/release-process.md` に規定。

## 8. LunaLabs での評価 (採否・方式・リスク・copyleft 注意)

**評価: 部分採用 (ライブラリとしては不採用、仕様・設計の参照先用に高価値)。**

| 観点 | 内容 |
|---|---|
| ライセンス | `LGPL-2.1-or-later`。LunaLabs プロダクトへ直接リンクすると copyleft 伝播の懸念。動的リンク + Nix ライブラリの置換可能であれば LGPL 的には許容されるが、法務確認が前提。 |
| 規模 | `src/` 836 ファイル・約 14.6 万行。単独の製品として組込むには過大。libstore だけでも 60+ 実装ファイル。 |
| 技術的価値 | ストアパス計算・NAR・derivation の 3 仕様は仕様書が整備されており、クリーンルーム実装の「参照仕様」として最良の資料。 |
| リスク1: ビルド依存 | meson + C++23 + Boost 1.87 + libcurl 8.17 + libgit2 等、多数のネイティブ依存。nixpkgs チャンネルへのビルド時依存がサプライチェーンの広surfaceになる。 |
| リスク2: サンドボックスは Linux 前提 | Linux namespace/seccomp/landlock/cgroup。Windows 対応は限定的 (meson で `windows/` 分岐あり。実機が Raspberry Pi (Linux) なので技術的には実行可だが、コンテナ内では user namespace を制限されるケースが多い)。 |
| リスク3: Nix 言語の全面性 | lazy 評価・functor・dynamic derivations・import-from-derivation まで含めて独自実装するのは大きく、代替 (guile 系・単純な JSON/スクリプト駆動) を選ぶべき。 |
| 推奨方式 | 1) **仕様を借用** (store path/NAR/ATerm) してクリーンルーム実装する。2) `nix` CLI そのものはビルド用途で別途使い分ける。3) 直接バイナリ提供する場合のみ上流バイナリを同梱。 |
| copyleft 注意 | LGPL 2.1 の Section 6 は動的リンクされた実行ファイルにも言及。Section 4/6a はソース+オブジェクト提供義務。`libutil`・`libstore` のヘッダを自前コードから include すると「work based on the Library」化するリスク。静的リンクは避ける。 |

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)

優先度順。仕様が上流ドキュメントに閉じているものを最上位とした。

1. **Store path calculator** (`libstore/store-dir-config.cc:78-155`、仕様: `doc/manual/source/protocols/store-path.md`)
   - 入力: (type, inner digest, store dir, name, references)。出力: 32 文字 Nix32 ハッシュ + `-` + name。Nix32/base32 + SHA-256 + 160bit 圧縮のみで実装可能。仕様が EBNF で完全に閉じており、**最もクリーンルーム向き**。
2. **NAR serializer/deserializer** (`libutil/archive.cc:45-120`、仕様: `doc/manual/source/protocols/nix-archive/nar.ksy`)
   - Kaitai 構造体が仕様として提供済み。任意言語で ~300 行相当。ハッシュ計算 (SHA-256) と組み合わせて content address 算出が完結。
3. **ATerm derivation parser/writer** (`libstore/derivation/aterm.cc`、仕様: `doc/manual/source/protocols/derivation-aterm.md`)
   - `Derive([outputs],[inputs],[sources],[system],[builder],[args],[env])` の S 式。パーサは素直な再産下降。`.drv` の read/write と masked form の 2 モード。
4. **Nix expression evaluator のサブセット**
   - lazy 評価 + WHNF + attrset/list/string/int/path + `let`/`with`/`if` + lambda 適用のみに限定したサブセット。`forceValue` (`eval-inline.hh:95-123`) と blackhole 判定、`callFunction` (`eval.cc:1578`) を参考にできる。**primop は `derivation`, `toString`, `map`, `filter` 程度に絞る**。フル言語 (functor・dynamic derivations・IFD) は対象外と明記。
5. **Derivation build planner (goal グラフ)**
   - `DerivationTrampolineGoal` → `DerivationGoal` → `DerivationBuildingGoal` の 3 層 + substitution の分岐 (`libstore/build/*.cc`) は、トポロジカルソートされた依存グラフ実行として単純化して再設計できる。
6. **バイナリキャッシュサーバ/クライアント (narinfo)**
   - `doc/manual/source/protocols/binary-cache/{narinfo.md,nix-cache-info.md}` が HTTP 上のプレーンテキスト/JSON プロトコルとして仕様化。HTTP GET + 署名検証のみの最小クライアントは小さい。
7. **Output registration + determinism check**
   - `registerOutputs` (`build/derivation-builder-impl.cc:106-713`) のうち「canonicalise metadata → 権限/所有者検証 → 参照スキャン → NAR ハッシュ比較」の流れは、監査可能な build パイプラインとして単独で価値がある。

## 出典 (URL・commit・ファイルパス)

- upstream: https://github.com/NixOS/nix (commit `9bf3582eafaa03e484bd086f6cccc8ea08621460`, branch `master`, version `.version` = 2.36.0)
- clone: `git clone --depth 1 https://github.com/NixOS/nix.git` (2026/10/10) → `C:\Users\neko-\AppData\Local\Temp\opencode\oss5-nix`
- 実読ファイル: `COPYING`, `README.md`, `meson.build`, `src/*/meson.build`, `src/*/meson.options`, `src/libexpr/{eval.cc,primops.cc,parser.y,lexer.l,primops/derivation.nix,nixexpr.hh相当の include/nix/expr/*.hh}`, `src/libstore/{store-dir-config.cc,local-store.cc,store-api.cc,path.cc,derivations.cc,derivation/*.cc,daemon.cc,keys.cc,restricted-store.cc,build/*.cc,unix/build/*.cc,linux/build/*.cc}`, `src/libutil/{archive.cc,hash.cc,compression.cc,serialise.cc,experimental-features.cc,signature/local-keys.cc}`, `src/libflake/{flake.cc,lockfile.cc}`, `src/nix/{main.cc,store.cc}`, `src/libmain/plugin.cc`, `flake.nix`, `HACKING.md`, `doc/manual/source/**`, `maintainers/security-reports.md`, `.github/workflows/ci.yml`, `packaging/**`

## 確信度 (high/medium/low) と未検証事項

- **high**: ライセンス表記 (COPYING 実読 + meson license タグ)、モジュール構成、ビルドシステム (meson 全面)、store path 計算仕様 (doc + 実装の対応)、NAR フォーマット、Linux サンドボックスの技術要素、依存一覧 (meson 宣言から機械抽出)、プラグイン機構。
- **medium**: 行数・ファイル数の概算 (`Measure-Object -Line` は空行・コメントを含み、CRLF 正規化に依存)。実装の網羅性 (全 primop を個別に読んでいない)。release note の範囲 (rl-2.35 以降が本リポジトリに無く、rl-next のみ)。
- **未カバー/未検証**:
  1. **ビルド・テスト未実行** (指示通り静的解析のみ)。実際のビルド可否・マトリクス成否は未検証。
  2. Windows (mingw) ビルド、Darwin サンドボックス (`.sb`) の実効性は未検証。
  3. `tests/functional/` 278 件の中身は個別未確認。fuzzing harness は未精査。
  4. S3 / aws-crt-cpp / mimalloc / toml11 等 optional 依存の実際の使用箇所は個別トレース不足。
  5. `libexpr` の coroutine (boost::context) を使った非同期評価 (`eval-profiler`・`derivePaths` 周辺) の詳細は未追跡。
  6. dynamic derivations (`masked.cc`・`Xp::DynamicDerivations`) の完全なデータフローは未追跡。
  7. 多言語バインディング (Rust 製 installer、`packaging/rust-installer`) は本タスク範囲外。
  8. 上流 GitHub の security advisory 履歴はオンライン参照しておらず、CVE 単位の評価は行っていない。

## 次アクション

1. Supervisor (asagiri) によるレビュー後、Wave 2 候補 (本レポート §9 の 1〜3) の実装着手判断。
2. `projects/software/oss5/` 配下にクリーンルーム実装を行う場合、まず store path + NAR + SHA-256 の 3 モジュールを仕様書 (`doc/manual/source/protocols/`) のみから実装し、上流コードは参照しない。
3. 実機 (Raspberry Pi / Ubuntu 24.04 aarch64) での sandbox 挙動確認は、別タスクで `nix` をビルドして検証する (本タスクでは未実施)。user namespace がコンテナ/実機で有効化されているかの確認が前提。
4. copyleft 判断は法務レビューに回し、LunaLabs 製品への直接リンクは「動的リンク + ライブラリ置換可能」方式に限定する。
5. 仕様差分の早期検知のため、上流 `doc/manual/source/protocols/**` を定期取得する仕組みを検討。

