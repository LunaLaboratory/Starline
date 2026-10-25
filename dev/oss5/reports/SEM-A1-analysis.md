# SEM-A1 Semgrep 解析・分析・リバースエンジニアリング・評価

- カテゴリ: A
- 対象: semgrep@1.180.0 / なし
- URL: https://github.com/semgrep/semgrep
- 実施日: 2026/10/11
- 実行者: SEM-A1 subagent (asagiri dispatched, category A)
- clone: branch=develop, HEAD=38a67a7eaf724fc266bf96e5705742bff8589775, depth1, clone日時=2026-10-10

> 調査方法: 静的解析のみ。`git` は一切未使用。実機接続なし。対象 clone は `depth 1` の **OSS パブリック checkout** であり、OCaml エンジン `semgrep-core`・osemgrep の**ソース一式は同梱されていない**(後述)。よって本レポートは (1) Python ラッパ `cli/`、(2) インターフェース定義 `semgrep_interfaces/`(スキーマ・ATD・proto)、(3) ビルド/CI を実読し、コア照合パイプラインはそれらの書誌的証拠から復元した。上流コードの転載は行わず file:line 参照と要約のみ。

## 要約 (3行以内)
- 本 clone は `semgrep` PyPI パッケージ(=Python ラッパ `cli/`)+ インターフェース定義 + ビルド/CI。本体エンジン `semgrep-core` はマルチコールバイナリで別途提供(在庫ソースなし)。
- ルール DSL の権威仕様は `semgrep_interfaces/rule_schema_v1.yaml`(JSON Schema)。パイプラインは「ルールJSON化→ターゲット計画→`semgrep-core -rules … -targets …` 実行→JSON 出力パース」。
- ライセンスは LGPL-2.1(pyproject は `LGPL-2.1-or-later`)。LunaLabs ではツール/CI 利用を推奨(埋込は LGPL-2.1 準拠が必要、または Wave2 クリーンルーム再実装)。

## 1. ライセンス (LICENSE 実読。SPDX ID を正確に。複数ならファイル単位で)
- ルート `LICENSE`(27030B, 実読):GNU **Lesser General Public License Version 2.1**, February 1999 の FSF 全文テキスト。ヘッダに "or later" 条項は**含まれない**(純 LGPL-2.1 テキスト)。
- `cli/LICENSE`(root シンボリックリンク):冒頭が `../LICENSE` の中身シンボリック。同一 LGPL-2.1。
- `COPYRIGHT`:Copyright (C) 2019-2024 Semgrep Inc. 「LGPL version 2.1 as published by the FSF」。補記「一部ファイルは互換ライセンスの外部ソース由来、原著作/ライセンス表示を保持」。
- `cli/pyproject.toml`:`license = "LGPL-2.1-or-later"` / `license-files=["LICENSE"]` / classifier に `Topic::Security`。→ SPDX 表現は **LGPL-2.1-or-later**(メタデータ)、実体テキストは **LGPL-2.1**。
- `cli/src/semgrep/semgrep_interfaces/`:**独自 LICENSE**(27789B, LGPL-2.1)+ `NOTICE`(LGPL-2.1)。= サブパッケージも LGPL-2.1。
- 個別 `.py/.ml` ファイル冒頭:上記 same LGPL-2.1 ヘッダを各ファイルで明示(engine.py, rule_lang.py, core_runner.py, semgrep_core.py 等)。
- **closed 部分**:Pro エンジン `semgrep-core-proprietary` / `osemgrep-pro` は別物で本 OSS repo には**ソースなし**(後述)。独自プロプライエタリ(本レポートでは評価不能・非該当)。
- 結論 SPDX: **LGPL-2.1**(実体)。メタデータ宣言は `LGPL-2.1-or-later`。ユーザ向け配布物は LGPL-2.1 準拠。

## 2. モジュール構成
本 clone の実体 = `semgrep` Python パッケージ(`cli/src/semgrep/`)+ Supply Chain(`cli/src/semdep/`)+ インターフェース定義 + ビルド/CI。`166 *.py` のうち Python が主体、OCaml は 8 `.ml`/6 `.mli`(全てインターフェース自動生成バインド)、Rust は **0 ファイル**。

- オーケストレーション(トップ `semgrep/`):`run_scan.py`/`target_manager.py`(対象ファイル選択・`.semgrepignore`)/`config_resolver.py`(設定/ルール読み込み)/`rule.py`+`rule_lang.py`(ルールモデル・YAML→検証)/`core_runner.py`(エンジン実行)/`core_output.py`(出力パース)/`engine.py`(エンジン選択)/`semgrep_core.py`(バイナリ解決)/`core_targets_plan.py`/`autofix.py`/`symbol_analysis.py`/`join_rule.py`/`exclude_rules.py`/`nosegrep.py`/`output.py`/`meta.py`/`git.py`/`rpc*.py`。
- CLI:`console_scripts/entrypoint.py`(`semgrep`)、`pysemgrep.py`、`cli.py`(click `DefaultGroup`, default=`scan`)。サブコマンド `commands/`:scan・ci・login・publish・install・mcp・wrapper。
- 出力フォーマッタ `formatter/`:text・json・sarif・gitlab_sast・gitlab_secrets・junit_xml・emacs・vim・base(拡張点)。
- MCP サーバ `mcp/`:server.py + tools(post_tool/stop/inject_secure_defaults)+ token_verifier・tracing 等(LLM 連携)。
- クラウド連携 `app/`:セッション・認証・scans。
- `semgrep_interfaces/`:スキーマ(後述)＋生成コード。`lang.json`(言語レジストリ)。
- Supply Chain `semdep/`:parsers/・matchers/・external/(=Semgrep Supply Chain / SCA)。
- **本 clone に無いもの(重要)**:OCaml エンジン `semgrep-core` および osemgrep フロントの**ソース**。root の build tree `src/` `languages/` `libs/` `interfaces/` `dune-project` は**全て不在**(存在確認済み)。`Dockerfile` はこれらを COPY して static musl バイナリをビルドする設計=フルビルドは CI の `build-test-core-*`/`sync-with-PRO` で別コンテキスト合成。本 checkout にはビルド済みバイナリのみ想定。

## 3. 中核コンポーネントのリバースエンジニアリング
コア照合エンジンの OCaml ソースは非同梱のため、以下は (A) ラッパ書誌・(B) スキーマ・(C) CLI フラグ・(D) CI 名から復元。

(A) Python 側パイプライン(`core_runner.py:930-1287` 概観):
1. ルール読込・検証(`rule_lang.py`)→ JSON 化(`rule._raw`)。
2. ルールを `{"rules":[…]}` に直列化し、**個数/サイズ/`-j` でシャーディング**(`core_runner.py:1035-1062`)。コマンド行長節約のため 1 `-rules` 約80文字目安で分割、件数次第では数百MB。
3. `-targets <file>` に対象一覧、`-j N`(`-jobs`)、`--timeout`、`-strict`、`-simple_profiling`、`-use_parmap`(`core_runner.py:1067-1077`)。
4. 実行は asyncio サブプロセス `StreamingSemgrepCore`(`core_runner.py:268`,`504-596`)。stdout をストリーム JSON。
5. `core_output.py` が `semgrep_output_v1` に型付け、`RuleMatch` 化、重複除去・ソート(`core_output.py:102-140`)=`-j` 並列でも結果順が決定的。

(B) コアの入出力仕様 = `semgrep_interfaces/`:
- ルール仕様 `rule_schema_v1.yaml`(1257 行 JSON-Schema)。下記に詳細。
- 出力仕様 `semgrep_output_v1.{atd,proto,jsonschema,py,ts}`(同一モデルの多言語生成)。コアエラー型 `SemgrepCoreError`(`core_output.py:52-99`):`PatternParseError`(ルール不良)/`PartialParsing`(部分的AST)/`ParseError`/`LexicalError` を exit code へマップ(`error.py` の code 定義参照)。= コアは「構文解析とルール解析」を区別して報告する。

(C) エンジン多様性(`engine.py`):
- `EngineType` = OSS / PRO_LANG / PRO_INTRAFILE / PRO_INTERFILE(`engine.py:33-42`)。
- OSS → `SemgrepCore.path()`=`semgrep-core`。Pro → `semgrep-core-proprietary`。**CLI 引数は共通、差し替えはバイナリパスのみ**(`core_runner.py:1157-1159` コメント実読)。
- PRO_INTERFILE のみ `-pro_inter_file`(ファイル横断、単一スキャンルート必須)+`-timeout_for_interfile_analysis`+`-group_taint_rules`(`core_runner.py:1172-1184`,`1154-1155`)。
- `has_dataflow_traces`(データフローのトレース表示)は **PRO_INTRAFILE/PRO_INTERFILE 限定**(`engine.py:186-188`)。= 汚染経路の可視化は有料エンジン。
- Pro バージョン整合は `pro-installed-by.txt` スタンプで検証(`semgrep_core.py:25`,`100-108`, `engine.py:168-180`)。

(D) 並列/パーサ技術(CI 名からの裏跡):`build-test-core-{x86,osx-arm64,osx-x86}`(コアのビルド)、`ocaml-tree-sitter-ci`/`ocaml-tree-sitter-test-languages`(OCaml×tree-sitter 統合)= 言語パーサは tree-sitter 由来だが OCaml 側。`scanner-memory-safety`(スキャナ自体のメモリ安全検査)。Python 側に tree-sitter 記述はゼロ(grep 済)。OCaml 内部モジュールは `Profiling.ml`(`core_runner.py:1067` コメント), `Exit_code.ml`/`Main.ml`(`entrypoint.py:253,257` コメント) としてのみ痕跡。**フェーズ内コア内部(照合アルゴリズム・taint データフロー実装)は本 checkout では未検証(LOW)**。

### 3-bis ルール DSL 意味論(`semgrep_interfaces/rule_schema_v1.yaml` 実読、JSON-Schema draft-07)
- トップ `rules: [...]` 必須(`:943`)。各ルール必須= id/message/languages/severity。severity enum は ERROR/WARNING/INFO + EXPERIMENTAL(INVENTORY/EXPERIMENT)+ 1.72 以降 CRITICAL/HIGH/MEDIUM/LOW(`:984-997`)。
- `mode`(`:965`)= search(既定)/taint/join/extract。new-style taint はトップ `taint:` ブロック(`:1007`)。
- 照合オペレータ(`$defs/new-pattern`・`general-pattern-content`, `:191-337`):`pattern`(ソース風 AST 一致、メタ変数 `$X`/ellipsis `...` 可)、`pattern-regex`、`patterns`(AND≒`all`)、`pattern-either`(OR≒`any`)、`pattern-not`、`pattern-inside`、`pattern-not-inside`、`pattern-not-regex`、`semgrep-internal-pattern-anywhere`。
- メタ変数制約(where/patterns-content, `:226-267`,`:539-890`):metavariable-regex(PCRE/constant-propagation 付き)、metavariable-pattern、metavariable-type/types、metavariable-name(module/modules)、metavariable-comparison(数値比較・base/strip)、metavariable-analysis(analyzer= entropy/entropy_v2/redos → シークレット・ReDoS 検出)、focus。
- taint(`:349-508`,`:998-1006`):pattern-sources/pattern-sinks/pattern-sanitizers/pattern-propagators。dataflow 解析。
- 前方互換設計:`additionalProperties: true`(`:1089-1092`)+ min-version/max-version で未知機能を致命的失敗にしない。`options` は非拘束 object なので symbolic/constant propagation・interfile 等のエンジン機能は OCaml 側で検証。
- 言語 enum(`:882-942`):約30 キー、別名多数(js/javascript, py/python, cpp/c++, kt/kotlin, tf/hcl/terraform…)。`generic`(テキスト)、`regex`、`none` も。QL は 1.180.0 で削除(CHANGELOG)。

## 4. 依存関係とサプライチェーン
- 実行時依存(`cli/pyproject.toml`):attrs・boltons~=21・click~=8.4.2・click-option-group・colorama・exceptiongroup・glom・jsonschema~=4.25.1・**mcp==1.29.0(厳密固定)**・opentelemetry-*(api/sdk/otlp/instrumentation)・packaging・peewee~=3.14・pyjwt[crypto]・requests~=2.22・rich・ruamel.yaml(>=0.18.15)+ruamel.yaml.clib==0.2.15(固定)・semantic-version・tomli・typing-extensions・urllib3~=2.0・wcmatch~=8.3・(winのみ pywin32==311)。純 Python。Python>=3.10。
- **バイナリ供給(最重要)**:`semgrep-core` は本 repo でビルドせず、**ビルド済みバイナリ**として供給。解決は `semgrep_core.py:compute_executable_path` = (1) `semgrep.bin` パッケージリソース(importlib.resources)→ (2) PATH → (3) インタプリタ同階層。`entrypoint.py:find_semgrep_core_path` も同等。`setup.py` は `linux_detect_libc()`/`get_tag()` でプラットフォーム別タグ選定。Docker では **static musl**(glibc 非依存)バイナリへ COPY(`Dockerfile:7-11`)。
- 実行時ネットワーク:レジストリ rules は `https://semgrep.projects/software/...` から取得(`config_resolver.py:85-168`, `r2c` 既定パック `:138`)。`state.app_session.authenticate()`(`cli.py:82`)・テレメトリ(metrics/telemetry.py)。
- 自身の SCA 管理:CHANGELOG に anyio(→4.14.2)/urllib3(→2.8.0) を**アドバイザリ対応で更新**した記録(1.180.0)。`pyproject [tool.uv] exclude-newer = "1 week"`(SEC-1765 コメント)= 依存のクールダウン方針。

## 5. ビルド・リレーズ構成
- CI(`.github/workflows`, jsonnet 生成含む31): `build-test-core-{x86,osx-arm64,osx-x86}`/`build-test-docker`(コアのビルド・テスト)、`sync-with-PRO`(OSS↔PRO 同期・マージ=共有バイナリ設計の実務)、`ocaml-tree-sitter-ci`/`-test-languages`(パーサ統合)、`scanner-memory-safety`(スキャナのメモリ安全検査)、`lint`/`tests`/`nightly`/`test-e2e-semgrep-ci`/`trigger-semgrep-comparison-argo`。
- Dockerfile:二段ビルド。Step1 が root の `dune`/`dune-project`/`src`/`languages`/`libs`/`interfaces` を COPY し **static musl `semgrep-core` を Alpine(3.23)でビルド**(`Dockerfile:49-58,104`)。→ これら root build tree は本 clone に無く、CI の sync/build コンテキストで合成される。
- リリース:フラグメント `changelog.d/*` を towncrier が CHANGELOG.md に集約(ヘッダ明記)。`semgrep_interfaces/.semgrep-version` が `v1.180.0` を記録し、oss-release がどの同期 commit をタグ化するか決める( bump-version ワークフローが自動更新)。
- `Makefile`: check と typecheck (mypy)、ci-test・test・e2e・osemgrep-e2e・osemgrep-qa・qa・regenerate-tests・setup。

## 6. 拡張点
- 出力フォーマッタ(`semgrep/formatter/`, `base.py` Formatter 基底, `--format <name>`):text/json/sarif/gitlab_sast/gitlab_secrets/junit_xml/emacs/vim。**新規 Formatter 追加で独自出力**が可能。
- MCP サーバ(`mcp/server.py` + tools: post_tool/stop/inject_secure_defaults、token_verifier・tracing)。`semgrep mcp` サブコマンド。LLM/エージェント連携の拡張面。依存 `mcp==1.29.0`。
- カスタムルール DSL(YAML、`rule_schema_v1.yaml` 全体がユーザ拡張面)= 第一の拡張。
- Config 解決(`config_resolver.py`):LOCAL/REMOTE-URL/REGISTRY(semgrep.dev)/Policy。
- SCA(`semdep/`):parsers/matchers で新ロックファイル・依存関係対応。
- Python パッキング(pip)なので、内部 API を import しての拡張・テストが容易(ruff/mypy 前提)。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)

### 7.1 脆弱性対応方針
- `SECURITY.md` (root, 実読): サポート対象は "latest" のみ ("This project is under active development and we do our best to support the latest versions")。報告先は `security@semgrep.com`。SLA・報奨金の明記はなし。
- advisory 対応の実例: `CHANGELOG.md:22-23` — `anyio` (4.12.1→4.14.2) と `urllib3` (2.6.3→2.8.0) を "versions with fixes for known security advisories" へ更新。
- リスク機能の既定無効化: `CHANGELOG.md:2162` — lockfileless 走査の実験フラグを `--allow-local-builds` へ改名し opt-out フラグを撤去 ("we do not plan to make the feature enabled by default")。

### 7.2 供給網・CI 堅牢化
- ワークフローの Action は **タグでなく commit SHA でピン**: `scanner-memory-safety.yml` で `actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10`・`astral-sh/setup-uv@37802adc94f370d6bfd71619e3f0bf239e1f3b78`。
- `.github/actionlint.yaml` = ワークフロー YAML の静的検査。
- `.pre-commit-config.yaml`: `detect-private-key`・`check-vcs-permalinks`・`check-symlinks`・`destroyed-symlinks`・`check-ast`・`debug-statements`・`check-yaml/json/toml/xml/merge-conflict` 等。標準 hook は `rev: v4.5.0` ピン。
- `.pre-commit-hooks.yaml`: semgrep 自身が pre-commit hook として配布される (dogfooding の一形態)。
- `cli/pyproject.toml:176` — `exclude-newer = "1 week"` (コメントに `SEC-1765`)= 依存クールダウン方針。
- 依存の厳密固定: `mcp==1.29.0`・`ruamel.yaml.clib==0.2.15` (`cli/pyproject.toml:56-87`)。
- `.github/pr-checklist.yaml`: 「読み手に意図が明快なコード」「changelog.d エントリ」を PR 要件化 (レビュー品質の担保)。

### 7.3 メモリ安全
- `scanner-memory-safety` ワークフロー: 生成 C スキャナ (`languages/*/tree-sitter/semgrep-*/lib/scanner.*`、`languages/*/tree-sitter/semgrep-*/lib/tree_sitter/**`、ruby の `scanner.c`) と `libs/ocaml-tree-sitter-semgrep/scripts/test_scanner_memory_safety.py` の変更時のみ **AddressSanitizer** 下で pytest (`uv run --project cli --locked pytest`、timeout 15 分)。`pull_request` と `push: branches: [develop]` で発火。
- Python 側は純 Python、Rust は 0 ファイル (セクション2)。C はスキャナ生成物とツールチェーン依存に限定。
- 注意: 上記パス (`languages/`・`libs/`) は本 clone に**不在** (セクション2)。= CI 定義とパス名からのみ確認した痕跡。

### 7.4 テレメトリ・通信・認証
- メトリクス送信は `SEMGREP_SEND_METRICS` で無効化可。判定: `commands/scan.py:137`・`commands/install.py:261` (`envvar=`) と `mcp/server.py:320` (`(os.environ.get("SEMGREP_SEND_METRICS") or "").lower() in ("off","0","false")`)。
- ルール取得は `https://semgrep.projects/software/...` (`config_resolver.py:85-168`、既定パック `r2c` は `:138`)。認証は `app_session.authenticate()` (`cli.py:82`)。
- OpenTelemetry (`opentelemetry-*` ~=1.37.0) + `mcp/utilities/tracing.py` で span/metrics 送出。`mcp/server.py:1051,1149` は `send_metrics=False` を使い分け。
- MCP 境界防御: `mcp/server.py:167 safe_join`・`:201 validate_absolute_path`・`mcp/utilities/token_verifier.py` (トークン検証)。`commands/ci.py:829-831` は `--enable-nosem`/`--disable-nosem` と org 全体設定の解決。

### 7.5 dogfooding
- `test-e2e-semgrep-ci.yml`: `semgrep/semgrep-nightly` Docker イメージに対し `semgrep ci` / `semgrep ci --suppress-errors` を `SEMGREP_APP_URL=https://staging.semgrep.dev` で実行。

### 7.6 本 checkout で確認できなかったこと (重要)
- `.github/` 配下に **CodeQL / Dependabot / osv-scanner / trivy / zizmor の構成ファイルは無し** (実在は CODEOWNERS・ISSUE_TEMPLATE・PULL_REQUEST_TEMPLATE・actionlint.yaml・stale.yml・workflows のみ)。
- OSS repo 自身の SAST セルフスキャンワークフロー (semgrep ci on self) は見当たらない (上流の社内運用や別 repo の可能性)。
- = 上流のセキュリティ運用の全容は非公開。本節は**実読できた範囲のみ**を記す。

## 8. LunaLabs での評価 (採否・方式・リスク・copyleft 注意)

### 8.1 判定
| 用途 | 判定 | 条件 |
| --- | --- | --- |
| スキャンツールとして CI/ローカル利用 | ◎ 採用 | テレメトリ無効化・ルール固定・ライセンス表記の同梱 |
| Python ラッパ (`cli/`) を LunaLabs 製品へ同梱 | △ 要検討 | LGPL-2.1 準拠 (ソース提供・同一ライセンス・差し替え可否) の実装が必要 |
| `semgrep-core` バイナリの再頒布 | ○ 可 | static musl バイナリで Linux 配布と相性良。LGPL 表記を添える |
| 中核エンジンの組込・改造 | × 非推奨 | ソース非公開 (バイナリ) + 改変しても LGPL。独自性が出せない |
| コアの clean-room 再実装 | ○ 推奨 (Wave 2) | 仕様 (`rule_schema_v1.yaml` 等) は文書化済み。セクション9 |

### 8.2 推奨運用方式 (LunaLabs の閉域寄り運用向け)
1. 実行基盤: `pip install semgrep` (純 Python, Python>=3.10) または公式 Docker イメージ (musl static バイナリ)。
2. 閉域化: 環境変数 `SEMGREP_SEND_METRICS=off` (7.4) + `--config` はローカル YAML のみ指定 (`config_resolver` の REGISTRY 解決を避け、`semgrep.dev` への到達を防ぐ)。
3. ルール管理: 独自ルールを repo 内 `*.yaml` で管理 (`rule_schema_v1.yaml` 準拠)。Semgrep Registry に依存しない。
4. 実機 (alice-server, aarch64) では `semgrep_core.py` の解決順 (1) `semgrep.bin` パッケージ → (2) PATH → (3) インタプリタ同階層 を確認し、aarch64 バイナリ提供有無を要確認 (**未検証**)。
5. 出力は SARIF (`--format sarif`) にし LunaLabs の集計へ流用 (9 で再実装も容易)。

### 8.3 リスク
- LGPL 再頒布条件の準拠コスト。中核はバイナリで監査不可 = 「検証不能の依存」を許容するか判断が必要。
- 既定のネットワーク動作 (registry 取得・テレメトリ・App 認証) が ON。閉域網では全無効化の検証が必要。
- 依存追従: `mcp==1.29.0`・`ruamel.yaml.clib==0.2.15` の固定と、上流の `exclude-newer` クールダウン方針による更新の遅さ (LunaLabs 側では扱いやすい)。
- CLI 破壊的変更 (CHANGELOG に機能改名の実績多数) は、CI 組み込み時はバージョンピンで吸収。
- ReDoS / シークレット系 (`metavariable-analysis` の `redos`・`entropy`) を自作する場合は性能・誤検知テストが LunaLabs 側の負担になる。

### 8.4 copyleft 注意 (実読ベースの精緻な区別)
- ルート `LICENSE` (27030B, 実読): **LGPL-2.1 単一** (FSF 全文、"or later" 条項は含まれない)。
- `cli/pyproject.toml:23` — `license = "LGPL-2.1-or-later"` = **SPDX 宣言**。テキストと宣言が不一致。配布物は宣言側に合わせるのが自然と推測されるが、**法務判断事項** (7節・出典に対応)。
- `cli/src/semgrep/semgrep_interfaces/` (LGPL-2.1 + **linking exception**): README 実読に "licensed under the terms of the LGPL 2.1 with **OCaml-LGPL-linking-exception**" と明記。`LICENSE` (525 行 / 27789B) は root LICENSE と**非同一** (差異を実読: (a) FSF 住所表記 `<https://fsf.org/>`、**(b) Preamble 直後に clause 6 の追加要件を免除する linking exception 段落 (L13-27, "As a special exception to the GNU Library General Public License ... you may link, statically or dynamically, a 'work that uses this library' ... distribute that executable file under terms of your choice, without any of the additional requirements listed in clause 6")**、(c) 署名例の差)。→ 生成型 (`semgrep_output_v1.py` 等) をアプリから使っても clause 6 の追加義務は及ばないという上流の設計。LunaLabs が出力型のみ利用する分には大きな軽減要素 (解釈は法務確認事項)。
- **vendored third-party (LGPL 影響外)**: `semdep/external/parsy/` = **MIT** (Copyright (c) 2013 Jeanine Adkisson) / `semdep/external/packaging/` = **Apache-2.0 OR BSD-2-Clause** (LICENSE に "either of the licenses found in LICENSE.APACHE or LICENSE.BSD") / `semgrep/external/git_url_parser.py` = **MIT** (coala/git-url-parse fork, Copyright (c) 2017 John Dewey) / `semgrep/external/pymmh3.py` = **public domain** ("placed in the public domain")。
- symlink: `cli/LICENSE` は `../LICENSE` へのシンボリック (Windows checkout では内容が `../LICENSE` の 10B 平文として出現 = 実害なし)。
- submodule: `.gitmodules` に列挙があるのは `tests/semgrep-rules` (returntocorp/semgrep-rules) のみ。一方 `tests.yml` は `cli/src/semgrep/semgrep_interfaces` に対しても `git submodule update --init --recommend-shallow` を実行し、interfaces の README も "meant to be used as a submodule" と説明。本 clone では interfaces は平文ファイルとして存在 (ネスト `.git` なし)。
- Pro 系 (`semgrep-core-proprietary`・`osemgrep-pro`) は別 repo のプロプライエタリで本 repo 外。

### 8.5 結論 (1行)
「ツールとしては即採用可。ただし既定の通信・テレメトリは必ず閉じること。製品へのソース同梱は copyleft 判断待ち。中核まで欲しければ clean-room (セクション9) が LunaLabs の道。」

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)

Wave 2 想定: 「Semgrep 互換の静的解析ツールを LunaLabs が内製する」。以下は**本 clone に実在する部品**単位。各項目に (a) 役割 (b) 参照 file:line (c) clean-room 向きの理由を書く。**上流ソースの写経は禁止 (LGPL 汚染)。入力は仕様 (`rule_schema_v1.yaml`・`semgrep_output_v1.atd`・`lang.json`・公開 docs) のみ。**

### 優先度 A (仕様が文書化されており clean-room 最適)
1. **ルール DSL パーサ/バリデータ** — `cli/src/semgrep/rule_lang.py` (895 行) + `rule.py`。YAML→JSON-Schema 検証 (`:90 RuleSchema`, `:766-813`)、min/max-version 互換除去 (`:555-619`)、検証エラーの span 復元 (`:657`, `:718`, `:847-887`)。仕様 = `semgrep_interfaces/rule_schema_v1.yaml` (1257 行, JSON-Schema)。エラー文言の一致は避け、判定論理のみ仕様から再実装。
2. **`nosemgrep` 抑制注釈** — `cli/src/semgrep/constants.py:82-119` (`NOSEM_INLINE_RE`・`NOSEM_INLINE_COMMENT_RE`・`NOSEM_PREVIOUS_LINE_RE`)。注記正規表現は flake8 流用を宣言しているため、**flake8 公開仕様を出典にする**のが正当。小さく明確で clean-room 最適。
3. **ターゲティング (対象ファイル選択)** — `cli/src/semgrep/target_manager.py` (1377 行; `FileTargetingLog:172`, `ScanningRoot:579`, `TargetManager:851`, `convert_filename_includes_to_gitignore:563`)。`.semgrepignore` (gitignore 記法) の解釈が主機能。再実装なら ignore ライブラリ (pathspec 系) で代替可。サイズ上限 `DEFAULT_MAX_TARGET_SIZE = 1000000` 等の定数は OCaml `Find_targets.ml` と coupling である旨がインラインコメント (`constants.py`) に明記。
4. **SARIF 出力フォーマッタ** — `cli/src/semgrep/formatter/{base.py 148 行, sarif.py 90 行}`。SARIF 2.1.0 への単純マッピング。`formatter/__init__.py` に名前空間。
5. **結果モデル・重複除去・決定的ソート** — `cli/src/semgrep/core_output.py` (140 行; `core_error_to_semgrep_error:52`, `core_matches_to_rule_matches:102`)。型仕様 = `semgrep_interfaces/semgrep_output_v1.atd` (+ .py/.ts/.proto/.jsonschema 生成)。`-j` 並列でも結果順が決定的、という要件は再利用価値が高い。

### 優先度 B (規模中・自己完結)
6. **lockfile パーサ (SCA)** — `cli/src/semgrep/semdep/parsers/*.py` (cargo・composer・gem・go_mod・gradle・maven_install・mix・packages_lock_c_sharp・pipfile・pnpm・poetry・pom_tree・pubspec_lock・requirements・swiftpm・yarn、パーサ計 28 ファイル) と `semdep/matchers/*.py` (base・bazel・gradle・pip_requirements・sbt)。純パーサで他から独立。**ただし parsy (MIT) / packaging (Apache-2.0 or BSD) を vendored している点に注意 (8.4)**。
7. **MCP 連携フック** — `cli/src/semgrep/mcp/hooks/{post_tool,stop,inject_secure_defaults,supply_chain}.py` + `utilities/{token_verifier,tracing,utils}.py`。`mcp/server.py` (1461 行) のうち境界防御 (`safe_join:167`, `validate_absolute_path:201`) は設計参考になる。LunaLabs の LLM 運用方針次第で優先度変動。

### 優先度 C (工事大・差し替え前提)
8. **コア照合エンジン (pattern/regex 一致・taint dataflow)** — **本 clone にソース無し**。仕様は `rule_schema_v1.yaml` の照合オペレータ (`:191-337` の pattern/patterns/pattern-either/pattern-not/pattern-inside/metavariable-*) と taint (`:349-508`, `:1007`) のみ。言語 AST が必要なため tree-sitter 系パーサの同梱が条件。Wave 2 では最初期 (A1-5 相当) は **generic / regex モード限定エンジン**にして、言語パーサは後続 Wave に回すのが現実的と推測。
9. **並列スケジューリング / ルールのシャーディング** — `cli/src/semgrep/core_runner.py:1035-1077` (1 `-rules` 約80文字目安で分割するのはコマンド行長制約への対処)。Python 内再実装なら IPC/JSON 直渡しにでき、工程そのものが不要。再実装では簡略化を推奨 (真似しない)。
10. **autofix (自動修正)** — `cli/src/semgrep/autofix.py` (96 行; `apply_fixes:49`)。A/B/C の部品が揃ってから (既存エンジンに依存しない単純実装)。

### 推奨する Wave 2 骨格 (LunaLabs 案・推測を含む)
「ルール YAML → バリデータ (9.1) → 対象選択 (9.3) → エンジン (9.8 の generic/regex 版) → 結果 JSON (9.5) → SARIF (9.4)」の順で縦串を通し、エンジンだけ差し替え可能にする。抑制注釈 (9.2) は最後に掛けるフィルタとして実装。= OSS 互換の「骨格」だけを clean-room で確保し、差分は LunaLabs 固有のルール・集計・エージェント連携に割く。

## 出典 (URL・commit・ファイルパス)
- upstream: `https://github.com/semgrep/semgrep` (branch `develop`)、clone パス `C:\Users\neko-\AppData\Local\Temp\opencode\oss5-semgrep`、HEAD `38a67a7eaf724fc266bf96e5705742bff8589775`、depth 1、clone 2026-10-10 (セクション0 の clone 欄より)。clone の存在確認のみ。`git` コマンドは一切未使用。
- ライセンス/方針: `LICENSE` (27030B)・`COPYRIGHT` (710B)・`SECURITY.md`・`cli/LICENSE` (symlink 平文 10B)・`cli/pyproject.toml` (:23-24, :56-87, :176)・`.gitmodules`・`cli/src/semgrep/semgrep_interfaces/{LICENSE 27789B/525行, NOTICE 615B, README.md, .semgrep-version}`・`cli/src/semgrep/external/{git_url_parser.py, pymmh3.py}`・`cli/src/semdep/external/{packaging/LICENSE 200B, parsy/LICENSE 1153B}`
- セキュリティ運用: `.github/workflows/scanner-memory-safety.yml`・`.github/workflows/tests.yml`・`.github/workflows/lint.yml`・`.github/workflows/test-e2e-semgrep-ci.yml`・`.github/pr-checklist.yaml`・`.github/actionlint.yaml`・`.pre-commit-config.yaml`・`.pre-commit-hooks.yaml`・`CHANGELOG.md` (:22-23, :2162)
- 解析対象コード: `cli/src/semgrep/{constants.py, rule_lang.py, rule.py, target_manager.py, core_output.py, core_runner.py, autofix.py, engine.py, semgrep_core.py, config_resolver.py, mcp/server.py, mcp/hooks/*.py, mcp/utilities/*.py, commands/{scan,install,ci}.py, semdep/parsers/*.py, semdep/matchers/*.py, formatter/*.py}`・`cli/src/semgrep/semgrep_interfaces/{rule_schema_v1.yaml, semgrep_output_v1.atd, lang.json, generate.py}`
- 調査手段: read-only のファイル読取・glob・grep のみ。実機接続なし・ネットワーク取得なし。

## 確信度 (high/medium/low) と未検証事項
- **high (実読で確認)**: ライセンス SPDX (root LICENSE = LGPL-2.1 全文 / interfaces LICENSE = LGPL-2.1 + linking exception / `pyproject` 宣言は `LGPL-2.1-or-later`)、vendored 3 者ライセンス (MIT・public domain・Apache-2.0 or BSD)、`SECURITY.md` の内容、scanner-memory-safety の AddressSanitizer 実行と SHA ピン、`SEMGREP_SEND_METRICS` による無効化、各ファイルの行数・主要クラス/関数名、`.gitmodules` と `tests.yml` の submodule 初期化行。
- **medium**: セクション3 の中核挙動 (コア内部照合・taint dataflow) は wrapper・スキーマ・CI 名からの推論。9 の Wave 2 推奨構成と優先度は設計提案 (推測を含む)。
- **low**: 上流の内部セキュリティ運用 (SAST/SCA セルフスキャンの実際の頻度、CVE 対応 SLA、脆弱性報奨金) は非公開。
- **未検証事項**:
  1. 実 OCaml エンジン `semgrep-core` のソース・照合アルゴリズム・taint 実装 (本 clone に非同梱。`src/`・`languages/`・`libs/`・`interfaces/`・`dune-project` は不在)。
  2. Pro エンジン (`semgrep-core-proprietary`・`osemgrep-pro`) は別 repo で本調査外。
  3. ルート LICENSE と `pyproject` の "or later" 不一致の upstream の意図 (誤記か慣習的宣言か)。
  4. `tests/semgrep-rules` submodule の中身 (本 checkout では取得状態を確認していない)。
  5. セクション2 のモジュール一覧に列挙された `nosegrep.py` は本 clone に**存在しない**。`nosemgrep` 注釈処理は `constants.py` + 出力側 (`core_output.py`・`commands/ci.py:829-831`) で実施。過去バージョンの名残と推測 (既存セクションの修正は Supervisor 判断へ)。
  6. aarch64 (Raspberry Pi 4) 向け `semgrep-core` バイナリ提供の有無 (実機では未確認)。
  7. `mcp==1.29.0` 等の厳密固定依存への既知脆弱性の有無 (オンライン調査未実施)。
  8. linking exception (8.4) の法的解釈 = 法務確認事項。

## 次アクション
1. Wave 2 起票: セクション9 の優先度 A (1. ルール DSL バリデータ / 2. `nosemgrep` / 3. ターゲティング / 4. SARIF / 5. 結果モデル) を LunaLabs 内製スコープ候補として提案。仕様入力は `rule_schema_v1.yaml` と `semgrep_output_v1.atd` に限定し、写経禁止を明記。
2. 法務確認: (a) LGPL-2.1 の "or-later" 宣言とテキストの不一致、(b) interfaces の linking exception の解釈、(c) vendored 3 者コードのみを抽出利用する可否。
3. 閉域運用検証 (要ユーザー承認・実機接続): `SEMGREP_SEND_METRICS=off` + ローカルルールのみで alice-server 上に offline scan を 1 回実施。本タスクではネットワーク・実機接続は未実施。
4. 依存の脆弱性調査 (`mcp==1.29.0`・`ruamel.yaml.clib==0.2.15`) はオンライン可否の判断後に実施 (現在未調査)。
5. Wave 2 エンジン方針の決定: 「generic/regex 限定エンジン」か「言語パーサ同梱のフル再実装」か。決定後に工数見積を作成。
6. 本レポートの `nosegrep.py` 記載 (5) の扱いを Supervisor と合意 (追記注記か修正か)。

> 本追記分はセクション7-9・出典・確信度・次アクション。以降の検証で内容が更新された場合、このファイルは**履歴追記のみ**の方針に従い、新セクションとして追記する (既存行は修正しない)。

