import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
old = '"console.log(eval(\'1 + 2\')); console.log(eval(\'true\')); console.log(eval(\'[1, 2].join("-")\'));",'
new = '"console.log(eval(\'1 + 2\')); console.log(eval(\'true\')); console.log(eval(\'[1, 2].join("-")\'));",'
# 安全のため内部の " をエスケープする
new = '"console.log(eval(\'1 + 2\')); console.log(eval(\'true\')); console.log(eval(\'[1, 2].join(\\\"-\\\")\'));",'
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("escaped")
