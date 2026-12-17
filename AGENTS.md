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

## Experiments

- Every experiment must be fully reproducible through the installed
  `nietslov` CLI. Bundle its inputs, declare its dependencies, document
  the command and verify it from outside the checkout.
- Run the experiment through the public API. Compare against a baseline and
  report what changed, including negative results. An experiment can stand
  on its own when a proposed change fails. Tests alone cannot replace it.
