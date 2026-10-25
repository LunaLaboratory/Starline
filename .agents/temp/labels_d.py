import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """            inner.finally_stack = outer.finally_stack.clone();
            inner.parent = Some(Box::new(outer));"""
new = """            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルはこのループが拾う (無ければそのまま)。
            inner.label = outer.label.take();
            inner.parent = Some(Box::new(outer));"""
cnt = s.count(old)
assert cnt == 6, ("loops", cnt)
s = s.replace(old, new)
io.open(p, "w", encoding="utf-8").write(s)
print("all 6 loops take label")
