import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
# eval の if テスト: then 側は空なので何も出ない (catch は来ない)
old = 'assert_eq!(vm.host.lines, vec!["then", "else2", "caught", "end"]);'
new = 'assert_eq!(vm.host.lines, vec!["then", "else2", "end"]);'
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("expectation fixed")
