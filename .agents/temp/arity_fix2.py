import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 初回起動の引数数チェックを外し bind_params を使う
old = """        // 初回起動: 引数を束縛したフレームを作る。
        if args.len() != func.params.len() {
            return Err(format!(
                "引数数不一致: {} に {} 個渡された",
                func.name.clone(),
                args.len()
            ));
        }
        let env = new_env();
        {
            let mut m = env.borrow_mut();
            for (p, a) in func.params.iter().zip(args.iter()) {
                m.insert(p.clone(), a.clone());
            }
        }
        let frame = Frame {
            code: func.code.clone(),"""
new = """        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let env = Self::bind_params(&func.params, &args);
        let frame = Frame {
            code: func.code.clone(),"""
assert s.count(old) == 1, ("gen start", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("gen start patched")
