//! Generate and freeze the ES2022 Test262 manifest.
//!
//! Usage:
//!   cargo run --example t262_manifest -- <test262-root> <output.json> \
//!       [corpus-commit] [harness-policy]
//!
//! The emitted JSON is the canonical serialisation whose SHA-256 is published
//! as the manifest hash. Re-running against the same corpus commit, feature
//! config and harness policy must produce a byte-identical file.

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use starail_engine::test262_manifest::{generate, HARNESS_POLICY};

fn git_commit(root: &Path) -> String {
    Command::new("git")
        .args(["-C"])
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: t262_manifest <test262-root> <output.json> [corpus-commit] [harness-policy]");
        std::process::exit(2);
    }
    let root = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    let commit = args
        .get(3)
        .cloned()
        .unwrap_or_else(|| git_commit(root));
    let policy = args
        .get(4)
        .cloned()
        .unwrap_or_else(|| HARNESS_POLICY.to_string());

    let manifest = match generate(root, &commit, &policy) {
        Ok(manifest) => manifest,
        Err(err) => {
            eprintln!("manifest generation failed: {err}");
            std::process::exit(1);
        }
    };

    let canonical = starail_engine::test262_manifest::canonical_json(&manifest);
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("mkdir {}: {err}", parent.display());
                std::process::exit(1);
            }
        }
    }
    if let Err(err) = fs::write(output, canonical.as_bytes()) {
        eprintln!("write {}: {err}", output.display());
        std::process::exit(1);
    }

    print!("{}", manifest.summary());
    println!("output={}", output.display());
}
