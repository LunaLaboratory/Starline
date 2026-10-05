//! ファイル実行の検証用バイナリ。`cargo run --example run_file -- <file.js>`。

use std::env;

fn main() {
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: run_file <file.js>");
            std::process::exit(2);
        }
    };
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read error: {e}");
            std::process::exit(2);
        }
    };
    match bang_engine::capi::run_source_stdhost(&src) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
    }
}
