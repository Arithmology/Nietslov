# How Nietslov grows

Nietslov consists of the `nietslov` package and the experiments run with it.
The package is a standalone engine that any application can use. **Every
experiment is an attempt to improve Nietslov. Every engine change must come
with a reproducible experiment in the same pull request.**

## Mathematical input

- A human or an agent translates the question into a versioned formal
  declaration outside Nietslov. Keep prose, paraphrases and evaluation
  keys outside the engine. Never implement natural-language inference,
  wording rules or fallback parsing. Reject unsupported declarations.
- Expose the compiler and its schema to every caller. Discovery consumes
  the compiled mathematics. Replay binds the original declaration, the
  compiled problem and the proof. A successful replay certifies the
  mathematical declaration. The caller checks fidelity to the source.
- Freeze the exact declaration before evaluation. Report transcription,
  compilation, discovery and verification separately. Do not supply
  derived answers, proof strategies or benchmark identifiers to search.

- Keep evaluation inputs and rescaled versions out of API examples.
  For blind trials install with `--no-default-features` so participants
  receive the same solver and formal schema without the research corpus
  or worked examples. Record the revision and executable hash.

## API first

- Implement every capability in the public Rust API first. The engine must
  work without a checkout, research dependencies or a particular interface.
- Give humans and agents access to every capability through that API.
  Keep the CLI and the structured agent interface in sync with it, including
  inputs, results and errors. Register the operation, inputs, result and a
  runnable example in `src/operations.json`. Verify it through `describe` and
  the installed CLI, including the agent transport. Neither interface should
  require private imports, direct script execution or parsing human output
  to complete a task.
- Keep reusable behavior in the package. Keep the question, setup, controls
  and evidence in the experiment.

## Keep the hot path hot

- Factor independent subproblems and common expressions wherever applicable.
  Prepare, validate and compile once. Keep parsing, serialization, setup and
  evidence gathering outside repeated computation.
- Measure the changed path against its predecessor in release mode. Report
  the workload, results and any regressions. Verify equality independently
  of timings.

## One engine

- The standalone crate and binary must run without a Python runtime.
  Research bindings only adapt data and call the Rust API. Keep study
  dependencies and independent controls outside the solver.
- Every experiment must use the public engine for the computation it studies.
  Move reusable solving logic into the package. Keep independent calculations
  as explicit controls. They must never supply a missing result.
- Before replacing a computation, run the old and proposed implementations on
  the same inputs and compare their evidence side by side. Record failures,
  counterexamples, inconclusive outcomes and any differences. Switch only after
  accounting for them. Remove the superseded path.
- Never dispatch on a study name in the solver, hard-code a result or use
  recorded evidence as a substitute for running the computation.

## Experiments

- Keep Math in Steps as an external evaluation set. Never derive engine
  rules, choices, fixtures or training data from its problems, solutions
  or traces. Develop on independent inputs. Freeze the installed revision
  first. For every benchmark run assign a fresh isolated sub-agent and
  follow [the fixed protocol](benchmarks/TEMPLATE.md) verbatim. Report
  each group of 60 and separate autonomous answers from assisted controls.
  Run the [single-request control](benchmarks/assisted/TEMPLATE.md) with
  its own fresh evaluator using the original frozen files, never new
  transcriptions. Check the external manifest against the copy here.
  Keep the three scores separate and compare them on identical inputs.
  Report a table by group and overall with the change from the previous
  round in percentage points. Answered uses all questions. Incorrect uses
  only answers. Show a dash for no denominator. Mark higher coverage or
  lower error green, the reverse red, and unchanged values neutral.
  Render the history with `node benchmarks/report.mjs REPORT.html LABEL
  RAW_DIR ASSISTED_DIR LABEL RAW_DIR ASSISTED_DIR ...` in chronological order.

- Every experiment must be fully reproducible through the installed
  `nietslov` CLI. Bundle its inputs, declare its dependencies, document
  the command and verify it from outside the checkout. CI runs every
  study that needs neither Python packages nor a C++ compiler this way
  with [`.github/studies.sh`](.github/studies.sh), so a study fails the
  check once a change overtakes its expectations. Update the study and
  its section in [experiments/README.md](experiments/README.md) in the
  same pull request. Verify the research studies yourself.
- Run the experiment through the public API. Compare against a baseline and
  report what changed, including negative results. An experiment can stand
  on its own when a proposed change fails. Tests alone cannot replace it.
