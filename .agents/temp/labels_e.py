import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """            let outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルはこのループが拾う (無ければそのまま)。
            inner.label = outer.label.take();"""
new = """            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルはこのループが拾う (無ければそのまま)。
            inner.label = outer.label.take();"""
cnt = s.count(old)
assert cnt == 6, ("loops", cnt)
s = s.replace(old, new)
io.open(p, "w", encoding="utf-8").write(s)
print("mut outer ok")
