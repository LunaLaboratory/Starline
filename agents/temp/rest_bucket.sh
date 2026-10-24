#!/bin/bash
cat "$HOME/test262/test/language/statements/try/dstr/ary-ptrn-rest-ary-empty.js" | tail -12
echo "=== elision ==="
cat "$HOME/test262/test/language/statements/for-of/dstr/let-ary-ptrn-rest-ary-elision.js" | tail -10
