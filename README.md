# Nietslov

Nietslov answers formally declared mathematical questions exactly and returns a certificate that anyone can replay, for researchers and for the agents that work with them.

## Why Nietslov?

A question often has a definite answer even when its unknowns do not. If $r + s = 13$, neither $r$ nor $s$ is known, yet $(r + s)^2$ must be 169. Finding such answers takes the right change of representation. Nietslov is for people and programs that need the answer exactly and need to show why it holds.

A computer algebra system applies the method you choose. A solver such as an SMT engine decides formulas you have already encoded. Nietslov takes the declaration alone, searches for a representation that settles it, and hands back evidence that can be checked without repeating the search, natively or in Lean.

**What it leaves out.** Nietslov does not interpret prose. You or your agent write the declaration, and you judge whether it says what you meant. When a search ends without a proof the answer is `unknown`, which leaves the question open.

## Demonstration

In how many ways can the six edges between four points be colored with two colors so that no triangle has a single color? Save the question as `edges.yaml`.

```yaml
version: 1
given: {V: 1..4}
unknowns:
  color: {type: function, from: "subsets(V,2)", to: [0,1]}
constraints:
  - forall: {T: "subsets(V,3)"}
    require: "not all_equal(e in subsets(T,2): color(e))"
goal: {count: color}
```

```console
$ nietslov manifest edges.yaml | jq -c .answer
{"kind":"count","count":"18"}
```

There are **18**. The figure draws them all.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/figures/demonstration-night.svg">
  <img src="docs/figures/demonstration-paper.svg" width="480" alt="The 18 ways to color the six edges between four points with two colors so that no triangle has a single color.">
</picture>

## Status

- **Version.** 0.2.6. The latest [tagged release](https://github.com/Porismo/Nietslov/releases) is 0.2.4.
- **Maturity.** Pre-1.0 research engine, actively developed. The declaration format is version 1.
- **Platforms.** macOS on Apple silicon and Linux, with Rust 1.100.0. [CI](.github/workflows/check.yml) runs on Ubuntu 24.04. Lean 4.37.1 is needed only for proofs checked in Lean.
- **Maintainer.** [Mikko Kotila](https://github.com/mikkokotila), as part of [Porismo](https://github.com/Porismo).
- **Changes.** See the [changelog](CHANGELOG.md).

## Install

You need Git, [rustup](https://rustup.rs/) and a system linker. The checkout pins Rust 1.100.0.

```sh
git clone https://github.com/Porismo/Nietslov.git
cd Nietslov
cargo install --locked --path .
```

The quickstart also uses [jq](https://jqlang.org/) to pass the certificate along.

## Quickstart

Inspect how `edges.yaml` was read, answer it, then check the certificate against the same declaration.

```sh
nietslov compile_manifest edges.yaml
nietslov manifest edges.yaml > result.json
jq -n --rawfile manifest edges.yaml --slurpfile result result.json \
  '{manifest: $manifest, certificate: $result[0].certificate}' | nietslov verify -
```

The last command reports `"valid": true` and `"binding": "against_input"`: the proof is sound, and it is about the question you declared.

## Usage

| To | Run |
| --- | --- |
| Answer a declared question | `nietslov manifest FILE` |
| Ask in the small expression language | `nietslov construct '{"problem":"Determine (r+s)^2 given r+s=13"}'` |
| Reconstruct readings from fewer sites | `nietslov decode '[[2,1,0],[0,1,1]]' --live '[3,5]'` |
| Look up any operation, with an example | `nietslov describe decode` |
| Serve a program or an agent | `nietslov agent --jsonl` |
| Repeat a published experiment | `nietslov run observations --output readings` |

The same operations are available from Rust through `nietslov::execute`.

**Full documentation:** [Guide](docs/guide.md) · [Reference](docs/reference.md) · [All pages](docs/README.md)

## Help

- **Questions.** Ask in [GitHub Issues](https://github.com/Porismo/Nietslov/issues).
- **Bugs.** [Open an issue](https://github.com/Porismo/Nietslov/issues/new) with the declaration, the command, its output and the output of `nietslov describe`.
- **Security.** [Write to the maintainer privately](https://mikkokotila.com/contact/). Keep sensitive details out of public issues.

## Contributing

Contributions are welcome. Every change to the engine comes with an experiment that shows what it improves. The [contribution guide](CONTRIBUTING.md) covers the checks to run before you open a pull request.

## License

No license has been granted yet. You can read the source here. To reuse or redistribute it, [ask the maintainer](https://mikkokotila.com/contact/).

## Citation

If you use Nietslov in your research, please cite it. Both forms mirror [CITATION.cff](CITATION.cff), which also feeds **Cite this repository** on GitHub. There is no DOI yet.

Kotila, M. (2026). Nietslov (Version 0.2.6) [Computer software]. https://github.com/Porismo/Nietslov

```bibtex
@software{Kotila_Nietslov_2026,
  author = {Kotila, Mikko},
  month = dec,
  title = {{Nietslov}},
  url = {https://github.com/Porismo/Nietslov},
  version = {0.2.6},
  year = {2026}
}
```
