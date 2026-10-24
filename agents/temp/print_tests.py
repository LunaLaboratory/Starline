from pathlib import Path
paths = [
 "test/language/statements/for-of/dstr/array-rest-iter-rtrn-close.js",
 "test/language/expressions/assignment/dstr/array-rest-lref.js",
]
base = Path("/home/nekomakura/test262")
for p in paths:
    print("="*80)
    print("PATH:", p)
    text = (base/p).read_text(encoding="utf-8")
    print("LENGTH:", len(text))
    lines = text.splitlines()
    for line in lines[-120:]:
        print(line)
    print()