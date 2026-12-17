# Nietslov

The [Python package](src/nietslov/) is the engine. Each experiment uses it
to test a possible improvement. [Every engine change comes with an experiment.](AGENTS.md)

## Can successive readings replace richer arithmetic?

In [continuation](continuation/README.md), one snapshot with rational drive
recovered the linear decoder for only 5 of 112 six-site networks. That
study used algebraic numbers to carry several independent values in one
snapshot.

The [new experiment](experiments/observations.py) keeps the rational drive.
It gives Nietslov all six readings at each step, starting from rest. When the
current decoder cannot reconstruct a reading, the difference supplies the
next independent site and its reconstruction weights. The decoder stores only
the selected sites and their weights.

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

Run from the repository root with Python 3.10 or later in a virtual environment.

```sh
python -m pip install .
python -m experiments.observations
```
