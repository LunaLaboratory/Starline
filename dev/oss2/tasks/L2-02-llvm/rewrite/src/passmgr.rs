//! # passmgr - a pass manager with fixpoint iteration
//!
//! The manager owns a named pipeline of [`Pass`]es and can either run it once
//! (`run_once`) or run it until nothing changes (`run_to_fixpoint`).
//!
//! Fixpoint iteration is not decoration here: `constfold` can expose a dead
//! instruction to `simplify`, which can expose another to `dce`, which can
//! expose another to `constfold`, and so on. Running each pass exactly once
//! would leave a cascade half-cleaned. To keep the loop total even if a future
//! pass is non-monotonic, `run_to_fixpoint` takes an explicit iteration cap.

use crate::ir::Module;
use crate::passes::{DeadCodeElimination, Pass, standard_pipeline};
use std::fmt;

/// Per-pass report for one full module traversal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassReport {
    /// Pass name, as returned by [`Pass::name`].
    pub name: String,
    /// How many functions this pass rewrote.
    pub changed: usize,
}

impl fmt::Display for PassReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} fn(s) changed", self.name, self.changed)
    }
}

/// Report of a whole `run_to_fixpoint` invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineReport {
    /// Passes in execution order.
    pub passes: Vec<String>,
    /// One entry per pass per iteration, in execution order.
    pub trace: Vec<PassReport>,
    /// Number of full pipeline traversals performed.
    pub iterations: usize,
    /// True if a traversal made no change before the cap was hit.
    pub converged: bool,
    /// Instructions removed across the whole run.
    pub total_removed: usize,
}

impl fmt::Display for PipelineReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "pipeline [{}] reached {} after {} iteration(s), {} instruction(s) removed",
            self.passes.join(", "),
            if self.converged {
                "fixpoint"
            } else {
                "iteration cap"
            },
            self.iterations,
            self.total_removed
        )?;
        for r in &self.trace {
            if r.changed > 0 {
                writeln!(f, "  {r}")?;
            }
        }
        Ok(())
    }
}

/// A named, ordered pipeline of passes.
pub struct PassManager {
    pipeline: Vec<(String, Box<dyn Pass>)>,
}

impl Default for PassManager {
    /// The default manager is the standard optimisation pipeline, not an empty
    /// one. `PassManager::new()` is still available for building a custom
    /// pipeline from scratch.
    fn default() -> Self {
        Self::standard()
    }
}

impl PassManager {
    /// An empty pipeline.
    pub fn new() -> Self {
        PassManager {
            pipeline: Vec::new(),
        }
    }

    /// Appends a pass.
    pub fn add<P: Pass + 'static>(&mut self, pass: P) -> &mut Self {
        let name = pass.name().to_string();
        self.pipeline.push((name, Box::new(pass)));
        self
    }

    /// The pipeline contents, in order.
    pub fn names(&self) -> Vec<String> {
        self.pipeline.iter().map(|(n, _)| n.clone()).collect()
    }

    /// Builder-style `add`.
    pub fn with<P: Pass + 'static>(mut self, pass: P) -> Self {
        self.add(pass);
        self
    }

    /// Runs every pass over every function exactly once.
    pub fn run_once(&self, module: &mut Module) -> Vec<PassReport> {
        let mut out = Vec::new();
        for (name, pass) in &self.pipeline {
            let mut changed = 0usize;
            for f in &mut module.functions {
                if f.is_extern {
                    continue;
                }
                if pass.run(f).changed {
                    changed += 1;
                }
            }
            out.push(PassReport {
                name: name.clone(),
                changed,
            });
        }
        out
    }

    /// Runs `pass` over every non-extern function, returning
    /// `(functions changed, instructions removed)`.
    fn run_pass(pass: &dyn Pass, module: &mut Module) -> (usize, usize) {
        let mut changed = 0usize;
        let mut removed = 0usize;
        for f in &mut module.functions {
            if f.is_extern {
                continue;
            }
            let outcome = pass.run(f);
            removed += outcome.removed;
            if outcome.changed {
                changed += 1;
            }
        }
        (changed, removed)
    }

    /// Runs the pipeline repeatedly until no pass reports a change.
    ///
    /// `max_iterations` bounds the total number of traversals, so the call
    /// always terminates. `0` means "no cap".
    pub fn run_to_fixpoint(&self, module: &mut Module, max_iterations: usize) -> PipelineReport {
        let mut trace = Vec::new();
        let mut iterations = 0usize;
        let mut converged = false;
        let mut total_removed = 0usize;
        let cap = if max_iterations == 0 {
            usize::MAX
        } else {
            max_iterations
        };

        while iterations < cap {
            iterations += 1;
            let mut any = false;
            for (name, pass) in &self.pipeline {
                let (changed, removed) = Self::run_pass(pass.as_ref(), module);
                total_removed += removed;
                if changed > 0 {
                    any = true;
                    trace.push(PassReport {
                        name: name.clone(),
                        changed,
                    });
                }
            }
            if !any {
                converged = true;
                break;
            }
        }

        PipelineReport {
            passes: self.names(),
            trace,
            iterations,
            converged,
            total_removed,
        }
    }

    /// The default optimisation pipeline shipped with the crate.
    pub fn standard() -> Self {
        let mut pm = Self::new();
        for p in standard_pipeline() {
            pm.pipeline.push((p.name().to_string(), p));
        }
        pm
    }

    /// Number of passes in the pipeline.
    pub fn len(&self) -> usize {
        self.pipeline.len()
    }

    /// True if the pipeline is empty.
    pub fn is_empty(&self) -> bool {
        self.pipeline.is_empty()
    }
}

/// Exposed for tests that want to build the default pipeline from the parts.
pub fn dead_code_elimination() -> DeadCodeElimination {
    DeadCodeElimination::new()
}
