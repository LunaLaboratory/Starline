//! citrusc: Citrusコンパイラ (Rust実装 v0.1作製中)。
//!
//! 進捗: lexer完成。次はparser (再帰下降+Pratt)。

mod lexer;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: citrusc <file.ctr>");
        std::process::exit(2);
    });
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        std::process::exit(1);
    });
    match lexer::lex(&src) {
        Ok(toks) => {
            for t in toks {
                println!("{}:{} {:?}", t.line, t.col, t.tok);
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
