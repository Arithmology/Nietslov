# Nietslov changelog

What changed, newest first. Dates are those of the merge.

[README](README.md) · [Documentation](docs/README.md) · [Contributing](CONTRIBUTING.md)

## Unreleased

### 2026-12-25

- [CI](.github/workflows/check.yml) runs every published study that needs neither Python packages nor a C++ compiler, so a study whose expectations a change overtakes fails the check ([#169](https://github.com/Porismo/Nietslov/pull/169)).

### 2026-12-24

- The project is available under the [MIT License](LICENSE).
- The project now lives at [github.com/Porismo/Nietslov](https://github.com/Porismo/Nietslov). GitHub redirects the old address.
- The README, the documentation and this changelog follow the structure shared by every Porismo project.
- **Breaking.** A command that checks supplied evidence exits with status 1 when the evidence is rejected or the check runs out of budget. [CI](.github/workflows/check.yml) runs every check on each push and pull request ([#161](https://github.com/Porismo/Nietslov/pull/161)).
- **Breaking.** `exclusion`, `induce`, `transfer`, `blindspots` and `necessity` refuse null evidence, as `verify` does. They used to ignore it and start a new search. Omit the field to search ([#165](https://github.com/Porismo/Nietslov/pull/165)).
- A certificate that only native replay can check is refused with `no Lean export`, whether or not Lean is installed ([#162](https://github.com/Porismo/Nietslov/pull/162)).
- Lean checks counts, sums, means, probabilities and optima that the solver finds by merging partial results. They used to have no Lean proof, a proof that listed every choice, or one about the solver's own program ([#166](https://github.com/Porismo/Nietslov/pull/166)).
- The least and greatest value of a function of one unknown is exact, including irrational values, which have the new answer kind `algebraic_extremum`. Integer equations can be counted or proved to have no solution without a given range, and long sums can be evaluated. Lean checks the polynomial sums. The other new answers have native replay only ([#167](https://github.com/Porismo/Nietslov/pull/167)).
- Lean checks those other answers too: rational and irrational turning points, integer counts and exclusions from finite ranges or moduli, and points found by substitution. All 1,153 answers of the `elementary-questions` study have a Lean proof, which the new `elementary-lean` study checks. A turning point where the difference from the value vanishes to a higher order keeps native replay only ([#170](https://github.com/Porismo/Nietslov/pull/170)).

### 2026-12-21

- Integer declarations accept `impossible` as a goal, with a frozen set of 100 cases ([#158](https://github.com/Porismo/Nietslov/pull/158)).
- Exact counts share boundary states across cuts and cycles ([#153](https://github.com/Porismo/Nietslov/pull/153), [#160](https://github.com/Porismo/Nietslov/pull/160)) and cover orders, layered objects and relabeled relations ([#150](https://github.com/Porismo/Nietslov/pull/150), [#157](https://github.com/Porismo/Nietslov/pull/157)).
- Certificates cover sharp bounds on spherical pairs ([#155](https://github.com/Porismo/Nietslov/pull/155)), sign conditions on finite images ([#156](https://github.com/Porismo/Nietslov/pull/156)), images with a finite complement ([#151](https://github.com/Porismo/Nietslov/pull/151)) and empty sets of optimizers ([#149](https://github.com/Porismo/Nietslov/pull/149)).
- Joint moments, conditioned path probabilities and closed character measures are exact ([#152](https://github.com/Porismo/Nietslov/pull/152), [#154](https://github.com/Porismo/Nietslov/pull/154)).

### 2026-12-20

- **Breaking.** Mathematical manifests must be formal declarations. Statement-only documents are no longer accepted ([#143](https://github.com/Porismo/Nietslov/pull/143)).
- Versioned manifests compile to mathematics, and their proofs replay against the original document ([#105](https://github.com/Porismo/Nietslov/pull/105)). Complete integer and finite solution sets are certified ([#146](https://github.com/Porismo/Nietslov/pull/146)).
- The solver discovers intermediate questions and reductions from the target ([#67](https://github.com/Porismo/Nietslov/pull/67) to [#69](https://github.com/Porismo/Nietslov/pull/69)).
- Exact duality, Gram witnesses, quadrature and descent certify bounds, extrema and counts ([#71](https://github.com/Porismo/Nietslov/pull/71) to [#104](https://github.com/Porismo/Nietslov/pull/104)).

### 2026-12-19

- Search takes one budget for work, table storage and workers ([#63](https://github.com/Porismo/Nietslov/pull/63) to [#65](https://github.com/Porismo/Nietslov/pull/65)).
- Partition searches and balanced draws are certified in Lean ([#61](https://github.com/Porismo/Nietslov/pull/61), [#62](https://github.com/Porismo/Nietslov/pull/62)).

## 0.2.6

### 2026-12-19

- Shared equations are reduced and forced coordinates proved before anything is enumerated ([#54](https://github.com/Porismo/Nietslov/pull/54)).

## 0.2.5

### 2026-12-19

- Inverse images, exact observations and attained optima are certified ([#53](https://github.com/Porismo/Nietslov/pull/53)).

## 0.2.4

### 2026-12-19

- The solver reuses a proved value while keeping the original model's restrictions and evidence ([#52](https://github.com/Porismo/Nietslov/pull/52), [release](https://github.com/Porismo/Nietslov/releases/tag/v0.2.4)).

## 0.2.3

### 2026-12-19

- Replaying an interpretation preserves its units and witness requirements ([#51](https://github.com/Porismo/Nietslov/pull/51), [release](https://github.com/Porismo/Nietslov/releases/tag/v0.2.3)).

## 0.2.2

### 2026-12-19

- Declared domains survive translation, and an unspaced comma between digits returns `unknown` before search ([#50](https://github.com/Porismo/Nietslov/pull/50), [release](https://github.com/Porismo/Nietslov/releases/tag/v0.2.2)).

## 0.2.1

### 2026-12-19

- Exact requests keep their operands and domain across the Rust, command-line, agent and Python interfaces ([#43](https://github.com/Porismo/Nietslov/pull/43), [release](https://github.com/Porismo/Nietslov/releases/tag/v0.2.1)).

## 0.2.0

### 2026-12-17

- The exact engine and its native studies run in Rust, after 18 parity runs against the earlier engine.

## 0.1.0

### 2026-12-17

- The first Nietslov engine, with a decoder experiment ([#1](https://github.com/Porismo/Nietslov/pull/1)).
