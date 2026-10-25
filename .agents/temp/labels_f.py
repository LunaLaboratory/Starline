import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# 1) LoopCtx に pending_label を追加
old = """    /// このループに付いたラベル (`LABEL: for (...)`)。無いループは None。
    label: Option<String>,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            parent: Some(Box::new(Self::none())),
        })
    }
}"""
new = """    /// このループに付いたラベル (`LABEL: for (...)`)。無いループは None。
    label: Option<String>,
    /// 次のループが拾うラベル (Stmt::Labeled が設定し、直下のループが take する)。
    /// (入れ子のループが横取りしないように、使い切りにする)
    pending_label: Option<String>,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
            parent: Some(Box::new(Self::none())),
        })
    }
}"""
assert s.count(old) == 1, ("loopctx", s.count(old))
s = s.replace(old, new, 1)

# 2) ループは pending_label を一度だけ拾う
old = """            // `LABEL: for (...)` のラベルはこのループが拾う (無ければそのまま)。
            inner.label = outer.label.take();"""
new = """            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();"""
cnt = s.count(old)
assert cnt == 6, ("loops", cnt)
s = s.replace(old, new)

# 3) Labeled は pending_label を設定して戻す
old = """        Stmt::Labeled { label, body } => {
            // ラベルは次のループが拾う。ラベル無しの文なら中身をそのまま評価。
            let saved = loop_ctx.label.replace(label.clone());
            compile_stmt(body, ops, loop_ctx)?;
            loop_ctx.label = saved;
        }"""
new = """        Stmt::Labeled { label, body } => {
            // ラベルは直下のループが拾う。ループ以外の文なら中身をそのまま評価。
            let saved = loop_ctx.pending_label.replace(label.clone());
            compile_stmt(body, ops, loop_ctx)?;
            loop_ctx.pending_label = saved;
        }"""
assert s.count(old) == 1, ("labeled", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("pending label ok")
