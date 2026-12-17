# One engine across the original 17 experiments

We ran the installed package at [269a598](https://github.com/mikkokotila/nietslov/commit/269a598447640af058dfa69b6577c58f2846a57c)
and a staged migration on the same inputs outside both checkouts. We compared
the results before switching the experiments. The candidate regenerated the
outputs in an empty workspace containing only the study's inputs and code.

Every `result.json` matched byte for byte. Of 427 generated JSON and HTML
files, 414 matched byte for byte. All 13 differences occurred in discovery.
Nine files had local timing measurements, three differed only in key order,
and one recorded the new source digest. Both digests were verified against
their own source. The [comparison](../tests/parity.py) checks 63 additional
files including input data, C++ sources and templates. It excludes execution
logs and source manifests. The runner checks the manifests separately.

| Experiment | Computation supplied by Nietslov | Baseline files | Candidate files | Equal after checks |
| --- | --- | ---: | ---: | ---: |
| observations | Incremental exact projection | 1 | 1 | 1 |
| joints | Projection with a shared relation search | 1 | 1 | 1 |
| numerical-representations | Count and unrank bounded integer pairs | 26 | 26 | 26 |
| discovery | Normalize polynomials, build the counted graph and address points | 102 | 102 | 102 |
| rule-discovery | Shortest distinguishing inputs and all compatible symbol maps | 39 | 39 | 39 |
| substrate | Span closure, rank and identities | 23 | 23 | 23 |
| recognition | Identify live ports and reconstruct omitted signals | 31 | 31 | 31 |
| emergence | Recurrent cycles and distances to closed states | 33 | 33 | 33 |
| compression | Infer cycle profiles and join admissible records | 14 | 14 | 14 |
| interpretation | Linear identities and feasible binary supports | 12 | 12 | 12 |
| interaction | Null spaces of contact equations and reachable states | 24 | 24 | 24 |
| readiness | Reachability and restricted mutual reachability for fair schedules | 22 | 22 | 22 |
| law | Incidence constraints, binary rank and cycles | 24 | 24 | 24 |
| arrow | Ranks of projected binary observations | 20 | 20 | 20 |
| time | Binary spans, images and parity constraints | 19 | 19 | 19 |
| contradiction | Span membership, dependence witnesses and clause covers | 16 | 16 | 16 |
| continuation | Exact rational and modular reconstruction in live coordinates | 20 | 20 | 20 |

The model equations, experimental search policies, simulations and controls
remain in the studies. The research extra still runs Milfoil, Z3 and numerical
libraries. The shared engine has no research imports. The discovery control
still rejects the original range claim. Its 60,309 interval checks include
1,480 counterexamples and 10 inconclusive results. Numerical representations
still has seven inconclusive claims. Equality here means reproducibility
on these inputs. It does not imply that every original claim was true.

## Repeat the comparison

Use Python 3.13 with C++17 and two fresh environments. From a clean checkout
run the following commands. Both wheels must use the same dependencies.

```sh
set -eu
repo=$PWD
work=$(mktemp -d)
mkdir "$work/old" "$work/before" "$work/after"
git archive 269a598447640af058dfa69b6577c58f2846a57c | tar -x -C "$work/old"
cd "$work"
python3.13 -m venv a
python3.13 -m venv b
a/bin/python -m pip install './old[research]'
b/bin/python -m pip install "$repo[research]"
echo '{"operation":"list"}' | a/bin/nietslov agent > before/catalog.json
a/bin/python -c 'import json; print(*(r["name"] for r in json.load(open("before/catalog.json"))["result"]),sep="\n")' > names
while read -r name; do
    a/bin/nietslov run "$name" --output "before/$name"
    b/bin/nietslov run "$name" --output "after/$name"
done < names
b/bin/python "$repo/tests/parity.py" before after
b/bin/nietslov run implications
```

Each line gives the name, files compared, byte-identical files and digest
of the compared evidence. The new [implications study](implications.rs)
uses direct enumeration as its own baseline.
