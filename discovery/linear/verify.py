"""Standard-library independent verification for the 3x+5y=7z research probe."""
import json
from pathlib import Path
from itertools import product

root = Path(__file__).resolve().parent
def read(name):
    return json.loads((root/name).read_text())
d = read("count.json")
a = read("automaton.json")
def formula(w):
    num = sum(v * int(r)**w for r, v in d["powers"].items()) + d["correction"][w % d["period"]]
    result, rem = divmod(num, d["denominator"])
    assert rem == 0
    return result

# Independent integer count. For fixed z the unrestricted pairs solve 3x+5y=m.
# Hence y = 2m (mod 3), 0 <= y <= m//5. Increasing m by 105 adds
# exactly 7 such y. Group z into steps of 15 and sum arithmetic progressions.
def unrestricted(n, shift):
    start = (shift + 6) // 7
    total = 0
    for z in range(start, min(start + 15, n)):
        m = 7*z - shift
        y0 = (2*m) % 3
        first = 1 + (m//5 - y0)//3
        length = 1 + (n-1-z)//15
        total += length*first + 7*length*(length-1)//2
    return total

def independent(w):
    n = 1 << w
    # Subtract x >= n and y >= n. The intersection would require 7z >= 8n.
    return unrestricted(n, 0) - unrestricted(n, 3*n) - unrestricted(n, 5*n)

# Reconstruct each transition by substitution and verify the integer matrix.
states = a["states"]
assert a["coefficients"] == [3,5,-7] and a["start"] == 0 and a["accept"] == [0]
assert len(set(states)) == len(states) and states[0] == 0
edges = {(e["state"],tuple(e["bits"])): e["next"] for e in a["edges"]}
assert len(edges) == len(a["edges"]) == len(states)*8
M = []
for state in states:
    row = [0]*len(states)
    for x,y,z in product(range(2),repeat=3):
        q, rem = divmod(state-3*x-5*y+7*z, 2)
        assert edges[state,(x,y,z)] == (None if rem else q)
        if not rem:
            row[states.index(q)] += 1
    M.append(row)
assert M == a["matrix"]

# Both the matrix count and formula are annihilated by (E^p-1) prod(E-r),
# where E advances width by one. Equality of the first degree-many terms
# proves equality at every width by the resulting monic integer recurrence.
ann = [-1] + [0]*(d["period"]-1) + [1]
for r in d["powers"]:
    ann = [a0-int(r)*b0 for a0,b0 in zip([0]+ann, ann+[0])]
v = [1] + [0]*(len(states)-1)
check = [0]*len(v)
for w, k in enumerate(ann):
    assert v[0] == formula(w)
    check = [a0+k*b0 for a0,b0 in zip(check,v)]
    v = [sum(i*j for i,j in zip(row,v)) for row in M]
assert not any(check)
for w in range(129):
    assert formula(w) == independent(w)
    if str(w) in d["matrix_counts"]:
        assert formula(w) == d["matrix_counts"][str(w)]
    if w <= 10:
        n = 1 << w
        brute = sum(1 for x in range(n) for y in range(n)
                    if (3*x+5*y) % 7 == 0 and 3*x+5*y < 7*n)
        assert brute == formula(w)
summary = {"all_widths": "Reconstructed transitions and verified common monic recurrence and initial values.",
    "independent_lattice_count": "All widths 0 through 128 matched.",
    "direct_xy_enumeration": "All widths 0 through 10 matched.",
    "count64": independent(64), "count128": independent(128)}
(root/"verification.json").write_text(json.dumps(summary,indent=2)+"\n")
print((root/"verification.json").read_text())
