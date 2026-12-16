"""Small direct cross-checks with no symmetry or finite-field pruning."""
from itertools import permutations,product,combinations
from lib import get,save
from census import code,expand,equations
from unclocked import strong,graph,witness
from readout import analyze
from random import Random
def small():
    from sympy import Matrix
    rows=[]
    for n in (3,4):
        for k in range((n+1)//2, min(5,n*(n-1)//2)+1):
            # Enumerate unordered pair sets, their cyclic orders and all
            # orientations except the whole-orbit swap. Quotient only at the end.
            unique={}
            for edges in combinations(combinations(range(n),2),k):
                if len(set().union(*edges))!=n:continue
                for tail in permutations(edges[1:]):
                    for choices in product(range(2),repeat=k-1):
                        H=[edges[0]]+[e[::-1]if t else e for e,t in zip(tail,choices)]
                        unique[code(H)]=H
            count=0
            for H in unique.values():
                N=equations(expand(H)).nullspace()
                count+=len({tuple(u[i]for u in N)for i in range(n)})==n
            result,=[r for r in get('census.json')['report']if(r['n'],r['k'])==(n,k)]
            assert count==result['count']
            rows.append(dict(n=n,k=k,all=len(unique),additive=count))
    return rows
def raw(n):
    v=range(n);num=0
    for F in product(product(v,repeat=n),repeat=n):
        if not all(a[b[x]]==b[a[x]]for a,b in combinations(F,2)for x in v):continue
        if strong(graph(F)):
            assert all(len(set(a))==n for a in F)
            num+=1
    assert num==get('unclocked.json')['survey'][n-2]['counts']['strong']
    return num
def renamed():
    F=get('device.json');base=analyze(F)
    names=sorted(F);rng=Random(471)
    for _ in range(100):
        p=dict(zip(names,rng.sample(names,7)))
        g={p[x]:{p[y]:F[x][y]for y in names} for x in names}
        g={x:{y:p[g[x][y]]for y in names}for x in names}
        result=analyze(g)
        assert all(result['h'][p[x]]==base['h'][x]for x in names)
    return 100
if __name__=='__main__':
    data=dict(cycles=small(),strong_unrestricted={n:raw(n)for n in (2,3)},renamings=renamed())
    print(data);save('validation.json',data)
