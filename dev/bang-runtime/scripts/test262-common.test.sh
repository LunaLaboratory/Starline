#!/bin/bash
# Focused regression tests for the Test262 shell runner's frontmatter/policy
# helpers. No corpus, engine binary or cargo build is required.
#
#   bash scripts/test262-common.test.sh
#
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/test262-common.sh"

failed=0
check() {
  local name="$1" expected="$2" actual="$3"
  if [ "$expected" = "$actual" ]; then
    echo "ok - $name"
  else
    echo "NOT OK - $name: expected [$expected] got [$actual]"
    failed=$((failed + 1))
  fi
}

tmp="$(mktemp -d)"
printf '%s\n' \
  '/*---' \
  'description: parsing fixture' \
  'includes: [assert.js, sta.js]' \
  'flags:' \
  '  - onlyStrict' \
  '  - generated' \
  '---*/' \
  'assert(true);' > "$tmp/lf.js"
sed 's/$/\r/' "$tmp/lf.js" > "$tmp/crlf.js"
tr '\n' '\r' < "$tmp/lf.js" > "$tmp/cr.js"

# The CR-only variant is the regression: the old awk saw one record and lost
# the whole frontmatter block.
check 'LF frontmatter extracted'    '1' "$(t262_frontmatter "$tmp/lf.js"  | grep -c 'includes:')"
check 'CRLF frontmatter extracted'  '1' "$(t262_frontmatter "$tmp/crlf.js" | grep -c 'includes:')"
check 'CR-only frontmatter extracted' '1' "$(t262_frontmatter "$tmp/cr.js" | grep -c 'includes:')"

front="$(t262_frontmatter "$tmp/lf.js")"
check 'inline includes parsed' \
  'assert.js,sta.js,' \
  "$(printf '%s\n' "$front" | t262_list_values includes | tr '\n' ',')"
check 'multiline flags parsed' \
  'onlyStrict,generated,' \
  "$(printf '%s\n' "$front" | t262_list_values flags | tr '\n' ',')"

if t262_has_flag "$front" onlyStrict; then r=1; else r=0; fi
check 'multiline onlyStrict detected' '1' "$r"
if t262_has_flag "$front" async; then r=1; else r=0; fi
check 'absent async flag not detected' '0' "$r"

if t262_is_fixture "test/x/y_FIXTURE.js"; then r=1; else r=0; fi
check 'fixture detected' '1' "$r"
if t262_is_fixture "test/x/y.js"; then r=1; else r=0; fi
check 'regular test is not a fixture' '0' "$r"

T262_HARNESS_POLICY=starail-test262-prelude-v1
if t262_include_supported isConstructor.js; then r=1; else r=0; fi
check 'v1 does not support isConstructor.js' '0' "$r"
check 'v1 run flag' '--test262-v1' "$(t262_run_flag)"
check 'v1 module run flag' '--test262-module-v1' "$(t262_module_run_flag)"

T262_HARNESS_POLICY=starail-test262-prelude-v2-candidate
if t262_include_supported isConstructor.js; then r=1; else r=0; fi
check 'v2 supports isConstructor.js' '1' "$r"
if t262_include_supported decimalToHexString.js; then r=1; else r=0; fi
check 'v2 keeps UShr helper unsupported' '0' "$r"
if t262_include_supported nativeFunctionMatcher.js; then r=1; else r=0; fi
check 'v2 keeps native-fn matcher unsupported' '0' "$r"
check 'v2 run flag' '--test262' "$(t262_run_flag)"
check 'v2 module run flag' '--test262-module' "$(t262_module_run_flag)"

if [ "$failed" -ne 0 ]; then
  echo "FAILED: $failed check(s)"
  exit 1
fi
echo 'all shell regression checks passed'
