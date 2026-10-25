import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = """                let vals = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.values はオブジェクトが必要")?
                    .values()
                    .cloned();
                self.heap.alloc_arr(vals)"""
new = """                let vals: Vec<Value> = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.values はオブジェクトが必要")?
                    .values()
                    .cloned()
                    .collect();
                self.heap.alloc_arr(vals)"""
assert s.count(old) == 1, ("values", s.count(old))
s = s.replace(old, new, 1)

old = """                if let Some(Value::Obj(_)) = desc {"""
new = """                if matches!(desc, Value::Obj(_)) {"""
assert s.count(old) == 1, ("desc", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("type fixes ok")
