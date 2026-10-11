//! `mlirmini` command line interface.
//!
//! ```text
//! mlirmini verify  <file.mlir>   parse + verify, print errors
//! mlirmini print   <file.mlir>   parse + verify + print (round-tripped form)
//! mlirmini rewrite <file.mlir>   parse + verify + rewrite + print
//! mlirmini demo                  built-in example exercising all stages
//! ```
//!
//! All output is ASCII-only. Exit codes: 0 = ok, 1 = verification/parse
//! error, 2 = usage/IO error.

use mlirmini::dialect::DialectRegistry;
use mlirmini::ir::{Ir, Type};
use mlirmini::parse::parse_module_text;
use mlirmini::print::print_module;
use mlirmini::rewrite::RewriteDriver;
use mlirmini::toycalc::ToycalcBuilder;
use mlirmini::verify::{verify, VerifyError};

const USAGE: &str = "usage: mlirmini <verify|print|rewrite|demo> [file.mlir]\n";

fn main() {
    let code = run();
    std::process::exit(code);
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprint!("{}", USAGE);
        return 2;
    }
    let registry = DialectRegistry::with_defaults();
    match args[1].as_str() {
        "demo" => {
            demo(&registry);
            0
        }
        cmd @ ("verify" | "print" | "rewrite") => {
            if args.len() < 3 {
                eprint!("{}", USAGE);
                return 2;
            }
            let text = match std::fs::read_to_string(&args[2]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: cannot read {}: {}", args[2], e);
                    return 2;
                }
            };
            let ir = match parse_module_text(&text, &registry) {
                Ok(ir) => ir,
                Err(e) => {
                    eprintln!("{}: {}", args[2], e);
                    return 1;
                }
            };
            let errs = verify(&ir, &registry);
            if !errs.is_empty() {
                for e in &errs {
                    eprintln!("{}: {}", args[2], e.render());
                }
                return 1;
            }
            match cmd {
                "verify" => {
                    println!("OK: {} is valid", args[2]);
                    0
                }
                "print" => {
                    print!("{}", print_module(&ir, &registry).unwrap());
                    0
                }
                "rewrite" => {
                    let mut ir = ir;
                    let report = RewriteDriver::toycalc_default().run(&mut ir);
                    print!("{}", print_module(&ir, &registry).unwrap());
                    eprintln!("// {}", report);
                    0
                }
                _ => unreachable!(),
            }
        }
        _ => {
            eprint!("{}", USAGE);
            2
        }
    }
}

/// Built-in demo: build `f(a) = (a + 1) * 1 + 0` through the builder,
/// print, verify, rewrite, print again.
fn demo(registry: &DialectRegistry) {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64], &[Type::I64]);
        let arg = b.ir.block(body).args[0].clone();
        let one = b.const_i64(body, 1);
        let a1 = b.add(body, arg, one.clone());
        let a2 = b.mul(body, a1, one);
        let zero = b.const_i64(body, 0);
        let a3 = b.add(body, a2, zero);
        b.ret(body, Some(a3));
    }
    println!("--- built IR ---");
    print!("{}", print_module(&ir, registry).unwrap());
    let errs: Vec<VerifyError> = verify(&ir, registry);
    if errs.is_empty() {
        println!("--- verifier: OK ---");
    } else {
        for e in &errs {
            println!("--- {}", e.render());
        }
        return;
    }
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    println!("--- rewrites: {} ---", report);
    print!("{}", print_module(&ir, registry).unwrap());
    let errs = verify(&ir, registry);
    println!(
        "--- verifier after rewrite: {} ---",
        if errs.is_empty() { "OK" } else { "FAILED" }
    );
}
