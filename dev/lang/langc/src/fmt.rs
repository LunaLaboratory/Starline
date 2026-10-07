//! Lang formatter (v0.1)。
//!
//! ASTからの正規形出力。字下げ4空白・レイアウトブロック・演算子優先順位に応じた括弧。
//! 制限: コメントは保持しない (字句段階で破棄されるため。将来対応)。

use crate::ast::*;
use crate::checker::SemTy;

struct Fmt {
    out: String,
    indent: usize,
}

impl Fmt {
    fn new() -> Self {
        Self {
            out: String::new(),
            indent: 0,
        }
    }

    fn line(&mut self, s: &str) {
        self.out.push_str(&"    ".repeat(self.indent));
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn ty(t: &Ty) -> String {
        match t {
            Ty::Unit => "()".into(),
            Ty::Named(n) => n.clone(),
            Ty::Ref { exclusive, inner } => {
                if *exclusive {
                    format!("&mut {}", Self::ty(&inner.node))
                } else {
                    format!("&{}", Self::ty(&inner.node))
                }
            }
            Ty::Ptr(inner) => format!("ptr {}", Self::ty(&inner.node)),
            Ty::Generic(n, args) => {
                let a = args.iter().map(|x| Self::ty(&x.node)).collect::<Vec<_>>().join(", ");
                format!("{n}[{a}]")
            }
        }
    }

    #[allow(dead_code)]
    fn sem_ty(&mut self, t: &SemTy) -> String {
        match t {
            SemTy::I32 => "i32".into(),
            SemTy::U32 => "u32".into(),
            SemTy::I64 => "i64".into(),
            SemTy::U64 => "u64".into(),
            SemTy::F32 => "f32".into(),
            SemTy::F64 => "f64".into(),
            SemTy::Bool => "bool".into(),
            SemTy::Char => "char".into(),
            SemTy::Str => "str".into(),
            SemTy::Unit => "()".into(),
            SemTy::Struct(n) => n.clone(),
            SemTy::Enum(n, args) => {
                if args.is_empty() {
                    n.clone()
                } else {
                    format!(
                        "{n}[{}]",
                        args.iter().map(|x| self.sem_ty(x)).collect::<Vec<_>>().join(", ")
                    )
                }
            }
            SemTy::Param(p) => p.clone(),
            SemTy::Ref { exclusive, inner } => {
                if *exclusive {
                    format!("&mut {}", self.sem_ty(inner))
                } else {
                    format!("&{}", self.sem_ty(inner))
                }
            }
            SemTy::Ptr(inner) => format!("ptr {}", self.sem_ty(inner)),
            SemTy::Generic(n, args) => {
                let a = args.iter().map(|x| self.sem_ty(x)).collect::<Vec<_>>().join(", ");
                format!("{n}[{a}]")
            }
            SemTy::Range(a, b) => format!("{}..{}", self.sem_ty(a), self.sem_ty(b)),
            SemTy::InferInt(_) | SemTy::InferGen(_) => "_".into(),
            SemTy::Never => "!".into(),
            SemTy::Error => "<err>".into(),
        }
    }

    fn esc(s: &str) -> String {
        let mut o = String::new();
        for c in s.chars() {
            match c {
                '\n' => o.push_str("\\n"),
                '\t' => o.push_str("\\t"),
                '\r' => o.push_str("\\r"),
                '"' => o.push_str("\\\""),
                '\\' => o.push_str("\\\\"),
                c => o.push(c),
            }
        }
        o
    }

    /// 式の優先順位。
    fn prec(e: &Expr) -> u8 {
        match e {
            Expr::Range { .. } => 5,
            Expr::Binary { op, .. } => match op {
                BinOp::Or => 10,
                BinOp::And => 20,
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => 30,
                BinOp::Add | BinOp::Sub => 40,
                BinOp::Mul | BinOp::Div | BinOp::Mod => 50,
            },
            Expr::Unary { .. } | Expr::Borrow { .. } => 60,
            Expr::Deref(_) | Expr::Propagate(_) | Expr::Call { .. } | Expr::Field { .. } => 70,
            _ => 100,
        }
    }

    fn expr(e: &Sp<Expr>, parent: u8, right: bool) -> String {
        let s = Self::expr_inner(e);
        let p = Self::prec(&e.node);
        let need = if right { p <= parent } else { p < parent };
        if need && p < 100 {
            format!("({s})")
        } else {
            s
        }
    }

    fn expr_inner(e: &Sp<Expr>) -> String {
        match &e.node {
            Expr::Int(v) => format!("{v}"),
            Expr::Float(v) => format!("{v:?}"),
            Expr::Str(s) => format!("\"{}\"", Self::esc(s)),
            Expr::Char(c) => match c {
                '\n' => "'\\n'".into(),
                '\t' => "'\\t'".into(),
                '\'' => "'\\''".into(),
                '\\' => "'\\\\'".into(),
                c => format!("'{c}'"),
            },
            Expr::Bool(b) => format!("{b}"),
            Expr::Ident(n) => n.clone(),
            Expr::Unary { op, expr } => {
                let o = match op {
                    UnOp::Neg => "-",
                    UnOp::Not => "!",
                };
                format!("{o}{}", Self::expr(expr, 60, false))
            }
            Expr::Binary { op, lhs, rhs } => {
                let o = match op {
                    BinOp::Or => "||",
                    BinOp::And => "&&",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Gt => ">",
                    BinOp::Le => "<=",
                    BinOp::Ge => ">=",
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                };
                let p = Self::prec(&e.node);
                format!(
                    "{} {o} {}",
                    Self::expr(lhs, p, false),
                    Self::expr(rhs, p, true)
                )
            }
            Expr::Range { lo, hi } => {
                format!("{}..{}", Self::expr(lo, 5, false), Self::expr(hi, 5, true))
            }
            Expr::Call { func, args } => {
                let f = Self::expr(func, 70, false);
                let a = args.iter().map(|x| Self::expr(x, 0, false)).collect::<Vec<_>>().join(", ");
                format!("{f}({a})")
            }
            Expr::Field { base, field } => format!("{}.{field}", Self::expr(base, 70, false)),
            Expr::Deref(inner) => format!("{}^", Self::expr(inner, 70, false)),
            Expr::Propagate(inner) => format!("{}?", Self::expr(inner, 70, false)),
            Expr::Borrow { exclusive, expr } => {
                if *exclusive {
                    format!("&mut {}", Self::expr(expr, 60, false))
                } else {
                    format!("&{}", Self::expr(expr, 60, false))
                }
            }
            Expr::StructLit { name, fields } => {
                let fs = fields
                    .iter()
                    .map(|(f, v)| format!("{f}: {}", Self::expr(v, 0, false)))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{name} {{ {fs} }}")
            }
            Expr::EnumStruct {
                enum_name,
                variant,
                fields,
            } => {
                let fs = fields
                    .iter()
                    .map(|(f, v)| format!("{f}: {}", Self::expr(v, 0, false)))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{enum_name}.{variant} {{ {fs} }}")
            }
            // match は複数行で出す。arm の字下げは付けない (暫定。将来整形)。
            // `{}` ブレース内は列を見ないため再パースできる。
            Expr::Match { scrutinee, arms } => {
                let mut o = format!("match {} {{", Self::expr(scrutinee, 0, false));
                for a in arms {
                    o.push_str(&format!(
                        "\n{} => {}",
                        Self::pat(&a.pat.node),
                        Self::block_one(&a.body)
                    ));
                }
                o.push_str("\n}");
                o
            }
        }
    }

    fn pat(p: &Pattern) -> String {
        match p {
            Pattern::Wild => "_".into(),
            Pattern::Bool(b) => format!("{b}"),
            Pattern::Int(v) => format!("{v}"),
            Pattern::Name(n) => n.clone(),
            Pattern::Variant { name, sub } => {
                if sub.is_empty() {
                    name.clone()
                } else {
                    let ss = sub
                        .iter()
                        .map(|x| Self::pat(&x.node))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{name}({ss})")
                }
            }
            Pattern::StructVariant { name, fields } => {
                let fs = fields
                    .iter()
                    .map(|(f, v)| {
                        if matches!(&v.node, Pattern::Name(n) if n == f) {
                            f.clone()
                        } else {
                            format!("{f}: {}", Self::pat(&v.node))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{name} {{ {fs} }}")
            }
        }
    }

    /// arm 本体ブロックを1要素化 (単一式なら式だけ、複文なら `{}` で包む)。
    fn block_one(b: &Block) -> String {
        if b.stmts.len() == 1 {
            if let Stmt::Expr(e) = &b.stmts[0].node {
                return Self::expr(e, 0, false);
            }
        }
        let mut f = Fmt::new();
        for s in &b.stmts {
            f.stmt(s);
        }
        let inner = f.out.trim_end_matches('\n').replace('\n', "\n");
        format!("{{ {inner} }}")
    }

    fn block(&mut self, b: &Block) {
        self.indent += 1;
        for s in &b.stmts {
            self.stmt(s);
        }
        self.indent -= 1;
    }

    fn stmt(&mut self, s: &Sp<Stmt>) {
        match &s.node {
            Stmt::Let {
                mutable,
                name,
                ty,
                init,
            } => {
                let m = if *mutable { "mut " } else { "" };
                let t = match ty {
                    Some(t) => format!(": {}", Self::ty(&t.node)),
                    None => String::new(),
                };
                self.line(&format!("let {m}{name}{t} = {}", Self::expr(init, 0, false)));
            }
            Stmt::Assign { target, value } => {
                self.line(&format!(
                    "{} = {}",
                    Self::expr(target, 0, false),
                    Self::expr(value, 0, false)
                ));
            }
            Stmt::Law(e) => {
                self.line(&format!("law {}", Self::expr(e, 0, false)));
            }
            Stmt::Unsafe(b) => {
                self.line("unsafe");
                self.block(b);
            }
            Stmt::ParBlock(b) => {
                self.line("par");
                self.block(b);
            }
            Stmt::ParFor { var, range, body } => {
                self.line(&format!("par for {var} in {}", Self::expr(range, 0, false)));
                self.block(body);
            }
            Stmt::If { cond, then, els } => {
                self.line(&format!("if {}", Self::expr(cond, 0, false)));
                self.block(then);
                if let Some(b) = els {
                    self.line("else");
                    self.block(b);
                }
            }
            Stmt::While { cond, body } => {
                self.line(&format!("while {}", Self::expr(cond, 0, false)));
                self.block(body);
            }
            Stmt::For { var, range, body } => {
                self.line(&format!("for {var} in {}", Self::expr(range, 0, false)));
                self.block(body);
            }
            Stmt::Return(v) => match v {
                Some(e) => self.line(&format!("return {}", Self::expr(e, 0, false))),
                None => self.line("return"),
            },
            Stmt::Block(b) => {
                self.line("{");
                self.block(b);
                self.line("}");
            }
            Stmt::Expr(e) => {
                self.line(&Self::expr(e, 0, false));
            }
        }
    }

    fn item(&mut self, it: &Item, first: bool) {
        if !first {
            self.out.push('\n');
        }
        match it {
            Item::Fn(f) => {
                let ps = f
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, Self::ty(&p.ty.node)))
                    .collect::<Vec<_>>()
                    .join(", ");
                let ret = match &f.ret {
                    Some(t) => format!(" -> {}", Self::ty(&t.node)),
                    None => String::new(),
                };
                self.line(&format!("fn {}({}){}", f.name, ps, ret));
                self.block(&f.body);
            }
            Item::Struct(s) => {
                self.line(&format!("struct {}", s.name));
                self.indent += 1;
                for (fname, fty) in &s.fields {
                    self.line(&format!("{fname}: {}", Self::ty(&fty.node)));
                }
                self.indent -= 1;
            }
            Item::Enum(e) => {
                let ps = if e.type_params.is_empty() {
                    String::new()
                } else {
                    format!("[{}]", e.type_params.join(", "))
                };
                self.line(&format!("enum {}{}", e.name, ps));
                self.indent += 1;
                for v in &e.variants {
                    let p = match &v.payload {
                        VariantPayload::Unit => String::new(),
                        VariantPayload::Tuple(tys) => {
                            let ts = tys
                                .iter()
                                .map(|t| Self::ty(&t.node))
                                .collect::<Vec<_>>()
                                .join(", ");
                            format!("({ts})")
                        }
                        VariantPayload::Struct(fs) => {
                            let ss = fs
                                .iter()
                                .map(|(f, t)| format!("{f}: {}", Self::ty(&t.node)))
                                .collect::<Vec<_>>()
                                .join(", ");
                            format!(" {{ {ss} }}")
                        }
                    };
                    self.line(&format!("{}{}", v.name, p));
                }
                self.indent -= 1;
            }
        }
    }
}

/// ASTを正規形ソースにする。
pub fn format(items: &[Item]) -> String {
    let mut f = Fmt::new();
    let mut first = true;
    for it in items {
        f.item(it, first);
        first = false;
    }
    f.out
}

/// 式1つの正規形 (law条件の表示用)。
pub fn format_expr(e: &Sp<Expr>) -> String {
    Fmt::expr(e, 0, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn fmt_src(src: &str) -> String {
        format(&parse(lex(src).unwrap()).unwrap())
    }

    #[test]
    fn hello_exact() {
        assert_eq!(fmt_src("fn main()\n    print(\"hi\")\n"), "fn main()\n    print(\"hi\")\n");
    }

    #[test]
    fn messy_normalized() {
        let out = fmt_src("fn   add( a:i32,b:i32 )->i32\n a+b\n");
        assert_eq!(out, "fn add(a: i32, b: i32) -> i32\n    a + b\n");
    }

    #[test]
    fn precedence_parens() {
        // 必要な括弧は残し、不要は消す。
        assert_eq!(
            fmt_src("fn f() -> i32\n    (a + b) * c\n"),
            "fn f() -> i32\n    (a + b) * c\n"
        );
        assert_eq!(
            fmt_src("fn f() -> i32\n    a + b * c\n"),
            "fn f() -> i32\n    a + b * c\n"
        );
        assert_eq!(
            fmt_src("fn f() -> i32\n    a - (b - c)\n"),
            "fn f() -> i32\n    a - (b - c)\n"
        );
    }

    #[test]
    fn law_par_unsafe() {
        let out = fmt_src("fn f(n: i32)\n    law n != 0\n    unsafe\n        print(n)\n    par for i in 0..n\n        print(i)\n");
        assert_eq!(
            out,
            "fn f(n: i32)\n    law n != 0\n    unsafe\n        print(n)\n    par for i in 0..n\n        print(i)\n"
        );
    }

    #[test]
    fn idempotent_on_examples() {
        for name in ["hello", "point", "result", "own", "enum", "enum_generic"] {
            let src = std::fs::read_to_string(format!("examples/{name}.lang")).unwrap();
            let once = fmt_src(&src);
            let twice = fmt_src(&once);
            assert_eq!(once, twice, "{name} not idempotent");
        }
    }
}
