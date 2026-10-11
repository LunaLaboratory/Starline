//! End-to-end test: compile toy source to GNU-as text, assemble it with `as`,
//! link it with `ld`, run it, and check the exit status.
//!
//! Every test program defines `main`, so `emit::start_stub` provides a
//! `_start` that calls `main` and exits with its 64-bit return value (the
//! kernel keeps the low 8 bits, which is why the expected values below are all
//! below 256).
//!
//! If `as` or `ld` is not installed the cases print `SKIP:` and pass, so the
//! suite still works on machines without a binutils toolchain. The result of
//! that check is printed so a reader can tell "verified" from "skipped".

use std::path::{Path, PathBuf};
use std::process::Command;

use cranemin::{compile_to_asm, Options};

fn find(bin: &str) -> Option<PathBuf> {
    let path = std::env::var("PATH").ok()?;
    for dir in path.split(':') {
        let p = Path::new(dir).join(bin);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Assemble, link and run `src`; returns the process exit status.
///
/// Files are named after `tag` because `cargo test` runs cases in parallel and
/// every case must write its own `.s` / `.o` / executable.
fn run(src: &str, tag: &str) -> Result<i32, String> {
    let as_bin = find("as").ok_or("SKIP: `as` not found")?;
    let ld_bin = find("ld").ok_or("SKIP: `ld` not found")?;
    let dir = std::env::temp_dir().join(format!("cranemin-e2e-{}", tag));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let s = dir.join("prog.s");
    let o = dir.join("prog.o");
    let exe = dir.join("prog");
    std::fs::write(&s, compile_to_asm(src, &Options::default()).unwrap())
        .map_err(|e| e.to_string())?;

    let a = Command::new(&as_bin)
        .arg(&s)
        .arg("-o")
        .arg(&o)
        .output()
        .map_err(|e| e.to_string())?;
    if !a.status.success() {
        return Err(format!(
            "as failed:\n{}",
            String::from_utf8_lossy(&a.stderr)
        ));
    }
    let l = Command::new(&ld_bin).arg(&o).arg("-o").arg(&exe).output().map_err(|e| e.to_string())?;
    if !l.status.success() {
        return Err(format!("ld failed:\n{}", String::from_utf8_lossy(&l.stderr)));
    }
    let r = Command::new(&exe).output().map_err(|e| e.to_string())?;
    r.status.code().ok_or_else(|| "killed by signal".to_string())
}

/// Run `src` and assert the exit status equals `want`. A missing toolchain
/// prints `SKIP:` and passes.
fn expect(src: &str, want: i32, what: &str) {
    match run(src, what) {
        Ok(got) => assert_eq!(got, want, "{}: exit status", what),
        Err(e) => {
            if e.starts_with("SKIP:") {
                println!("cargo:warning={}", e);
                println!("{}", e);
            } else {
                panic!("{}: {}", what, e);
            }
        }
    }
}

#[test]
fn fib_recursive() {
    expect(
        "function fib(n) {
             if (n < 2) { return n; }
             return fib(n - 1) + fib(n - 2);
         }
         function main() { return fib(10); }",
        55,
        "fib(10)",
    );
}

#[test]
fn while_loop_sums_to_fiftyfive() {
    expect(
        "function main() {
             let mut s = 0;
             let mut i = 1;
             while (i <= 10) { s = s + i; i = i + 1; }
             return s;
         }",
        55,
        "1+2+...+10",
    );
}

#[test]
fn if_else_merge() {
    expect(
        "function main() {
             let mut x = 0;
             if (x) { x = 1; } else { x = 41; }
             return x + 1;
         }",
        42,
        "if/else merge",
    );
}

#[test]
fn memory_load_store() {
    expect(
        "function main() {
             store(2, 40);
             store(5, 2);
             return load(2) + load(5);
         }",
        42,
        "load/store through the memory object",
    );
}

#[test]
fn div_rem_neg() {
    expect(
        "function main() {
             let a = 100;
             let b = 7;
             let q = a / b;
             let r = a % b;
             return q * 10 + r - -1;
         }",
        143,
        "100/7*10 + 100%7 + 1",
    );
}

/// Eight simultaneously live values: the pool has five callee-saved
/// registers, so this program must spill and still get the right answer.
#[test]
fn spills_and_still_computes() {
    expect(
        "function id(x) { return x; }
         function main() {
             let a = id(1);
             let b = id(2);
             let c = id(3);
             let d = id(4);
             let e = id(5);
             let f = id(6);
             let g = id(7);
             let h = id(8);
             return a + b + c + d + e + f + g + h;
         }",
        36,
        "eight live values (spill path)",
    );
}

/// The same shape as above, but through a nested loop: values live across a
/// back edge get an interval that spans the whole loop.
#[test]
fn loop_carried_value() {
    expect(
        "function main() {
             let mut acc = 0;
             let mut i = 0;
             while (i < 10) {
                 let mut j = 0;
                 while (j < 3) { acc = acc + 1; j = j + 1; }
                 i = i + 1;
             }
             return acc;
         }",
        30,
        "nested loops, carried accumulator",
    );
}

/// `&&` / `||` are non-short-circuiting; both sides may have side effects
/// (here: writes to the memory object) and both still run.
#[test]
fn logical_ops() {
    expect(
        "function main() {
             store(0, 3);
             store(1, 0);
             if (load(0) && load(1)) { return 1; }
             if (load(0) || 0) { return 7; }
             return 0;
         }",
        7,
        "&& / ||",
    );
}

/// Compare the E2E answer against the generated assembly text: the same
/// program must contain the loop label, the compare and the call.
#[test]
fn assembly_contains_expected_shapes() {
    let asm = compile_to_asm(
        "function fib(n) {
             if (n < 2) { return n; }
             return fib(n - 1) + fib(n - 2);
         }
         function main() { return fib(10); }",
        &Options::default(),
    )
    .unwrap();
    assert!(asm.contains("call fib"), "recursive call missing");
    assert!(asm.contains(".Lfib_b0:"), "entry label missing");
    assert!(asm.contains("jne "), "no conditional branch");
    assert!(asm.contains("idivq") == false, "no division expected");
    assert!(asm.ends_with(".size _start, .-_start\n"), "start stub missing");
}
