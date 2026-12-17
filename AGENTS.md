# How Nietslov grows

Nietslov consists of the `nietslov` package and the experiments run with it.
The package is the engine. **Every experiment is an attempt to improve
Nietslov. Every engine change must come with a reproducible experiment in
the same pull request.**

- Put reusable behavior in `src/nietslov/`. Keep the setup, controls and
  evidence in the experiment.
- Run the experiment through the package. State what you tried to improve,
  how to repeat the experiment and what changed against the baseline.
- Report failures as well as successes. An experiment can stand on its own
  when the proposed change fails. Tests alone cannot replace an experiment.
