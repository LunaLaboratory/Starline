import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# generator_next で未使用になった func/args を掃除
old = """        // 借用を分けるため先に関数データを読む。
        let func = match &self.generators.get(&id).ok_or("不明な generator")?.body {
            GenBody::Func(f) => f.clone(),
            GenBody::Items { .. } => unreachable!("内部反復子は上で処理済み"),
        };
        let (done, args) = match self.generators.get(&id) {
            Some(st) => (st.done, st.args.clone()),
            None => return Err("不明な generator".into()),
        };
        if done {"""
new = """        let done = self
            .generators
            .get(&id)
            .map(|st| st.done)
            .ok_or("不明な generator")?;
        if done {"""
assert s.count(old) == 1, ("unused", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("unused vars ok")
