import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
# GetProp は String を取る
s = s.replace('ops.push(Op::GetProp);\n    ops.push(Op::Call(0));', 'ops.push(Op::GetProp("next".to_string()));\n    ops.push(Op::Call(0));', 1)
for k in ("done", "value"):
    old = 'ops.push(Op::ConstString("%s".to_string()));\n    ops.push(Op::GetProp);' % k
    new = 'ops.push(Op::ConstString("%s".to_string()));\n    ops.push(Op::GetProp("%s".to_string()));' % (k, k)
    s = s.replace(old, new)
io.open(p, "w", encoding="utf-8").write(s)
print("getprop fixed")

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
old = """                match &func.body {
                    GenBody::Func(f) => f.name.clone(),
                    _ => "?".to_string(),
                },"""
new = """                func.name.clone(),"""
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("func name fixed")
