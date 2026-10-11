//! `llvmmini` command line driver.
//!
//! ```text
//! llvmmini [options] <file.kal>
//! llvmmini [options] -e '<source>'
//!
//!   -e, --expr <src>   read the program from the argument
//!       --no-opt       skip the optimisation pipeline
//!       --emit-only    print the IR and stop
//!       --ir           print the IR (before, and after if optimising)
//!       --verify       report verifier output for the IR
//!   -h, --help         this text
//! ```

use llvmmini::interp::{Interp, Limits};
use llvmmini::passmgr::PassManager;
use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "\
usage: llvmmini [options] <file.kal>
       llvmmini [options] -e '<source>'

options:
  -e, --expr <src>   read the program from the argument instead of a file
      --no-opt       skip the optimisation pipeline
      --emit-only    print the IR text and stop
      --ir           print the IR before running
      --verify       report verifier output for the IR
  -h, --help         this text";

struct Args {
    source: Option<String>,
    from_arg: bool,
    optimize: bool,
    emit_only: bool,
    show_ir: bool,
    show_verify: bool,
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut a = Args {
        source: None,
        from_arg: false,
        optimize: true,
        emit_only: false,
        show_ir: false,
        show_verify: false,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "-h" | "--help" => return Err(USAGE.to_string()),
            "-e" | "--expr" => {
                i += 1;
                let v = argv
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("-e requires an argument\n\n{USAGE}"))?;
                a.source = Some(v);
                a.from_arg = true;
            }
            "--no-opt" => a.optimize = false,
            "--emit-only" => a.emit_only = true,
            "--ir" => a.show_ir = true,
            "--verify" => a.show_verify = true,
            other => {
                if other.starts_with('-') && other != "-" {
                    return Err(format!("unknown option `{other}`\n\n{USAGE}"));
                }
                if a.source.is_some() {
                    return Err(format!("unexpected extra argument `{other}`\n\n{USAGE}"));
                }
                a.source = Some(other.to_string());
            }
        }
        i += 1;
    }
    if a.source.is_none() {
        return Err(USAGE.to_string());
    }
    Ok(a)
}

fn read_source(a: &Args) -> Result<String, String> {
    if a.from_arg {
        return Ok(a.source.clone().unwrap_or_default());
    }
    let path = a.source.clone().unwrap_or_default();
    let mut f = std::fs::File::open(&path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut s = String::new();
    f.read_to_string(&mut s)
        .map_err(|e| format!("cannot read {path}: {e}"))?;
    Ok(s)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let a = match parse_args(&argv) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };
    let src = match read_source(&a) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    // 1. lex + parse
    let tops = match llvmmini::parser::parse(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    // 2. lower to IR
    let mut module = match llvmmini::codegen::codegen("<cli>", &tops) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    if a.show_ir || a.emit_only {
        println!("{}", llvmmini::emit::emit_module(&module));
    }
    if a.emit_only {
        return ExitCode::SUCCESS;
    }

    // 3. verify, then optimise
    if a.show_verify {
        report_verify(&module);
    }
    if a.optimize {
        let pm = PassManager::standard();
        let report = pm.run_to_fixpoint(&mut module, 100);
        eprintln!("{report}");
        if a.show_ir {
            println!("; ---- after optimisation ----");
            println!("{}", llvmmini::emit::emit_module(&module));
        }
    }
    if let Err(errs) = llvmmini::verifier::verify_module(&module) {
        for e in &errs {
            eprintln!("verify: {e}");
        }
        return ExitCode::from(1);
    }

    // 4. evaluate the last top-level expression on the IR interpreter
    let name = module
        .functions
        .iter()
        .rev()
        .find(|f| f.name.starts_with("__anon_expr_"))
        .map(|f| f.name.clone());
    let Some(name) = name else {
        eprintln!("note: no top-level expression to evaluate (nothing to run)");
        return ExitCode::SUCCESS;
    };
    let mut interp = Interp::from_parts(&tops, module, Limits::default());
    match interp.call_ir(&name, &[]) {
        Ok(v) => {
            println!("=> {v}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("runtime error: {e}");
            ExitCode::from(1)
        }
    }
}

/// Prints the verifier verdict; a failure is not fatal here because the
/// operator asked for information, not for a guarantee.
fn report_verify(module: &llvmmini::ir::Module) {
    match llvmmini::verifier::verify_module(module) {
        Ok(()) => eprintln!("verify: ok"),
        Err(errs) => {
            for e in &errs {
                eprintln!("verify: {e}");
            }
        }
    }
}
