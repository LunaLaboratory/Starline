//! Command line front end: read a `.cm` (toy source) or `.clif` (IR text)
//! file and print GNU-as assembly.

use std::path::PathBuf;
use std::process::ExitCode;

use cranemin::{asm_for, compile_ir_text, compile_source, Options};

const USAGE: &str = "usage: cranemin <input.cm|input.clif> [-o out.s] [--no-peephole] [--ir] [--stats]\n";

fn main() -> ExitCode {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut opts = Options::default();
    let mut stats = false;
    let mut force_ir = false;
    let mut emit_ir = false;

    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-o" => match args.next() {
                Some(p) => output = Some(PathBuf::from(p)),
                None => {
                    eprintln!("{USAGE}\n-o needs a file name");
                    return ExitCode::FAILURE;
                }
            },            "--no-peephole" => opts.peephole = false,
            "--ir" => force_ir = true,
            "--emit-ir" => emit_ir = true,
            "--stats" => stats = true,
            other if other.starts_with('-') => {
                eprintln!("{USAGE}\nunknown flag {other}");
                return ExitCode::FAILURE;
            }
            other => {
                if input.is_some() {
                    eprintln!("{USAGE}\nexpected one input file");
                    return ExitCode::FAILURE;
                }
                input = Some(PathBuf::from(other));
            }
        }
    }

    let path = match input {
        Some(p) => p,
        None => {
            eprint!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", path.display(), e);
            return ExitCode::FAILURE;
        }
    };

    let is_ir = force_ir
        || path
            .extension()
            .map(|e| e == "clif" || e == "ir")
            .unwrap_or(false);
    let comps = if is_ir {
        compile_ir_text(&src, &opts)
    } else {
        compile_source(&src, &opts)
    };
    let comps = match comps {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };

    let out = asm_for(&comps);
    if emit_ir {
        for c in &comps {
            println!("{}", c.ir_text);
        }
    }
    match output {
        Some(p) => {
            if let Err(e) = std::fs::write(&p, out) {
                eprintln!("cannot write {}: {}", p.display(), e);
                return ExitCode::FAILURE;
            }
            println!("wrote {}", p.display());
        }
        None => print!("{}", out),
    }

    if stats {
        for c in &comps {
            println!(
                "; {} : {} blocks, {} vinsts, {} minsts, {} spills, {} frame slots",
                c.func.name,
                c.func.blocks.len(),
                c.vcode.len(),
                c.code.len(),
                c.spills,
                c.frame_slots
            );
        }
    }
    ExitCode::SUCCESS
}
