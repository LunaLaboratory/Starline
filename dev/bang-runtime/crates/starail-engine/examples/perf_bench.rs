//! Small deterministic runtime benchmark corpus. Timing is reported in JSONL so
//! baseline and post-change runs can be compared without adding dependencies.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use starail_engine::compiler;
use starail_engine::parser;
use starail_engine::vm::{Op, StdHost, Vm};

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    mode: &'static str,
    iterations: usize,
}

const CASES: &[Case] = &[
    Case { name: "parse_compile", mode: "parse_compile", iterations: 5 },
    Case { name: "property_access", mode: "execute", iterations: 1 },
    Case { name: "function_calls", mode: "execute", iterations: 1 },
    Case { name: "arrays_strings", mode: "execute", iterations: 1 },
    Case { name: "regexp", mode: "execute", iterations: 1 },
    Case { name: "promise_microtasks", mode: "execute", iterations: 1 },
    Case { name: "gc", mode: "execute", iterations: 1 },
];

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted[sorted.len() / 2]
}

fn parse_compile_once(source: &str) -> Result<(), String> {
    let ast = parser::parse(source)?;
    black_box(&ast);
    let ops = compiler::compile(&ast)?;
    black_box(&ops);
    Ok(())
}

fn execute_once(ops: &[Op]) -> Result<(), String> {
    // Intrinsic installation is deliberately outside the timed region. The
    // execution cases measure VM work, while process startup is measured by
    // scripts/perf_test262_startup.py.
    let mut vm = Vm::new(StdHost);
    let start = Instant::now();
    let result = vm.run(ops);
    let elapsed = start.elapsed();
    black_box(result.clone())?;
    black_box(elapsed);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let mut selected = None;
    let mut samples = 9usize;
    let mut warmup = 2usize;
    let mut output = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--case" => { selected = args.get(i + 1).cloned(); i += 2; }
            "--samples" => { samples = args.get(i + 1).ok_or("--samples needs a value")?.parse()?; i += 2; }
            "--warmup" => { warmup = args.get(i + 1).ok_or("--warmup needs a value")?.parse()?; i += 2; }
            "--out" => { output = args.get(i + 1).cloned(); i += 2; }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    if samples == 0 || warmup == 0 {
        return Err("samples and warmup must be positive".into());
    }

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/cases");
    let mut report = String::new();
    for &case in CASES {
        if selected.as_deref().is_some_and(|name| name != case.name) {
            continue;
        }
        let path = root.join(format!("{}.js", case.name));
        let source = std::fs::read_to_string(&path)?;
        let mut timings = Vec::with_capacity(samples);
        let ops = if case.mode == "execute" {
            let ast = parser::parse(&source)?;
            Some(compiler::compile(&ast)?)
        } else {
            None
        };
        for _ in 0..warmup {
            if let Some(ops) = ops.as_deref() { execute_once(ops)?; } else { parse_compile_once(&source)?; }
        }
        for _ in 0..samples {
            let start = Instant::now();
            for _ in 0..case.iterations {
                if let Some(ops) = ops.as_deref() { execute_once(ops)?; } else { parse_compile_once(&source)?; }
            }
            timings.push(start.elapsed().as_secs_f64() * 1000.0 / case.iterations as f64);
        }
        let min = timings.iter().copied().fold(f64::INFINITY, f64::min);
        let max = timings.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mean = timings.iter().sum::<f64>() / timings.len() as f64;
        let variance = timings.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / timings.len() as f64;
        report.push_str(&format!(
            "{{\"case\":\"{}\",\"mode\":\"{}\",\"iterations\":{},\"samples\":{},\"warmup\":{},\"source_bytes\":{},\"median_ms\":{:.3},\"mean_ms\":{:.3},\"min_ms\":{:.3},\"max_ms\":{:.3},\"stdev_ms\":{:.3},\"samples_ms\":[{}]}}\n",
            case.name, case.mode, case.iterations, samples, warmup, source.len(),
            median(&timings), mean, min, max, variance.sqrt(),
            timings.iter().map(|v| format!("{v:.3}")).collect::<Vec<_>>().join(",")
        ));
    }
    if let Some(path) = output {
        std::fs::write(path, report)?;
    } else {
        print!("{report}");
    }
    Ok(())
}
