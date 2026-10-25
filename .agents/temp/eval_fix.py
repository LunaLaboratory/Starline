import io

# ---- compiler.rs: 式だけをコンパイルする公開ヘルパ ----
p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """pub fn compile(stmts: &[Stmt]) -> Result<Vec<Op>, String> {"""
new = """/// 式だけをコンパイルする (値が1つスタックに残る)。
/// `eval("式")` で、その式の値を呼出結果にしたいとき使う。
pub fn compile_expression(e: &Expr) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    compile_expr(e, &mut ops, &mut LoopCtx::none())?;
    Ok(ops)
}

pub fn compile(stmts: &[Stmt]) -> Result<Vec<Op>, String> {"""
assert s.count(old) == 1, ("compile fns", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("compiler: compile_expression added")

# ---- vm.rs: eval を修正 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# call_builtin は「値を積んだか」を返す (eval は後で積むため false)
old = """    fn call_builtin(&mut self, b: Builtin, args: Vec<Value>) -> Result<(), String> {
        if let Some(v) = self.math_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(());
        }
        if let Some(v) = self.system_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(());
        }
        if let Some(v) = self.assert_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(());
        }
        let host_args: Vec<Value> = args.iter().map(|v| self.to_host_value(v)).collect();
        let ret = self.host.call(b.module(), b.operation(), &host_args);
        self.stack.push(ret);
        Ok(())
    }"""
new = """    /// 戻り値: 呼出結果の値を積んだか。
    /// `eval` はコードを現在フレームに連結して実行するため、
    /// 結果は後から積まれる (false)。
    fn call_builtin(&mut self, b: Builtin, args: Vec<Value>) -> Result<bool, String> {
        if let Some(v) = self.math_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::Eval {
            return self.eval_builtin(args);
        }
        if let Some(v) = self.system_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.assert_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        let host_args: Vec<Value> = args.iter().map(|v| self.to_host_value(v)).collect();
        let ret = self.host.call(b.module(), b.operation(), &host_args);
        self.stack.push(ret);
        Ok(true)
    }

    /// `eval(code)`。コードを現在のフレームに連結して実行する。
    /// 呼出結果は連結したコードが残す値になるので、ここでは何も積まない。
    /// - `eval("式")` はその式の値
    /// - `eval("文; 文")` は undefined (最後の文が式文でも JS 仕様どおり undefined には
    ///   ならないが、ここでは文リストの完了値は扱わない)
    fn eval_builtin(&mut self, args: Vec<Value>) -> Result<bool, String> {
        let code = match args.first() {
            Some(v) => self.to_js_string(v)?,
            None => return Err("eval の引数不足".into()),
        };
        let ast = crate::parser::parse(&code)?;
        // 単一の式文 (`eval("true")` 等) は式の値を返す。
        let single_expr = match ast.as_slice() {
            [crate::ast::Stmt::Expression(e)] => Some(e.clone()),
            _ => None,
        };
        let mut ops = match &single_expr {
            Some(e) => crate::compiler::compile_expression(e)?,
            None => crate::compiler::compile(&ast)?,
        };
        // 現在のフレームの続きとして実行するので halt してはいけない。
        if matches!(ops.last(), Some(Op::Halt)) {
            ops.pop();
        }
        // 文リストの完了値は undefined (呼出結果として1つ積む)。
        if single_expr.is_none() {
            ops.push(Op::ConstUndefined);
        }
        if let Some(f) = self.frames.last_mut() {
            let at = f.ip;
            Rc::make_mut(&mut f.code).splice(at..at, ops);
        }
        Ok(false)
    }"""
assert s.count(old) == 1, ("call_builtin", s.count(old))
s = s.replace(old, new, 1)

# system_builtin から Eval 実装を削除 (重複回避)
old = """            Builtin::Eval => {
                let code = match args.first() {
                    Some(v) => self.to_js_string(v)?,
                    None => return Err("eval の引数不足".into()),
                };
                // eval は同一プロセスで即時実行する。
                // 呼出元フレームの env をそのまま引き継ぐため、現在のフレームの
                // code 末尾に eval コードを連結して実行する。
                // (JS の eval は同スコープで評価される)
                let ast = crate::parser::parse(&code)?;
                let mut ops = crate::compiler::compile(&ast)?;
                // Halt を除去 (現在のフレームの続きなので halt してはいけない)。
                if matches!(ops.last(), Some(Op::Halt)) {
                    ops.pop();
                }
                if let Some(f) = self.frames.last_mut() {
                    let at = f.ip;
                    Rc::make_mut(&mut f.code).splice(at..at, ops);
                }
                Ok(Some(Value::Undefined))
            }
"""
assert s.count(old) == 1, ("system eval", s.count(old))
s = s.replace(old, "", 1)

# do_call / __call パスの呼出結果処理
old = """            Value::Builtin(b) => {
                self.call_builtin(b, args)?;
                Ok(())
            }"""
new = """            Value::Builtin(b) => {
                self.call_builtin(b, args)?;
                Ok(())
            }"""
assert s.count(old) == 1, ("do_call builtin", s.count(old))

# __callable オブジェクト側
old = """                    Some(Value::Builtin(b)) => {
                        self.call_builtin(b, args)?;
                        Ok(())
                    }"""
new = """                    Some(Value::Builtin(b)) => {
                        self.call_builtin(b, args)?;
                        Ok(())
                    }"""
assert s.count(old) == 1, ("callable", s.count(old))

io.open(p, "w", encoding="utf-8").write(s)
print("vm eval patched")
