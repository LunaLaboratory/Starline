# Test262 ランナー (Starail / suzume)

`dev/bang-runtime/scripts/` 配下の Test262 ランナー群。

## 修正点 (2026/11/29)

1. **starail-engine パス**: 旧 `crates/bang-engine` を `crates/starail-engine` に修正。CLI も `starail` (`run_file`) に統一。
2. **LF 改行**: 全スクリプトを LF のみに統一 (CRLF だと WSL の bash が `^M` を読み取り失敗する)。
3. **cc ラッパー**: WSL には system `cc` が無いため、`cc-wrapper.sh` が `zig cc` を呼ぶ。ランナーが `/tmp/starail-t262-bin/cc` に配置し PATH 先頭に追加する。`ZIG`  env で zig の場所を上書き可。
4. **共通化**: `test262-common.sh` に判定ロジックを集約。カテゴリランナーは薄いラッパー。

## ファイル

| ファイル | 役割 |
|----------|------|
| `test262-common.sh` | 共通ヘルパ (`t262_run_category`, env セットアップ, frontmatter 解析) |
| `cc-wrapper.sh` | zig cc ラッパー (cargo の C コンパイラ require を満たす) |
| `test262.sh` | 旧来の core (statements/expressions) ランナー。レポートは `reports/test262-log.md` |
| `test262-<cat>.sh` | カテゴリランナー (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray / array) |
| `test262-array.sh` | Array カテゴリ。`Array` + `ArrayIteratorPrototype` を走査し、ES2023+ の toSorted/toReversed/toSpliced/with を `T262_EXCLUDE` で除外 |

## 使い方

```bash
bash dev/bang-runtime/scripts/test262.sh                 # core
bash dev/bang-runtime/scripts/test262-symbol.sh          # Symbol カテゴリ
TEST262_DIR=~/test262 T262_TIMEOUT=10 bash dev/bang-runtime/scripts/test262-regexp.sh
```

### 環境変数

| 変数 | 既定 | 説明 |
|------|------|------|
| `TEST262_DIR` | `$HOME/test262` | test262 チェックアウト |
| `T262_TIMEOUT` | `10` | 1ファイルのタイムアウト秒 |
| `T262_NO_BUILD` | `0` | `1` で cargo build をスキップ |
| `T262_ENGINE_DIR` | `<script>/../crates/starail-engine` | ビルド対象 |
| `T262_RUN` | `<engine>/target/debug/examples/run_file` | 実行バイナリ |
| `T262_REPORT_DIR` | `<script>/../reports` | レポート出力先 |
| `T262_STRICT_NEGATIVE` | (removed) | obsolete: strict phase/error-class validation is now the only policy; `--test262-negative` is always used for negative tests |

WSL のメモリが逼迫している場合は、ビルド時に以下を設定すると並列 rustc とデバッグ情報による消費を抑えられる
(カテゴリランナーは `T262_NO_BUILD=1` でビルドをスキップできるため、再ビルド時のみ必要):

```bash
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo build --example run_file
```

カテゴリは必ず1つずつ順番に実行し、`cargo` / `rustc` を並列で走らせないこと。

### DrvFS 上のビルドについて

`/mnt/d` (Windows マウント) 上で `cargo build` すると `Input/output error (os error 5)` が出ることがある。
その場合は WSL ネイティブ領域にコピーを作り、`T262_ENGINE_DIR` / `T262_RUN` をそちらへ、
`T262_REPORT_DIR` をリポジトリ側 `reports/` へ指定して実行する:

```bash
cp -a dev/bang-runtime ~/starail-t262/bang-runtime
cd ~/starail-t262/bang-runtime/crates/starail-engine && cargo build --example run_file
T262_ENGINE_DIR=~/starail-t262/bang-runtime/crates/starail-engine \
T262_RUN=~/starail-t262/bang-runtime/crates/starail-engine/target/debug/examples/run_file \
T262_REPORT_DIR=/mnt/d/Workspace/worktree/test262-runner/dev/bang-runtime/reports \
T262_NO_BUILD=1 bash ~/starail-t262/bang-runtime/scripts/test262-symbol.sh
```

## 判定方針 (意味論変更なし)

- frontmatter (`/*--- ... ---*/`) を読み、`negative:` は phase / error class の両方が厳密に一致した場合のみ pass とする。
  `run_file --test262-negative` が parse / early / runtime のどの phase でどの error class を出したかを報告し、
  frontmatter の `phase` / `type` と一致した場合のみ pass とする。
  (エンジン意味論は変更しない。parser / compiler / VM の既存 entry point を段階的に呼ぶだけ。)
  phase と error class の両方が厳密一致 (approximate pass なし)。
- `run_source_test262` が `includes:` に応じた生成プリュードを前置する。対応 include は
  `assert.js` / `sta.js` / `compareArray.js` / `propertyHelper.js` / `detachArrayBuffer.js`。
  未知の include は skip。
- `assert.throws` / `compareArray` / `$262` はプリュード + Rust 組込みで対応するため skip しない
  (詳細は `reports/test262-harness.md`)。`flags: module|async` は skip。
- ランナーはテスト実行とレポート生成のみを行い、通常のランタイム意味論は変更しない。
  Test262 専用の組込みは `install_test262()` にのみ追加される。

### 低メモリ設定

並列ビルドはメモリを大量に消費するため、専用 target dir と単一ジョブを使う:

```bash
CARGO_TARGET_DIR=/mnt/e/starail-target-test262-harness-compat \
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo test -j 1 --test test262_harness
```

## ES2022 coverage wave1 (frozen manifest)

`test262-coverage-plan.py` reconstructs the exact 23-category integrated baseline
from the published report directory lists and the Array ES2023+ exclusion. It
validates 17,577 evaluated paths and writes the disjoint 29,886-path remainder
as ten deterministic category lists. `test262-coverage-run.sh` executes one
list with the existing prelude and approximate-negative policy, writing raw
per-path TSV rows. Existing rows are resumed, not duplicated.
`test262-coverage-wave1.sh` runs all categories sequentially and acquires the
Test262/Cargo slot separately for each category.

```bash
# Build once; every Cargo command uses the shared Cargo slot.
CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-coverage \
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo build -j 1 --manifest-path /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/crates/starail-engine/Cargo.toml \
  --example run_file

# Plan from Windows or WSL (use the corresponding corpus path).
python dev/bang-runtime/scripts/test262-coverage-plan.py \
  --manifest dev/bang-runtime/test262-es2022-manifest.json \
  --corpus D:/test262 \
  --baseline-dir dev/bang-runtime/reports/reeval-integrated-20261130 \
  --output dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1

# Run sequentially; each category is serialized with Cargo by the verify slot.
TEST262_DIR=/mnt/d/test262 T262_NO_BUILD=1 \
T262_RUN=/mnt/e/starail-target-es2022-coverage/debug/examples/run_file \
T262_COVERAGE_DIR=/mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1 \
T262_VERIFY_SLOT=/mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh \
bash dev/bang-runtime/scripts/test262-coverage-wave1.sh

# Validate all 29,886 raw rows, then write totals, hashes and path manifests.
python dev/bang-runtime/scripts/test262-coverage-report.py \
  --plan dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/coverage-plan.json \
  --scope-audit dev/bang-runtime/reports/reeval-integrated-20261130/test262-scope-audit.json \
  --raw-dir dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw \
  --output dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1 \
  --repo . --binary /mnt/e/starail-target-es2022-coverage/debug/examples/run_file
```

Coverage means visited with a recorded pass/fail/skip, not conformance. The
published integrated baseline and this branch-local wave remain separate; the
coverage union is not a merged-branch or same-binary result. Strict negative
phase/class validation is not enabled. **ES2022 is not claimed.**

<!-- generated by amane-cov 2026/11/30 -->
