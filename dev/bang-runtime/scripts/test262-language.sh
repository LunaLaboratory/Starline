#!/bin/bash
# Test262 language subsets for the strict-language lane (crash31-04).
# No runtime semantics changes -- runner only.
#
# Env (in addition to test262-common.sh):
#   T262_REPORT_DIR   report output dir (default: <repo>/reports/language)
#   T262_RUN          prebuilt run_file binary (set to skip cargo build)
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/test262-common.sh"

PREFIX="${T262_LANG_PREFIX:-crash31-04}"

t262_run_category "LanguageStrict" \
  "$(t262_report_path ${PREFIX}-strict.md)" \
  test/language/directive-prologue \
  test/language/global-code \
  test/language/function-code \
  test/language/identifier-resolution

t262_run_category "LanguageEval" \
  "$(t262_report_path ${PREFIX}-eval.md)" \
  test/language/eval-code

t262_run_category "LanguageWith" \
  "$(t262_report_path ${PREFIX}-with.md)" \
  test/language/statements/with

t262_run_category "LanguageClass" \
  "$(t262_report_path ${PREFIX}-class.md)" \
  test/language/statements/class/strict-mode \
  test/language/statements/class/syntax/early-errors \
  test/language/statements/class/definition \
  test/language/statements/class/subclass \
  test/language/statements/class/elements/syntax \
  test/language/expressions/class/definition

t262_run_category "LanguageGenerator" \
  "$(t262_report_path ${PREFIX}-generators.md)" \
  test/language/statements/generators \
  test/language/expressions/generators

t262_run_category "LanguageIterationEnv" \
  "$(t262_report_path ${PREFIX}-iteration-env.md)" \
  test/language/statements/for-in \
  test/language/statements/let \
  test/language/block-scope
