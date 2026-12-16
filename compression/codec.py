"""Lossless representation for an exact map, separate from a shared order."""
from itertools import product, permutations
from collections import Counter
import math
from lib import save,get
from boxes import policy

def encode(t):
    # Undirected edges of the tree and its root.
    r,=[i for i,j in enumerate(t) if i==j]
    adj={i:set() for i in range(len(t))}
    for i,j in enumerate(t):
        if i!=j:adj[i].add(j);adj[j].add(i)
    digits=[]
    while len(adj)>2:
        i=min(k for k in adj if len(adj[k])==1)
        j,=adj.pop(i)
        digits.append(j);adj[j].remove(i)
    return r,tuple(digits)
def decode_tree(r,digits):
    live=set(range(len(digits)+2));adj={x:set() for x in live}
    for i,j in enumerate(digits):
        leaf=min(live-set(digits[i:]));live.remove(leaf)
        adj[j].add(leaf);adj[leaf].add(j)
    i,j=live
    adj[i].add(j);adj[j].add(i)
    # Orient outward in the traversal. Each new vertex points to its parent.
    f={r:r};queue=[r]
    for x in queue:
        for y in sorted(adj[x]):
            if y not in f:f[y]=x;queue.append(y)
    return tuple(f[i] for i in range(len(f)))

def endpoint(t):
    z=set(range(len(t)))
    for _ in range(len(t)-1):z={t[i] for i in z}
    if len(z)==1 and {t[i] for i in z}==z:return next(iter(z))
def enumerate_factor(n,roots):
    V=range(n)
    truth={m for m in product(V,repeat=n) if endpoint(m) in roots}
    coded=[decode_tree(r,d) for r in roots for d in product(V,repeat=n-2)]
    assert len(set(coded))==len(coded) and set(coded)==truth
    assert all(encode(t)==(r,d) for t,(r,d) in zip(coded,product(roots,product(V,repeat=n-2))))
    counts=Counter()
    for order in permutations(V):
        if order[0] in roots:counts.update(product(*policy(order)))
    assert set(counts)==truth
    k=len(roots)*math.factorial(n-1)
    assert sum(v==1 for v in counts.values())==k
    return dict(n=n,allowed_roots=roots,raw=n**n,valid=len(truth),orders=k,
                per_order=math.factorial(n-1),private=k)
def main():
    sizes=[]
    for n in range(2,7):
        a,b=[enumerate_factor(n,roots) for roots in [list(range(n//2,n)),list(range(n//2))]]
        sizes.append(dict(factors=[a,b],valid_pairs=a['valid']*b['valid'],
               all_pairs=n**(2*n),certificates=a['orders']*b['orders'],per_certificate=a['per_order']**2))
    parts=get('inferred.json')['parts']
    # 5 bits per factor. Encode roots in the learned coordinate systems.
    tables=[]
    for z in range(1024):
        halves=[]
        for part,d in zip(parts,(z>>5,z&31)):
            halves.append(decode_tree(part['positions'][d>>4],((d>>2)&3,d&3)))
        out=[None]*8
        for part,m in zip(parts,halves):
            for i,k,v in zip(part['fields'],part['key'],m):out[i]=k.index(v)
        tables.append(tuple(out))
    assert set(tables)==set(map(tuple,get('predicted.json')))
    raw=set(tables)
    raw_ok=sum(t[:i]+(t[i]^bit,)+t[i+1:] in raw for t in tables for i in range(8) for bit in (1,2))
    # A packed valid code has no unused bits to diagnose a mistaken edit.
    assert all(tables[z^(1<<i)]!=tables[z] for z in range(1024) for i in range(10))
    save('codec.json',dict(sizes=sizes,packed_flips_still_valid=10240,raw_flips_still_valid=raw_ok,
        raw_flips=16384,sample=[dict(bits=format(z,'010b'),row=tables[z]) for z in (0,1,7,93,1023)]))
    print(sizes[-1],raw_ok)
if __name__=='__main__':main()
