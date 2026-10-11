//! # emit - LLVM-IR-style text printer for the in-memory IR
//!
//! Output *looks like* LLVM IR but is **not** LLVM IR and must not be fed to
//! `llvm-as`. Differences from real LLVM IR:
//!
//! * the only type is `i64`; there is no pointer, vector, float or aggregate,
//! * blocks carry their merge arguments explicitly, using block-argument syntax
//!   rather than `phi` nodes,
//! * values are named `%v<id>` (arguments, block arguments and instruction
//!   results share one numbering), where LLVM would use `%0`, `%1`, ...,
//! * top-level expressions become `__anon_expr_N`, where LLVM uses `@0`.
//!
//! Example emitted function:
//!
//! ```text
//! define i64 @fib(i64 %v0) {
//! entry:
//!   %v1 = icmp slt i64 %v0, 2
//!   br i1 %v1, label %then, label %else
//!
//! then:
//!   br label %ifcont(i64 %v0)
//!
//! else:
//!   %v2 = sub i64 %v0, 1
//!   %v3 = call i64 @fib(i64 %v2)
//!   %v4 = sub i64 %v0, 2
//!   %v5 = call i64 @fib(i64 %v4)
//!   %v6 = add i64 %v3, %v5
//!   br label %ifcont(i64 %v6)
//!
//! ifcont(%v7: i64):
//!   ret i64 %v7
//! }
//! ```

use crate::ir::{Block, Function, Inst, Kind, Module, Value, WORD_TYPE};
use std::fmt::Write as _;

/// Renders a whole module. An empty module renders as a single comment.
pub fn emit_module(module: &Module) -> String {
    if module.functions.is_empty() {
        return "; empty module\n".to_string();
    }
    let mut out = String::new();
    for (i, f) in module.functions.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&emit_function(module, f));
    }
    out
}

/// Renders one function: a `declare` for externs, a `define` otherwise.
pub fn emit_function(module: &Module, f: &Function) -> String {
    let params = (0..f.params.len())
        .map(|i| format!("{WORD_TYPE} %v{i}"))
        .collect::<Vec<_>>()
        .join(", ");

    if f.is_extern {
        return format!("declare i64 @{}({params});\n", f.name);
    }

    let mut out = format!("define i64 @{}({params}) {{\n", f.name);
    for b in &f.blocks {
        out.push('\n');
        emit_block_head(&mut out, b);
        for inst in &b.insts {
            out.push_str("  ");
            emit_inst(module, f, &mut out, inst);
            out.push('\n');
        }
    }
    out.push_str("}\n");
    out
}

/// Renders `label:` or `label(i64 %v0, i64 %v1):`.
fn emit_block_head(out: &mut String, b: &Block) {
    if b.args.is_empty() {
        let _ = writeln!(out, "{}:", b.label);
    } else {
        let args = b
            .args
            .iter()
            .map(|id| format!("{WORD_TYPE} %v{id}"))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "{}({}):", b.label, args);
    }
}

/// Renders one instruction, including its `%vN = ` prefix.
///
/// `func` is the function the instruction belongs to (branch targets are
/// per-function block indices); `module` resolves `call` targets to names.
pub fn emit_inst(module: &Module, func: &Function, out: &mut String, inst: &Inst) {
    let prefix = match inst.result {
        Some(id) => format!("%v{id} = "),
        None => String::new(),
    };
    emit_kind(module, func, &inst.kind, &prefix, out);
}

fn emit_kind(module: &Module, func: &Function, kind: &Kind, prefix: &str, out: &mut String) {
    use Kind::*;
    match kind {
        Add(a, b) => write_pairs(out, prefix, "add", &[(a, b)]),
        Sub(a, b) => write_pairs(out, prefix, "sub", &[(a, b)]),
        Mul(a, b) => write_pairs(out, prefix, "mul", &[(a, b)]),
        SDiv(a, b) => write_pairs(out, prefix, "sdiv", &[(a, b)]),
        SRem(a, b) => write_pairs(out, prefix, "srem", &[(a, b)]),
        ICmp(p, a, b) => {
            let _ = write!(out, "{prefix}icmp {} {WORD_TYPE} {a}, {b}", p.mnemonic());
        }
        Call(target, args) => {
            let name = module
                .functions
                .get(*target)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| format!("fn{target}"));
            let _ = write!(
                out,
                "{prefix}call {WORD_TYPE} @{name}({})",
                typed_args(args)
            );
        }
        Br(dest, args) => {
            let _ = write!(out, "br {}", branch_arm(func, *dest, args));
        }
        CondBr(c, t, ta, f0, fa) => {
            let _ = write!(
                out,
                "br i1 {c}, {}, {}",
                branch_arm(func, *t, ta),
                branch_arm(func, *f0, fa)
            );
        }
        Ret(v) => {
            let _ = write!(out, "ret {WORD_TYPE} {v}");
        }
    }
}

/// `%v1, %v2` - operand list without a type prefix.
fn write_pairs(out: &mut String, prefix: &str, op: &str, operands: &[(&Value, &Value)]) {
    let list = operands
        .iter()
        .map(|(a, b)| format!("{a}, {b}"))
        .collect::<Vec<_>>()
        .join(", ");
    let _ = write!(out, "{prefix}{op} {WORD_TYPE} {list}");
}

/// `i64 %v1, i64 %v2` - the explicit type prefix used for call and branch args.
fn typed_args(args: &[Value]) -> String {
    args.iter()
        .map(|v| format!("{WORD_TYPE} {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}


/// Formats `label %name(i64 %a, i64 %b)` or bare `label %name` when the target
/// block takes no arguments.
fn branch_arm(func: &Function, dest: usize, args: &[Value]) -> String {
    let label = label_of(func, dest);
    if args.is_empty() {
        format!("label %{label}")
    } else {
        format!("label %{label}({})", typed_args(args))
    }
}

fn label_of(func: &Function, dest: usize) -> String {
    func.blocks
        .get(dest)
        .map(|b| b.label.clone())
        .unwrap_or_else(|| format!("bb{dest}"))
}
