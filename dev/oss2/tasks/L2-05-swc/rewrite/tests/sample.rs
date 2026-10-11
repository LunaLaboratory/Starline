//! A realistic end-to-end sample (documented in README/SPEC as the pipeline's
//! intended use). Also serves as a smoke test for mixed real-world syntax.

use swcmini::compile;

const SAMPLE: &str = r#"
// A tiny module, TypeScript in, JavaScript out.
import { EventEmitter } from "events";
import type { Config } from "./config";

export interface Options {
  verbose?: boolean;
  retries: number;
}

export type Handler = (err: Error | null, result?: unknown) => void;

export enum Level {
  Debug,
  Info,
  Warn = 10,
  Error = "error",
}

export const DEFAULT_LEVEL: Level = Level.Info;

export class Runner {
  // (classes are not supported by swcmini — see SPEC.md)
}
"#;

#[test]
fn realistic_sample() {
    // The class body is intentionally out of scope, so compile the sample
    // without it for this smoke check.
    let src = SAMPLE.replace(
        "export class Runner {\n  // (classes are not supported by swcmini — see SPEC.md)\n}\n",
        "",
    );
    let js = compile(&src).expect("compile sample");
    println!("{}", js);
    assert!(js.contains("var Level;"));
    assert!(js.contains("Level[Level[\"Warn\"] = 10] = \"Warn\";"));
    assert!(js.contains("Level[\"Error\"] = \"error\";"));
    assert!(!js.contains("interface"));
    assert!(!js.contains(": number"));
    assert!(js.contains("import { EventEmitter } from \"events\";"));
    assert!(!js.contains("import type"));
    assert!(js.contains("export const DEFAULT_LEVEL = Level.Info;"));
}

#[test]
fn class_is_reported_as_unsupported() {
    let e = compile("class A {}\n").expect_err("class is out of scope");
    assert_eq!(e.kind.code(), "E0101");
}
