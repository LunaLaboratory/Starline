//! ファイル実行の検証用バイナリ。`cargo run --example run_file -- <file.js|file.ts>`。
//! 拡張子でJS/TSを判定する (Go Host側と同じ規則)。

use std::env;

fn main() {
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: run_file <file.js|file.ts>");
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
    let result = if path.ends_with(".ts") || path.ends_with(".mts") || path.ends_with(".cts") {
        bang_engine::capi::run_source_ts_stdhost(&src)
    } else {
        bang_engine::capi::run_source_stdhost(&src)
    };
    if let Err(e) = result {
        eprintln!("bang error: {e}");
        std::process::exit(1);
    }
}
