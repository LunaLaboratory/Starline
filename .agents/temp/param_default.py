import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """        oxc_ast::ast::BindingPattern::AssignmentPattern(_ap) => {
            return Err("AssignmentPattern (既定値付きパターン) は未対応".into());
        }"""
new = """        oxc_ast::ast::BindingPattern::AssignmentPattern(ap) => {
            // `a = 1` / `[a = 1]` / `{x = 1}` などの既定値。
            // パターン側の既定値は BindPattern::Default として持ち、
            // 仮引数の既定値は convert_param_items が一時名+prologue で扱う。
            let inner = convert_bind_pattern(&ap.left)?;
            let default = convert_expr(&ap.right)?;
            Ok(BindPattern::Default(Box::new(inner), Box::new(default)))
        }"""
assert s.count(old) == 1, ("pattern", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("bind pattern default ok")
