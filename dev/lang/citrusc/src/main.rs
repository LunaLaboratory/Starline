//! citrusc: Citrusコンパイラ (Rust実装 v0.1作製中)。
//!
//! 進捗: lexer・parser完成。次は型検査・所有権検査。

mod ast;
mod checker;
mod lexer;
mod parser;

fn main() {
    let args = std::env::args().skip(1);
    let mut file = None;
    let mut dump_ast = false;
    for a in args {
        if a == "--ast" {
            dump_ast = true;
        } else if file.is_none() {
            file = Some(a);
        }
    }
    let path = file.unwrap_or_else(|| {
        eprintln!("usage: citrusc [--ast] <file.ctr>");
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
            match checker::check(&items) {
                Ok(()) => println!("check ok"),
                Err(es) => {
                    for e in es {
                        eprintln!("{e}");
                    }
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
