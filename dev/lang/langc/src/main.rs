//! langc: Langコンパイラ (Rust実装 v0.1作製中)。
//!
//! 進捗: lexer・parser・checker・IR・実行器完成。次はLLVM backend。

mod ast;
mod build;
mod checker;
mod codegen;
mod effect;
mod fmt;
#[cfg(test)]
mod fuzz;
mod interp;
mod ir;
mod lexer;
mod parser;

fn main() {
    let args = std::env::args().skip(1);
    let mut file = None;
    let mut dump_ast = false;
    let mut run = false;
    let mut emit_llvm = false;
    let mut build_only = false;
    let mut do_fmt = false;
    let mut rt_path: Option<String> = None;
    let mut it = args.peekable();
    while let Some(a) = it.next() {
        if a == "--ast" {
            dump_ast = true;
        } else if a == "--run" {
            run = true;
        } else if a == "--emit-llvm" {
            emit_llvm = true;
        } else if a == "--build" {
            build_only = true;
        } else if a == "--fmt" {
            do_fmt = true;
        } else if a == "--rt" {
            rt_path = it.next();
        } else if file.is_none() {
            file = Some(a);
        }
    }
    let path = file.unwrap_or_else(|| {
        eprintln!("usage: langc [--ast] [--run] [--emit-llvm] [--build [--rt <lang_rt.c>]] [--fmt] <file.lang>");
        std::process::exit(2);
    });
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        std::process::exit(1);
    });
    let toks = match lexer::lex(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    match parser::parse(toks) {
        Ok(items) => {
            println!("parse ok: {} items", items.len());
            if dump_ast {
                for it in &items {
                    println!("{it:#?}");
                }
                return;
            }
            if do_fmt {
                print!("{}", fmt::format(&items));
                return;
            }
            match checker::check(&items) {
                Ok(()) => println!("check ok"),
                Err(es) => {
                    for e in es {
                        eprintln!("{e}");
                    }
                    std::process::exit(1);
                }
            }
            if !run && !emit_llvm && !build_only {
                return;
            }
            let prog = match ir::lower(&items) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            };
            let ll = match codegen::emit_llvm(&prog) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            };
            if emit_llvm || build_only {
                let out = std::path::Path::new(&path).with_extension("ll");
                if let Err(e) = std::fs::write(&out, &ll) {
                    eprintln!("cannot write {}: {e}", out.display());
                    std::process::exit(1);
                }
                println!("wrote {}", out.display());
            }
            if build_only {
                let ll_path = std::path::Path::new(&path).with_extension("ll");
                let exe_path = std::path::Path::new(&path).with_extension("exe");
                let rt = rt_path.unwrap_or_else(|| "runtime/lang_rt.c".to_string());
                let rt = std::path::PathBuf::from(rt);
                match build::find_clang() {
                    Some(clang) => {
                        if let Err(e) =
                            build::build_native(&clang, &ll_path, &rt, &exe_path)
                        {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                        println!("built {}", exe_path.display());
                    }
                    None => {
                        println!("no clang found. run manually:");
                        for c in build::build_commands(&ll_path, &rt, &exe_path) {
                            println!("  {c}");
                        }
                    }
                }
                return;
            }
            match interp::run(&prog) {
                Ok(out) => {
                    for line in out.printed {
                        println!("{line}");
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
