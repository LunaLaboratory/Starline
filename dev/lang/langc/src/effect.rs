//! 副作用解析 (effect analysis) — par の並列安全性判定のPhase 3。
//!
//! 方針 (PLAN §10.2 / review-01): 显而易见的純粋性は並列可、全球/IO/不明は逐次
//! フォールバック。par を追加しただけで既存コードがコンパイルエラーになる事態を
//! 避けるため、証明できない場合は逐次に落とす (基本仕様)。
//!
//! 分類 (review-01 の指定): Pure / ReadOnly / LocalMutation / GlobalMutation /
//! Io / Unknown。
//!
//! 実装の要点: AST には型が無いので、`&mut` パラメータへの代入は型注釈
//! (`Ty::Ref { exclusive: true }`) から判定する。これにより「共有参照への書き込み」
//! と「ローカル変数への書き込み」を区別できる。

use crate::ast::*;
use std::collections::HashMap;

/// 副作用の分類。derive(Ord) の昇順で「軽→重」。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    Pure = 0,
    ReadOnly = 1,
    LocalMutation = 2,
    /// I/O。v0.2 は組込み print のみ (stdio が直列化するため並列可)。
    Io = 3,
    GlobalMutation = 4,
    Unknown = 5,
}

impl Effect {
    /// 2つの効果を合成する (より重い方を採用)。
    pub fn merge(self, other: Effect) -> Effect {
        if other > self {
            other
        } else {
            self
        }
    }

    /// 並列実行しても安全か (PLAN §10.2)。
    ///
    /// GlobalMutation と Unknown は並列化できないため逐次フォールバックする。
    /// Io は v0.2 では print のみで、stdio が内部で直列化するため並列可。
    /// ファイル/ネットワーク I/O が標準ライブラリに追加された際は、ここを
    /// 並行安全でない分類に分ける必要がある。
    pub fn parallel_safe(self) -> bool {
        matches!(
            self,
            Effect::Pure | Effect::ReadOnly | Effect::LocalMutation | Effect::Io
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Effect::Pure => "pure",
            Effect::ReadOnly => "read-only",
            Effect::LocalMutation => "local-mutation",
            Effect::GlobalMutation => "global-mutation",
            Effect::Io => "io",
            Effect::Unknown => "unknown",
        }
    }
}

pub struct EffectAnalyzer {
    fn_effects: HashMap<String, Effect>,
    /// 現在の関数の `&mut` パラメータ名 (書き込みが GlobalMutation の根拠)。
    mut_params: Vec<String>,
    /// 現在の関数の参照パラメータ名 (読み取りが ReadOnly の根拠)。
    ref_params: Vec<String>,
    /// 解析中の関数名 (再帰検出)。
    visiting: Vec<String>,
}

impl EffectAnalyzer {
    pub fn new() -> Self {
        Self {
            fn_effects: HashMap::new(),
            mut_params: Vec::new(),
            ref_params: Vec::new(),
            visiting: Vec::new(),
        }
    }

    /// プログラム全体の関数効果を解析する。
    pub fn analyze(items: &[Item]) -> HashMap<String, Effect> {
        let mut a = EffectAnalyzer::new();
        // 全関数名を先に Unknown で登録 (前方参照・再帰の扱い)。
        for it in items {
            if let Item::Fn(f) = it {
                a.fn_effects.insert(f.name.clone(), Effect::Unknown);
            }
        }
        for it in items {
            if let Item::Fn(f) = it {
                let e = a.fn_effect(f);
                a.fn_effects.insert(f.name.clone(), e);
            }
        }
        a.fn_effects
    }

    fn fn_effect(&mut self, f: &FnDef) -> Effect {
        if self.visiting.contains(&f.name) {
            // 再帰は循環なので Unknown に倒す (保守的)。
            return Effect::Unknown;
        }
        self.visiting.push(f.name.clone());
        // この関数の参照系パラメータを記録。
        let saved = self.mut_params.clone();
        let saved_ref = self.ref_params.clone();
        self.mut_params = f
            .params
            .iter()
            .filter(|p| matches!(&p.ty.node, Ty::Ref { exclusive: true, .. }))
            .map(|p| p.name.clone())
            .collect();
        self.ref_params = f
            .params
            .iter()
            .filter(|p| matches!(&p.ty.node, Ty::Ref { .. }))
            .map(|p| p.name.clone())
            .collect();
        let eff = self.block_effect(&f.body);
        self.mut_params = saved;
        self.ref_params = saved_ref;
        self.visiting.pop();
        eff
    }

    fn block_effect(&mut self, b: &Block) -> Effect {
        let mut eff = Effect::Pure;
        for s in &b.stmts {
            eff = eff.merge(self.stmt_effect(s));
        }
        eff
    }

    fn stmt_effect(&mut self, s: &Sp<Stmt>) -> Effect {
        match &s.node {
            Stmt::Let { init, .. } => self.expr_effect(init),
            Stmt::Assign { target, value } => {
                self.assign_effect(target).merge(self.expr_effect(value))
            }
            Stmt::Law(cond) => self.expr_effect(cond),
            Stmt::Unsafe(b) => self.block_effect(b).merge(Effect::GlobalMutation),
            Stmt::ParBlock(b) | Stmt::Block(b) => self.block_effect(b),
            Stmt::ParFor { body, .. } | Stmt::For { body, .. } => self.block_effect(body),
            Stmt::While { cond, body } => self.expr_effect(cond).merge(self.block_effect(body)),
            Stmt::If { cond, then, els } => {
                let mut e = self.expr_effect(cond).merge(self.block_effect(then));
                if let Some(b) = els {
                    e = e.merge(self.block_effect(b));
                }
                e
            }
            Stmt::Return(v) => match v {
                Some(e) => self.expr_effect(e),
                None => Effect::Pure,
            },
            Stmt::Expr(e) => self.expr_effect(e),
        }
    }

    /// 代入先の効果。`&mut` パラメータ (または生ポインタ) への書き込みは GlobalMutation、
    /// ローカル変数への書き込みは LocalMutation。
    fn assign_effect(&self, e: &Sp<Expr>) -> Effect {
        // 生ポインタ参照外しへの書き込みは常に GlobalMutation。
        if matches!(&e.node, Expr::Deref(_)) {
            return Effect::GlobalMutation;
        }
        // 根が `&mut` パラメータなら GlobalMutation。
        if let Some(root) = self.place_root(e) {
            if self.mut_params.iter().any(|p| p == &root) {
                return Effect::GlobalMutation;
            }
        }
        Effect::LocalMutation
    }

    /// place 式の根識別子 (Var/Field をたどる)。
    fn place_root(&self, e: &Sp<Expr>) -> Option<String> {
        match &e.node {
            Expr::Ident(n) => Some(n.clone()),
            Expr::Field { base, .. } => self.place_root(base),
            _ => None,
        }
    }

    fn expr_effect(&mut self, e: &Sp<Expr>) -> Effect {
        match &e.node {
            Expr::Int(_)
            | Expr::Float(_)
            | Expr::Str(_)
            | Expr::Char(_)
            | Expr::Bool(_)
            | Expr::Ident(_)
            | Expr::Range { .. } => Effect::Pure,
            Expr::Unary { expr, .. } => self.expr_effect(expr),
            Expr::Binary { lhs, rhs, .. } => {
                self.expr_effect(lhs).merge(self.expr_effect(rhs))
            }
            Expr::Field { base, .. } => {
                let e = self.expr_effect(base);
                // 参照パラメータのフィールド読み取りは共有読み取り (ReadOnly)。
                if self.place_root(base).is_some_and(|r| self.ref_params.contains(&r)) {
                    e.merge(Effect::ReadOnly)
                } else {
                    e
                }
            }
            // 参照外しの読み取りは ReadOnly (書き込みは assign_effect で扱う)。
            Expr::Deref(_) => Effect::ReadOnly,
            Expr::Borrow { expr, .. } => self.expr_effect(expr).merge(Effect::ReadOnly),
            Expr::Propagate(inner) => self.expr_effect(inner),
            Expr::StructLit { fields, .. } => {
                let mut eff = Effect::Pure;
                for (_, v) in fields {
                    eff = eff.merge(self.expr_effect(v));
                }
                eff
            }
            Expr::EnumStruct { fields, .. } => {
                let mut eff = Effect::Pure;
                for (_, v) in fields {
                    eff = eff.merge(self.expr_effect(v));
                }
                eff
            }
            Expr::Match { scrutinee, arms } => {
                let mut eff = self.expr_effect(scrutinee);
                for a in arms {
                    eff = eff.merge(self.block_effect(&a.body));
                }
                eff
            }
            Expr::Call { func, args } => {
                let mut eff = Effect::Pure;
                for a in args {
                    eff = eff.merge(self.expr_effect(a));
                }
                if let Expr::Ident(n) = &func.node {
                    eff = eff.merge(self.builtin_or_fn(n));
                } else {
                    eff = eff.merge(Effect::Unknown);
                }
                eff
            }
            // print は Call として扱われ builtin_or_fn で Io になる。
        }
    }

    fn builtin_or_fn(&mut self, name: &str) -> Effect {
        match name {
            // print は Io (並列可、stdio が直列化)。
            "print" => Effect::Io,
            "Ok" | "Err" => Effect::Pure,
            _ => self.fn_effects.get(name).copied().unwrap_or(Effect::Unknown),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eff_of(src: &str, fname: &str) -> Effect {
        let toks = crate::lexer::lex(src).unwrap();
        let items = crate::parser::parse(toks).unwrap();
        crate::checker::check(&items).expect("check must pass");
        EffectAnalyzer::analyze(&items)
            .get(fname)
            .copied()
            .expect("function not found")
    }

    #[test]
    fn pure_function() {
        let e = eff_of(
            "fn f(a: i32, b: i32) -> i32\n    a + b\nfn main()\n    print(f(1, 2))\n",
            "f",
        );
        assert_eq!(e, Effect::Pure);
        assert!(e.parallel_safe());
    }

    #[test]
    fn print_is_io_but_parallel_safe() {
        let e = eff_of("fn f(a: i32)\n    print(a)\nfn main()\n    f(1)\n", "f");
        assert_eq!(e, Effect::Io);
        assert!(e.parallel_safe(), "print is thread-safe via stdio");
    }

    #[test]
    fn global_mutation_not_parallel_safe() {
        let e = eff_of(
            "struct P\n    x: i32\nfn f(p: &mut P)\n    p.x = 1\nfn main()\n    let mut q = P { x: 0 }\n    f(&mut q)\n",
            "f",
        );
        assert_eq!(e, Effect::GlobalMutation);
        assert!(!e.parallel_safe());
    }

    #[test]
    fn local_mutation_is_parallel_safe() {
        let e = eff_of(
            "fn f(a: i32) -> i32\n    let mut s = a\n    s = s + 1\n    s\nfn main()\n    print(f(1))\n",
            "f",
        );
        assert_eq!(e, Effect::LocalMutation);
        assert!(e.parallel_safe());
    }

    #[test]
    fn transitive_call_merges() {
        let e = eff_of(
            "struct P\n    x: i32\nfn g(p: &mut P)\n    p.x = 1\nfn f(p: &mut P)\n    g(p)\nfn main()\n    let mut q = P { x: 0 }\n    f(&mut q)\n",
            "f",
        );
        assert_eq!(e, Effect::GlobalMutation);
        assert!(!e.parallel_safe());
    }

    #[test]
    fn shared_ref_read_is_parallel_safe() {
        let e = eff_of(
            "struct P\n    x: i32\nfn f(p: &P) -> i32\n    p.x\nfn main()\n    let q = P { x: 1 }\n    print(f(&q))\n",
            "f",
        );
        assert!(e.parallel_safe(), "read-only shared ref must be parallel-safe");
        assert_eq!(e, Effect::ReadOnly);
    }
}