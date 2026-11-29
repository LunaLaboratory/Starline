#!/bin/bash
# Test262 の段階導入ランナー (Starail / starail-engine)。
#
# 前提:
#   - test262 のチェックアウトがローカルにあること (既定: ~/test262)
#   - git clone --depth 1 https://github.com/tc39/test262.git ~/test262
#
# 方針は test262-common.sh を参照。カテゴリ別ランナーは test262-<category>.sh。
#
# 使い方:
#   bash dev/bang-runtime/scripts/test262.sh
#   TEST262_DIR=~/test262 TEST262_DIRS=test/language/expressions bash .../test262.sh
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/test262-common.sh"

TEST262_DIRS="${TEST262_DIRS:-test/language/statements/block test/language/statements/break test/language/statements/continue test/language/statements/if test/language/statements/switch test/language/statements/while test/language/statements/try test/language/statements/for-of test/language/expressions/assignment}"

t262_run_category "core (statements/expressions)" "$(t262_report_path test262-log.md)" $TEST262_DIRS
