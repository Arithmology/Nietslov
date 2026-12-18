//! The experiment catalog is separate from the mathematics.
use crate::{experiments, Result};
use serde::Serialize;
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Serialize)]
pub struct Experiment {
    pub name: &'static str,
    pub title: &'static str,
    pub requires: &'static [&'static str],
    #[serde(skip)]
    native: Option<fn() -> Result<Value>>,
}

pub const CATALOG: &[Experiment] = &[
    Experiment {
        name: "observations",
        title: "Can successive rational readings replace one algebraic snapshot?",
        requires: &[],
        native: Some(experiments::observations),
    },
    Experiment {
        name: "constructions",
        title: "Can a question alone yield a verified infinite family?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::constructions),
    },
    Experiment {
        name: "measured-objects",
        title: "Can the same constraints recover a requested quantity in a different unit?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::measured_objects),
    },
    Experiment {
        name: "expression-closure",
        title: "Can one expression retain its meaning across models, objects and finite spaces?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::expression_closure),
    },
    Experiment {
        name: "conditioned-spaces",
        title: "Can equal remaining observations share one calculation without losing probability mass?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::conditioned_spaces),
    },
    Experiment {
        name: "definition-closure",
        title: "Can one definition recover every observable direction?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::definition_closure),
    },
    Experiment {
        name: "statement-recovery",
        title: "Can one complete reading preserve each premise and the requested observation?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::statement_recovery),
    },
    Experiment {
        name: "relational-models",
        title: "Can the same relationships recover different observations?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::relational_models),
    },
    Experiment {
        name: "finite-expressions",
        title: "Can a finite distribution retain the operands of an exact expression?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::finite_expressions),
    },
    Experiment {
        name: "quadratic-witnesses",
        title: "Can irrational inputs attain a rational observation?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::quadratic_witnesses),
    },
    Experiment {
        name: "product-bounds",
        title: "Can a product determine a finite integer domain?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::product_bounds),
    },
    Experiment {
        name: "periodic-observations",
        title: "How much of a periodic domain must be examined?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::periodic_observations),
    },
    Experiment {
        name: "observation-bounds",
        title: "Which bounds on the observation can be attained?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::observation_bounds),
    },
    Experiment {
        name: "affine-witnesses",
        title: "Can a forced observation be attained inside the allowed region?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::affine_witnesses),
    },
    Experiment {
        name: "implicit-quantities",
        title: "Can the question determine a representation for an unobserved quantity?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::implicit_quantities),
    },
    Experiment {
        name: "composed-observations",
        title: "Which intermediate observations suffice for the requested answer?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::composed_observations),
    },
    Experiment {
        name: "observable-images",
        title: "Can the possible answers be finite when the state is not?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::observable_images),
    },
    Experiment {
        name: "matrix-observations",
        title: "Which matrix observations share a representation?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::matrix_observations),
    },
    Experiment {
        name: "polynomial-calculus",
        title: "Can one polynomial representation prove slopes and integrals?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::polynomial_calculus),
    },
    Experiment {
        name: "question-roles",
        title: "Can a solver preserve the requested quantity across wordings?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::question_roles),
    },
    Experiment {
        name: "exact-scalars",
        title: "Can closed operations feed every representation?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::exact_scalars),
    },
    Experiment {
        name: "finite-observations",
        title: "Which observations of a list survive an unknown translation?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::finite_observations),
    },
    Experiment {
        name: "polynomial-operators",
        title: "Can the equation reveal the space of possible solutions?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::polynomial_operators),
    },
    Experiment {
        name: "polynomial-sums",
        title: "Can a solver discover one exact sum for every endpoint?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::polynomial_sums),
    },
    Experiment {
        name: "observables",
        title: "Can a polynomial observation be constant on an infinite solution set?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::observables),
    },
    Experiment {
        name: "complete-roots",
        title: "Can a finite index certify a complete answer on an unbounded field?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::complete_roots),
    },
    Experiment {
        name: "finite-goals",
        title: "Can integer constraints determine a reading when the hidden state varies?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::finite_goals),
    },
    Experiment {
        name: "goal-discovery",
        title: "When does a different representation settle the original question?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::goal_discovery),
    },
    Experiment {
        name: "auxiliary-questions",
        title: "Can a stronger question make a blocked construction possible?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::auxiliary_questions),
    },
    Experiment {
        name: "reductions",
        title: "Can meetings learned from small starts reduce larger Collatz orbits?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::reductions),
    },
    Experiment {
        name: "spectrum",
        title: "Can unnamed actions reveal a domain, local values and a zero test?",
        requires: &[],
        native: Some(experiments::spectrum),
    },
    Experiment {
        name: "questions",
        title: "Which polynomial questions answer other questions?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::questions),
    },
    Experiment {
        name: "quarter",
        title: "Can Lean independently prove that 1/4 is approached but never reached?",
        requires: &["Lean 4.37.1"],
        native: Some(experiments::quarter),
    },
    Experiment {
        name: "implications",
        title: "When does the span of closed observations admit an impossible reading?",
        requires: &[],
        native: Some(experiments::implications),
    },
    Experiment {
        name: "exploration",
        title: "Can probes reveal necessary consequences without supplied laws?",
        requires: &[],
        native: Some(experiments::exploration),
    },
    Experiment {
        name: "sweep-closures",
        title: "Does counting answers save probes over all four-site closures?",
        requires: &[],
        native: Some(experiments::sweep_closures),
    },
    Experiment {
        name: "sweep-wirings",
        title: "Do gains transfer to every four-site successor function?",
        requires: &[],
        native: Some(experiments::sweep_wirings),
    },
    Experiment {
        name: "sweep-joints",
        title: "What if single sites never reveal a consequence?",
        requires: &[],
        native: Some(experiments::sweep_joints),
    },
    Experiment {
        name: "sweep-histories",
        title: "Can one word identify several independent machines faster?",
        requires: &[],
        native: Some(experiments::sweep_histories),
    },
    Experiment {
        name: "sweep-scale",
        title: "Do early gains survive a complete fourteen-site learning run?",
        requires: &[],
        native: Some(experiments::sweep_scale),
    },
    Experiment {
        name: "histories",
        title: "Which parts of an interaction history can be retained as a set?",
        requires: &[],
        native: Some(experiments::histories),
    },
    Experiment {
        name: "arithmetic",
        title: "Can unbounded arithmetic reveal its own finite state space?",
        requires: &[],
        native: Some(experiments::arithmetic),
    },
    Experiment {
        name: "absence",
        title: "When can an event that has never occurred be excluded forever?",
        requires: &[],
        native: Some(experiments::absence),
    },
    Experiment {
        name: "induction",
        title: "Which states and interactions can jointly explain an unlabelled record?",
        requires: &[],
        native: Some(experiments::induction),
    },
    Experiment {
        name: "interactions",
        title: "Can repeated trials reveal both predictive states and interaction effects?",
        requires: &[],
        native: Some(experiments::interactions),
    },
    Experiment {
        name: "renewal",
        title: "Can a continuous history supply its own repeatable trials?",
        requires: &[],
        native: Some(experiments::renewal),
    },
    Experiment {
        name: "transfer",
        title: "Which experiments and consequences can two systems share?",
        requires: &[],
        native: Some(experiments::transfer),
    },
    Experiment {
        name: "blindspots",
        title: "Which different actions does the engine itself identify?",
        requires: &[],
        native: Some(experiments::blindspots),
    },
    Experiment {
        name: "necessity",
        title: "Which differences does a changing record have to keep?",
        requires: &[],
        native: Some(experiments::necessity),
    },
    Experiment {
        name: "joints",
        title: "Can identical streams require different joint observations?",
        requires: &[],
        native: Some(experiments::joints),
    },
    Experiment {
        name: "numerical-representations",
        title: "A number you can use in reverse",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "discovery",
        title: "Let the relation determine what to remember",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "rule-discovery",
        title: "When the machine chooses its next experiment",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "substrate",
        title: "How little does a numerical machine need to be told?",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "recognition",
        title: "When the machine can replace part of itself",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "emergence",
        title: "When the loop supplies its own requirement",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "compression",
        title: "One order can build a machine and prove its behavior",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "interpretation",
        title: "How a machine can discover a space of interpretations",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "interaction",
        title: "How an observation can prepare its own experiment",
        requires: &["research", "c++17"],
        native: None,
    },
    Experiment {
        name: "readiness",
        title: "The record is in the change",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "law",
        title: "Where a response comes from",
        requires: &["research", "c++17"],
        native: None,
    },
    Experiment {
        name: "arrow",
        title: "An interaction that implies a larger copy of itself",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "time",
        title: "The empty house",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "contradiction",
        title: "What a contradiction forces",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "continuation",
        title: "What continues when a decoder fails?",
        requires: &["research"],
        native: None,
    },
    Experiment {
        name: "depth",
        title: "How deep a decision graph can we address exactly?",
        requires: &[],
        native: Some(experiments::depth),
    },
    Experiment {
        name: "reuse",
        title: "What changes when independent work is factored and a graph is reused?",
        requires: &[],
        native: Some(experiments::reuse),
    },
];

fn interpreter() -> PathBuf {
    if let Some(path) = env::var_os("NIETSLOV_PYTHON") {
        return PathBuf::from(path);
    }
    env::current_exe()
        .ok()
        .map(|exe| {
            exe.with_file_name(if cfg!(windows) {
                "python.exe"
            } else {
                "python"
            })
        })
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("python3"))
}

// Only the historical protocols need the optional research environment.
fn archived(name: &str, output: Option<&Path>) -> Result<Value> {
    let mut command = Command::new(interpreter());
    command.args(["-I", "-m", "_nietslov_archive.experiments.runner", name]);
    if let Some(dir) = output {
        command.arg(dir);
    }
    let reply = command
        .output()
        .map_err(|e| format!("install nietslov[research] to reproduce {name} ({e})"))?;
    if !reply.status.success() {
        let detail = String::from_utf8_lossy(&reply.stderr);
        if detail.contains("No module named '_nietslov_archive") {
            return Err(format!("install nietslov[research] to reproduce {name}"));
        }
        return Err(detail.trim().into());
    }
    serde_json::from_slice(&reply.stdout).map_err(|e| format!("invalid {name} report ({e})"))
}

/// Run from the bundled inputs. Never replace an existing evidence directory.
pub fn run(name: &str, output: Option<&Path>) -> Result<Value> {
    let study = CATALOG
        .iter()
        .find(|e| e.name == name)
        .ok_or_else(|| format!("unknown experiment {name}"))?;
    if output.is_some_and(Path::exists) {
        return Err("output directory already exists".into());
    }
    let Some(run) = study.native else {
        return archived(name, output);
    };
    let result = run()?;
    if let Some(dir) = output {
        if let Some(parent) = dir.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::create_dir(dir).map_err(|e| e.to_string())?;
        if matches!(
            name,
            "constructions"
                | "auxiliary-questions"
                | "goal-discovery"
                | "finite-goals"
                | "complete-roots"
                | "observables"
                | "polynomial-sums"
                | "polynomial-operators"
                | "finite-observations"
                | "exact-scalars"
                | "question-roles"
                | "polynomial-calculus"
                | "matrix-observations"
                | "observable-images"
                | "composed-observations"
                | "implicit-quantities"
                | "affine-witnesses"
                | "observation-bounds"
                | "periodic-observations"
                | "product-bounds"
                | "quadratic-witnesses"
                | "finite-expressions"
                | "relational-models"
                | "statement-recovery"
                | "definition-closure"
                | "conditioned-spaces"
                | "expression-closure"
                | "measured-objects"
        ) {
            fs::write(dir.join("lean-toolchain"), crate::lean::TOOLCHAIN)
                .map_err(|e| e.to_string())?;
            for (i, case) in result["cases"].as_array().unwrap().iter().enumerate() {
                if let Some(cert) = case.get("certificate").filter(|c| !c.is_null()) {
                    let source = if cert["schema"] == crate::goal::SCHEMA {
                        serde_json::from_value::<crate::goal::Certificate>(cert.clone())
                            .map_err(|e| e.to_string())?
                            .lean_source()?
                    } else if cert["schema"] == crate::operator::SCHEMA {
                        serde_json::from_value::<crate::operator::Certificate>(cert.clone())
                            .map_err(|e| e.to_string())?
                            .lean_source()?
                    } else {
                        crate::wire::parse_family(cert)?.lean_source()?
                    };
                    fs::write(
                        dir.join(format!("certificate{i}.json")),
                        format!("{cert}\n"),
                    )
                    .map_err(|e| e.to_string())?;
                    fs::write(dir.join(format!("Proof{i}.lean")), source)
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        if matches!(name, "quarter" | "reductions" | "questions") {
            let certificate = &result["certificate"];
            let source = if name == "quarter" {
                crate::lean::source(&crate::wire::parse_certificate(certificate)?)
            } else if name == "questions" {
                crate::wire::parse_questions(certificate)?.lean_source()?
            } else {
                crate::wire::parse_reduction(certificate)?.lean_source()?
            };
            fs::write(dir.join("certificate.json"), format!("{certificate}\n"))
                .map_err(|e| e.to_string())?;
            fs::write(dir.join("lean-toolchain"), crate::lean::TOOLCHAIN)
                .map_err(|e| e.to_string())?;
            fs::write(dir.join("Proof.lean"), source).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
        fs::write(dir.join("result.json"), text + "\n").map_err(|e| e.to_string())?;
    }
    Ok(result)
}
