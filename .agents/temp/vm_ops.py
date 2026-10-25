import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Op enum
old = """    /// 分割代入用: undefined なら既定値を積む (それ以外は何もしない)。
    DupIfUndefined,"""
new = """    /// 分割代入用: 先頭が null/undefined なら値を捨てて飛ぶ (既定値へ分岐)。
    JumpIfNullish(usize),
    /// 配列の from 以降を切り出す (rest 用)。
    SliceFrom(usize),
    /// オブジェクトから指定キーを除いたコピーを作る (rest 用)。
    ObjectRest(Vec<String>),"""
assert s.count(old) == 1, ("enum", s.count(old))
s = s.replace(old, new, 1)

# 2) DupIfUndefined を SliceFrom/ObjectRest 実装に置換
old2 = """                // 分割代入: undefined なら先頭を捨てる (既定値が後に積まれる)。
                Op::DupIfUndefined => {
                    let v = self.stack.last().ok_or("スタック不足")?.clone();
                    if self.nullish(&v) {
                        self.stack.pop();
                    }
                }"""
new2 = """                // 分割代入: 配列の from 以降を切り出す。
                Op::SliceFrom(from) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let items = self
                        .heap
                        .as_array(&v)
                        .ok_or("rest の対象は配列が必要")?;
                    let rest: Vec<Value> = if from <= items.len() {
                        items[from..].to_vec()
                    } else {
                        Vec::new()
                    };
                    let rv = self.heap.alloc_arr(rest);
                    self.stack.push(rv);
                }
                // 分割代入: 指定キーを除いたオブジェクトのコピーを作る。
                Op::ObjectRest(exclude) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fields = self.heap.get_obj(&v).cloned().unwrap_or_default();
                    let keep: Vec<(String, Value)> = fields
                        .into_iter()
                        .filter(|(k, _)| !exclude.contains(k))
                        .collect();
                    let nv = self.heap.alloc_obj(keep.into_iter().collect());
                    self.stack.push(nv);
                }"""
assert s.count(old2) == 1, ("exec", s.count(old2))
s = s.replace(old2, new2, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("vm ops done")
