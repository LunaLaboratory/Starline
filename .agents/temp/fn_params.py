import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# 1) convert_params / arrow_params を (params, prologue) 返しに変更
old_params = """fn convert_params(params: &oxc_ast::ast::FormalParameters) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in &params.items {
        match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => out.push(id.name.to_string()),
            _ => return Err("引数の非識別子パターンは未対応".into()),
        }
    }
    Ok(out)
}"""
new_params = """/// 関数パラメータを変換する。分割代入パターンは一時名 (`__bang_argN`) を割り当て、
/// 本体先頭で分配する文 (prologue) を返す。
fn convert_params(
    params: &oxc_ast::ast::FormalParameters,
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    convert_param_items(&params.items)
}

/// 仮引数リストの共通処理。識別子はそのまま、パターンは一時名+分配文にする。
fn convert_param_items(
    items: &[oxc_ast::ast::FormalParameter],
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    let mut out = Vec::new();
    let mut prologue = Vec::new();
    for (i, p) in items.iter().enumerate() {
        match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                out.push(id.name.to_string())
            }
            other => {
                let tmp = format!("__bang_arg{i}");
                out.push(tmp.clone());
                prologue.push(Stmt::Assign {
                    target: AssignTarget::Destructure(convert_bind_pattern(other)?),
                    op: None,
                    value: Expr::Identifier(tmp),
                });
            }
        }
    }
    Ok((out, prologue))
}"""
assert s.count(old_params) == 1, ("convert_params", s.count(old_params))
s = s.replace(old_params, new_params, 1)

old_arrow = """fn arrow_params(a: &oxc_ast::ast::ArrowFunctionExpression) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in &a.params.items {
        match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => out.push(id.name.to_string()),
            _ => return Err("アロー関数の引数は識別子のみ対応".into()),
        }
    }
    Ok(out)
}"""
new_arrow = """fn arrow_params(
    a: &oxc_ast::ast::ArrowFunctionExpression,
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    convert_param_items(&a.params.items)
}"""
assert s.count(old_arrow) == 1, ("arrow_params", s.count(old_arrow))
s = s.replace(old_arrow, new_arrow, 1)

# 2) 呼び出し側5箇所: prologue を本体先頭へ
sites = [
    # TS FunctionDeclaration
    ("""            let params = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };""",
     """            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;"""),
    # TS FunctionExpression
    ("""            let params = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };""",
     None),  # 上と同一テキストのため個別処理
    # TS ArrowFunctionExpression
    ("""            let params = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => {
                    convert_ts_body(&b.statements)?
                }
                other => match other.as_expression() {
                    Some(x) => vec![Stmt::Return(Some(convert_ts_expr(x)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };""",
     """            let (params, mut prologue) = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => {
                    convert_ts_body(&b.statements)?
                }
                other => match other.as_expression() {
                    Some(x) => vec![Stmt::Return(Some(convert_ts_expr(x)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };
            prologue.extend(body);
            let body = prologue;"""),
    # JS FunctionExpression
    ("""            let params = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };""",
     """            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;"""),
    # JS ArrowFunctionExpression
    ("""            let params = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => convert_body(&b.statements)?,
                other => match other.as_expression() {
                    Some(e) => vec![Stmt::Return(Some(convert_expr(e)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };""",
     """            let (params, mut prologue) = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => convert_body(&b.statements)?,
                other => match other.as_expression() {
                    Some(e) => vec![Stmt::Return(Some(convert_expr(e)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };
            prologue.extend(body);
            let body = prologue;"""),
]

# TS FunctionDeclaration と TS FunctionExpression は同一テキストなので2回置換
ts_fn = """            let params = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };"""
ts_fn_new = """            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;"""
print("ts fn sites:", s.count(ts_fn))
s = s.replace(ts_fn, ts_fn_new)

for old, new in sites:
    if new is None:
        continue
    c = s.count(old)
    print("site count:", c)
    if c >= 1:
        s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("done")
