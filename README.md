# Nietslov

Nietslov is a standalone Python engine for discovering how to represent
observations with fewer independent values. The package and the experiments
run with it grow together. [Every engine change comes with an experiment.](AGENTS.md)

## Use the engine

Install with `python -m pip install .` in a Python 3.10+ virtual environment.
The engine uses only the standard library. It works outside this repository.

```python
from nietslov import decode

model = decode([[2, 1, 0]])
model = decode([[0, 1, 1]], model=model)
print(model["ports"])  # (0, 1)
print(decode(model=model, live=[3, 5])["values"])  # 3, 5, 7/2 as exact fractions
```

A port is a site whose value the decoder needs. Each row of `weights`
reconstructs one site from the ports in order. Pass the model to another
application to continue learning or reconstruct a new reading. For a live
stream, `Decoder(sites)` exposes `observe(values)` and `read(live)`.

## Reproduce the research

```sh
nietslov list
nietslov run observations
nietslov decode '[[2,1,0],[0,1,1]]' --live '[3,5]'
```

The wheel includes the study inputs, code and reference evidence. Use
`nietslov run NAME` for any name in the list. Add `--output DIR` to save
the results in a new directory. Each archived study runs its regeneration
steps in a temporary copy and checks the results against the recorded evidence.

For the 15 earlier studies, install `python -m pip install '.[research]'`
with Python 3.13 and a C++ compiler. The extra pins Milfoil, SciPy and Z3.
`interaction` and `law` also compile simulations using `c++` with C++17.
The runs use frozen inputs, including any earlier conversations. They
reproduce the computations without contacting a model. Historical runtime
versions, timing measurements and receipt identifiers can differ.

## Build an interface

The CLI and `nietslov agent` use the same public functions. The agent reads
one JSON object on stdin and returns one JSON object. A successful response
has `ok` and `result`. Errors set `ok` to false, include `error` and exit
with a nonzero status. Use strings for exact fractions such as `"1/3"`.

| Python API | Agent request |
| --- | --- |
| `nietslov.decode(observations, live=None, model=None)` | `{"operation":"decode","observations":[[2,1]],"live":[3]}` |
| `nietslov.research.list_experiments()` | `{"operation":"list"}` |
| `nietslov.research.run_experiment(name, output=None)` | `{"operation":"run","name":"observations"}` |

```sh
echo '{"operation":"decode","model":{"ports":[0],"weights":[["1"],["1/2"]]},"live":[3]}' | nietslov agent
```

## Can successive readings replace richer arithmetic?

In [continuation](continuation/README.md), one snapshot with rational drive
recovered the linear decoder for only 5 of 112 six-site networks. That
study used algebraic numbers to carry several independent values in one
snapshot.

The [new experiment](experiments/observations.py) keeps the rational drive.
It gives Nietslov all six readings at each step, starting from rest. When the
current decoder cannot reconstruct a reading, the difference supplies the
next independent site and its reconstruction weights. The decoder stores only
the selected sites and their weights. The experiment passes only that model
from one step to the next, testing whether a new caller can resume it.

| Observations since rest | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reference decoders recovered | 5 | 24 | 57 | 84 | 104 | 112 |

At step four, keeping only that snapshot recovers 5 decoders. Learning from
all four recovers 84. At each step the recovered networks match exactly
those in the [earlier control](continuation/controls.json) at the corresponding
algebraic degree. This agreement holds for these 112 networks.

We check that the learned and reference spaces have equal dimension and
that every reference basis vector can be reconstructed. After six observations
we freeze the decoder. Reading only its selected sites reproduces all six
values at step seven in every network.
