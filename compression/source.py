"""Reproduce the previous experiment independently. No table keys go to inference."""
import itertools,random,json
from pathlib import Path
here=Path(__file__).parent
def read(n):return json.loads((here/n).read_text())
def write(n,o):(here/n).write_text(json.dumps(o,separators=(',',':'))+'\n')
# The two unchanged neighbors from the emergence checkpoint.
neighbor=((1,2,2,0),(0,0,3,0))
def next_states(r,s):
    return [s[:i]+(f[s[i-1]//2][s[i]],)+s[i+1:] for i,f in enumerate((r,neighbor,neighbor))]
def stationary(m):
    # All starts coincide and remain there after at most three changes.
    z={m[m[m[x]]] for x in range(4)}
    return len(z)==1 and {m[x] for x in z}==z
def family():
    rows=[m for m in itertools.product(range(4),repeat=4) if stationary(m)]
    starts=list(itertools.product(range(4),repeat=3))
    # No fixed joint state. No root pattern, signal rule or tree test here.
    valid=[p+q for p,q in itertools.product(rows,repeat=2)
           if all(next_states((p,q),s)!=[s]*3 for s in starts)]
    assert len(rows)==64 and len(valid)==1024
    return valid
def codebook(seed):
    rng=random.Random(seed)
    return rng.sample(range(8),8),[rng.sample(range(4),4) for _ in range(8)]
def hide(m,key):
    order,codes=key
    return tuple(codes[i][m[k]] for i,k in enumerate(order))
def reveal(m,key):
    order,codes=key
    z=[0]*8
    for i,k in enumerate(order):z[k]=codes[i].index(m[i])
    return tuple(z)
def sample(world,seed,size):
    key=codebook(1000000000+seed)
    return [hide(m,key) for m in random.Random(seed).sample(world,size)]
if __name__=='__main__':
    write('examples.json',sample(family(),20261216,64))
