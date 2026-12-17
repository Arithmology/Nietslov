# How Nietslov grows

Nietslov consists of the `nietslov` package and the experiments run with it.
The package is a standalone engine that any application can use. **Every
experiment is an attempt to improve Nietslov. Every engine change must come
with a reproducible experiment in the same pull request.**

## API first

- Implement each capability in the public Python API first. The engine must
  work without a checkout, research dependencies or a particular interface.
- Give humans and agents access to every capability through that API.
  Keep the CLI and the structured agent interface in sync with it, including
  inputs, results and errors. Neither should require private imports,
  direct script execution or parsing human output to complete a task.
- Keep reusable behavior in the package. Keep the question, setup, controls
  and evidence in the experiment.

## One engine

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

- Every experiment must be fully reproducible through the installed
  `nietslov` CLI. Bundle its inputs, declare its dependencies, document
  the command and verify it from outside the checkout.
- Run the experiment through the public API. Compare against a baseline and
  report what changed, including negative results. An experiment can stand
  on its own when a proposed change fails. Tests alone cannot replace it.
