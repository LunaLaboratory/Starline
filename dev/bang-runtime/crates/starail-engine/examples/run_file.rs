//! ファイル実行の検証用バイナリ。`cargo run --example run_file -- <file.js|file.ts>`。
//! 拡張子でJS/TSを判定する (Go Host側と同じ規則)。

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // `--dump-bc <file>`: 実行せずバイトコードを出力する (VM可観測性)。
    if args.get(1).map(|s| s.as_str()) == Some("--dump-bc") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --dump-bc <file.js|file.ts>");
            std::process::exit(2);
        };
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read error: {e}");
                std::process::exit(2);
            }
        };
        let ast = if path.ends_with(".ts") || path.ends_with(".mts") || path.ends_with(".cts") {
            starail_engine::parser::parse_ts(&src)
        } else {
            starail_engine::parse(&src)
        };
        match ast {
            Ok(a) => match starail_engine::compiler::compile(&a) {
                Ok(ops) => {
                    for (i, op) in ops.iter().enumerate() {
                        println!("{i:4} {op:?}");
                    }
                }
                Err(e) => {
                    eprintln!("compile error: {e}");
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("parse error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    // `--test262-module <file>`: Test262 module-code test.  Register sibling
    // fixtures so relative specifiers resolve, then evaluate the file as a module.
    if args.get(1).map(|s| s.as_str()) == Some("--test262-module") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --test262-module <file.js>");
            std::process::exit(2);
        };
        if let Err(e) = starail_engine::capi::run_module_test262_file(path) {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Explicit frozen-v1 replay; normal `--test262` uses the v2 candidate.
    if args.get(1).map(|s| s.as_str()) == Some("--test262-v1") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --test262-v1 <file.js>");
            std::process::exit(2);
        };
        let src = match std::fs::read_to_string(path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("read error: {e}");
                std::process::exit(2);
            }
        };
        if let Err(e) = starail_engine::capi::run_source_test262_v1(&src) {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
        return;
    }

    if args.get(1).map(|s| s.as_str()) == Some("--test262-module-v1") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --test262-module-v1 <file.js>");
            std::process::exit(2);
        };
        if let Err(e) = starail_engine::capi::run_module_test262_file_v1(path) {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
        return;
    }

    // `--test262 <file>`: Test262 用の assert/Test262Error を導入して実行する、E
    if args.get(1).map(|s| s.as_str()) == Some("--test262") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --test262 <file.js>");
            std::process::exit(2);
        };
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read error: {e}");
                std::process::exit(2);
            }
        };
        let result = starail_engine::capi::run_source_test262(&src);
        if let Err(e) = result {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
        return;
    }

    // `--test262-negative <file>`: staged observation for negative tests.
    // Reports the phase in which the error occurred and the error class, so a
    // runner can validate the frontmatter expectation instead of accepting any
    // error as a pass. Engine sources are untouched.
    if args.get(1).map(|s| s.as_str()) == Some("--test262-negative") {
        let Some(path) = args.get(2) else {
            eprintln!("usage: run_file --test262-negative <file.js>");
            std::process::exit(2);
        };
        let src = match std::fs::read_to_string(path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("read error: {e}");
                std::process::exit(2);
            }
        };
        let observation = starail_engine::test262_manifest::observe_negative(&src);
        println!(
            "T262_NEGATIVE phase={} class={}",
            observation.phase, observation.error_class
        );
        return;
    }

    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: run_file <file.js|file.ts>");
            eprintln!("       run_file --dump-bc <file.js|file.ts>");
            eprintln!("       run_file --test262 <file.js>");
            eprintln!("       run_file --test262-module <file.js>");
            eprintln!("       run_file --test262-negative <file.js>");
            std::process::exit(2);
        }
    };
    // `--test262 <file>`: Test262用の組込み (assert/Test262Error) を入れて実行する。
    if path == "--test262" {
        let Some(path) = env::args().nth(2) else {
            eprintln!("usage: run_file --test262 <file.js>");
            std::process::exit(2);
        };
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read error: {e}");
                std::process::exit(2);
            }
        };
        if let Err(e) = starail_engine::capi::run_source_test262(&src) {
            eprintln!("bang error: {e}");
            std::process::exit(1);
        }
        return;
    }
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read error: {e}");
            std::process::exit(2);
        }
    };
    // Go Host と同じく process.argv = ["run_file", <file>, extra...] として渡す。
    let argv_vec = vec!["run_file".to_string(), path.clone()];
    let result = if path.ends_with(".ts") || path.ends_with(".mts") || path.ends_with(".cts") {
        starail_engine::capi::run_source_ts_argv_stdhost(&src, &argv_vec)
    } else {
        starail_engine::capi::run_source_argv_stdhost(&src, &argv_vec)
    };
    if let Err(e) = result {
        eprintln!("bang error: {e}");
        std::process::exit(1);
    }
}
