"""Research probe for a single linear equation over unsigned w-bit integers.

Run with Python 3.11+ and SymPy. Milfoil with Z3 must be on PATH.
Output is written next to this file.
"""
import json
from itertools import product
from math import lcm
from pathlib import Path
import subprocess
import sympy as sp

root = Path(__file__).resolve().parent
coefficients = (3, 5, -7)
variables = ("x", "y", "z")

def save(name, value):
    (root / name).write_text(json.dumps(value, indent=2) + "\n")

def condition(scale, rhs, op="=="):
    return {"coefficients": dict(zip(variables, [scale * v for v in coefficients])),
            "op": op, "rhs": rhs}

def claim(label, extra, target):
    return {"id": label, "statement": "Check local integer transition equivalence or reject impossibility.",
            "parameters": {"z3": {"variables": dict.fromkeys(variables, "int"),
            "assumptions": [{"coefficients": {v: 1}, "op": ">=", "rhs": 0}
                            for v in variables] + extra, "target": target}},
            "stages": [{"solvers": ["z3"]}]}

# Maintain coefficients dot suffix = state. Read the next low bit of each variable.
states, rows, claims, edges = [0], [], [], []
for index, state in enumerate(states):
    targets = []
    for bits in product(range(2), repeat=len(coefficients)):
        rem = state - sum(i * j for i, j in zip(coefficients, bits))
        label = f"q{index}b" + "".join(map(str, bits))
        edges.append({"id": label, "state": state, "bits": bits,
                      "next": None if rem % 2 else rem // 2})
        if rem % 2:
            claims.append(claim(label + "fail", [], condition(2, rem, "!=")))
            continue
        nxt = rem // 2
        if nxt not in states:
            states.append(nxt)
        targets.append(nxt)
        claims.append(claim(label + "f", [condition(2, rem)], condition(1, nxt)))
        claims.append(claim(label + "r", [condition(1, nxt)], condition(2, rem)))
    rows.append(targets)
M = sp.Matrix([[row.count(s) for s in states] for row in rows])
save("automaton.json", {"coefficients": coefficients, "start": 0, "accept": [0],
     "states": states, "edges": edges, "matrix": [list(map(int, row)) for row in M.tolist()]})

# Exact matrix identities, with no width samples used to choose the recurrence.
e = sp.eye(M.rows)[:, 0]
C = e
while True:
    C = C.row_join(M * C[:, -1])
    rel = C.nullspace()
    if rel:
        break
assert C * rel[0] == sp.zeros(M.rows, 1)
t = sp.Symbol("t")
q = sum(c * t**i for i, c in enumerate(rel[0]))
roots, period = [], 1
for f, order in sp.factor_list(q, t)[1]:
    poly = sp.Poly(f, t)
    if order != 1:
        raise ValueError("Repeated mode. Keep the matrix representation.")
    if poly.is_cyclotomic:
        p = 1
        while sp.rem(t**p - 1, f, t) != 0:
            p += 1
        period = lcm(period, p)
    elif poly.degree() == 1:
        roots.append(-poly.nth(0) / poly.nth(1))
    else:
        raise ValueError("Unresolved algebraic mode. Keep the matrix representation.")
growth = {}
for r in roots:
    d = sp.cancel(q / (t - r))
    cols = sp.Poly(d, t)
    growth[r] = sum(cols.nth(i) * C[0, i] for i in range(cols.degree() + 1)) / d.subs(t, r)
def growing(w):
    return sum(val * r**w for r, val in growth.items())
c = [(M**i)[0, 0] - growing(i) for i in range(period)]
scale = lcm(*(x.q for x in [*growth.values(), *c]))
assert sp.rem((t**period-1)*sp.prod(t-r for r in roots), q, t) == 0
assert all((M**i)[0, 0] == growing(i) + c[i % period] for i in [*range(C.cols), 64, 128])
save("count.json", {"annihilator_ascending": [int(v) for v in rel[0]],
    "factorization": str(sp.factor(q)), "period": period, "denominator": scale,
    "powers": {str(r): int(val * scale) for r, val in growth.items()},
    "correction": [int(x * scale) for x in c],
    "matrix_counts": {str(w): int((M**w)[0, 0]) for w in [*range(11), 64, 128]}})

# Only the local equivalences are sent to Milfoil. The recurrence uses SymPy.
version = subprocess.check_output(["milfoil", "--version"], text=True).strip()
for i in range(0, len(claims), 20):
    k = i // 20 + 1
    batch = {"version": "milfoil/v1", "operation": "evaluate", "claims": claims[i:i+20]}
    save(f"plan-{k:02}.json", batch)
    raw = subprocess.check_output(["milfoil", "agent"], input=json.dumps(batch), text=True)
    (root / f"result-{k:02}.json").write_text(raw)
    result = json.loads(raw)
    assert result["ok"]
    reports = result["result"]["profiles"]["mathematical_possibility"]
    assert [r["claim"]["id"] for r in reports] == [x["id"] for x in batch["claims"]]
    for report in reports:
        ev, = report["evidence"]
        assert ev["solver"] == "z3" and ev["status"] == "supported"
        assert ev["details"] == {"assumptions": "sat", "negated_target": "unsat"}
save("summary.json", {"milfoil": version, "sympy": sp.__version__, "states": len(states),
    "bit_triples": len(edges), "supported": len(claims), "period": period})
print((root / "summary.json").read_text())
