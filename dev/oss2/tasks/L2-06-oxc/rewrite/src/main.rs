//! `oxcmini` command line: lint one or more JavaScript sources.
//!
//! Usage:
//! ```text
//! oxcmini <file.js>...
//! ```
//!
//! Output per diagnostic:
//! `<file>:<line>:<col> <severity> <message> (<rule>)` for lint rules, and
//! `<file>:<line>:<col> error '<name>' is not declared (semantic)` for the
//! semantic pass. The exit status is 1 when at least one finding has `error`
//! severity or a parse error occurred, 0 otherwise (warnings still print).

use std::process::ExitCode;

use oxcmini::{Arena, Linter, Severity};

fn main() -> ExitCode {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        eprintln!("usage: oxcmini <file.js>...");
        return ExitCode::from(2);
    }

    let linter = Linter::with_default_rules();
    let mut has_error = false;

    for file in &files {
        let source = match std::fs::read_to_string(file) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("{file}: cannot read file: {error}");
                has_error = true;
                continue;
            }
        };

        let arena = Arena::new();
        match linter.run(&arena, &source) {
            Ok(output) => {
                for diagnostic in &output.diagnostics {
                    println!(
                        "{}:{}:{} {} {} ({})",
                        file,
                        diagnostic.span.line,
                        diagnostic.span.col,
                        diagnostic.severity.as_str(),
                        diagnostic.message,
                        diagnostic.rule
                    );
                    if diagnostic.severity == Severity::Error {
                        has_error = true;
                    }
                }
                // The semantic pass reports undeclared identifiers separately:
                // they are not one of the lint rules.
                for reference in output.semantic.unresolved() {
                    println!(
                        "{}:{}:{} error `{}` is not declared (semantic)",
                        file, reference.span.line, reference.span.col, reference.name
                    );
                    has_error = true;
                }
            }
            Err(error) => {
                println!("{file}:{}: {}: {}", error.span, "error", error.message);
                has_error = true;
            }
        }
    }

    if has_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
