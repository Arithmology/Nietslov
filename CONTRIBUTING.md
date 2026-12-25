# Contributing to Nietslov

A question that should have an answer and returns `unknown` is as useful to report as a wrong result.

[README](README.md) · [Documentation](docs/README.md) · [Changelog](CHANGELOG.md)

## Report a problem

[Open an issue](https://github.com/Porismo/Nietslov/issues/new) with the declaration, the command, its output and the output of `nietslov describe`. Report security issues [privately](https://mikkokotila.com/contact/).

## Propose a change

1. Follow the [installation instructions](README.md#install) and create a branch from the latest `main`.
2. Keep the change focused on one result. Every change to the engine needs a reproducible experiment in the same pull request. [AGENTS.md](AGENTS.md) sets out how the engine grows, for people as well as agents.
3. Run the [checks](#checks) and note which ones you ran.
4. Open a pull request with a [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) title. Say what changed and how you checked it. Add a line to the [changelog](CHANGELOG.md) if a reader would notice the change.

Merging needs an approval from someone other than the last person to push.

## Checks

```sh
cargo test --locked --release
```

The tests expect Lean 4.37.1 to be the first `lean` on your `PATH`. Add `-- --include-ignored` to run the external proof checks too. To check the installed Python interfaces, install the research package in a Python 3.13 virtual environment first.

```sh
python -m pip install '.[research]'
python -m unittest discover -s tests
```

To repeat the published studies, install the CLI and run [the study script](.github/studies.sh). It runs every study that needs neither Python packages nor a C++ compiler, each as `nietslov run NAME --output DIR` in a new folder outside the checkout, and fails if any of them fails. The studies marked `[Lean 4.37.1]` need that Lean first on your `PATH`. Name `base`, `lean` or single studies to run fewer. The script needs `jq`.

```sh
cargo install --locked --path .
.github/studies.sh
```

[CI](.github/workflows/check.yml) runs all of these on every push and pull request, with `cargo fmt` and `cargo clippy`.
