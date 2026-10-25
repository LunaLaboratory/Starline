import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# 共通ヘルパを追加 (convert_for_head の近く)
anchor = "fn convert_for_head("
helper = '''/// catch パラメータを変換する。分割代入パターンは一時名 + 本体先頭分配にする
/// (関数パラメータと同じ方式)。戻り値は (束縛名, 先行文リスト)。
fn convert_catch_param(
    param: &Option<oxc_ast::ast::CatchParameter>,
) -> Result<(String, Vec<Stmt>), String> {
    match param {
        Some(p) => match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                Ok((id.name.to_string(), Vec::new()))
            }
            other => {
                let tmp = "__bang_catch".to_string();
                let pat = convert_bind_pattern(other)?;
                let prologue = vec![Stmt::Assign {
                    target: AssignTarget::Destructure(pat),
                    op: None,
                    value: Expr::Identifier(tmp.clone()),
                }];
                Ok((tmp, prologue))
            }
        },
        None => Ok(("__bang_exc".to_string(), Vec::new())),
    }
}

'''
assert s.count(anchor) == 1, s.count(anchor)
s = s.replace(anchor, helper + anchor, 1)

# TS 側
old_ts = """            let (param, handler) = match &t.handler {
                Some(h) => {
                    let name = match &h.param {
                        Some(p) => match &p.pattern {
                            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                                id.name.to_string()
                            }
                            _ => return Err("catch パラメータは識別子のみ対応".into()),
                        },
                        None => "__bang_exc".to_string(),
                    };
                    (Some(name), convert_ts_body(&h.body.body)?)
                }
                None => (None, Vec::new()),
            };"""
new_ts = """            let (param, handler) = match &t.handler {
                Some(h) => {
                    let (name, mut prologue) = convert_catch_param(&h.param)?;
                    prologue.extend(convert_ts_body(&h.body.body)?);
                    (Some(name), prologue)
                }
                None => (None, Vec::new()),
            };"""
assert s.count(old_ts) == 1, ("ts", s.count(old_ts))
s = s.replace(old_ts, new_ts, 1)

# JS 側
old_js = """            let (param, handler) = match &t.handler {
                Some(h) => {
                    let name = match &h.param {
                        Some(p) => match &p.pattern {
                            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                                id.name.to_string()
                            }
                            _ => return Err("catch パラメータは識別子のみ対応".into()),
                        },
                        None => "__bang_exc".to_string(),
                    };
                    let handler_body = convert_body(&h.body.body)?;
                    (Some(name), handler_body)
                }
                None => (None, Vec::new()),
            };"""
new_js = """            let (param, handler) = match &t.handler {
                Some(h) => {
                    let (name, mut prologue) = convert_catch_param(&h.param)?;
                    prologue.extend(convert_body(&h.body.body)?);
                    (Some(name), prologue)
                }
                None => (None, Vec::new()),
            };"""
assert s.count(old_js) == 1, ("js", s.count(old_js))
s = s.replace(old_js, new_js, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("catch destructure done")
