"""Enumerate all reversible binary crosses, then test for a preferred axis."""
from lib import *
from itertools import product,combinations
bits=(0,1)
def inputs(k):return list(product(bits,repeat=k))
def val(row):return int(''.join(map(str,row)),2)
def legal(g,p):
    c,n,e,s,w=p
    return n^s==((g>>(4*c+2*e+w))&1)
def solves(g,i):
    return all(legal(g,p)!=legal(g,p[:i]+(1-p[i],)+p[i+1:]) for p in inputs(5))
def parity(g):
    for a,b in inputs(2):
        if all(legal(g,p)==((sum(p[1:])+a*p[0]+b)%2==0) for p in inputs(5)):
            return a,b

def records(sample):
    # A site is shared by exactly two of four records. Turn any binary
    # distinction of records into same/different at their shared site.
    sites=[tuple(i for i,row in enumerate(sample['triples'])if j in row)for j in range(6)]
    assert set(sites)==set(combinations(range(4),2))
    markings={tuple(int(a[i]!=a[j])for i,j in sites)for a in inputs(4)}
    assert len(markings)==8
    interior=[v for v in markings if all(sum(v[j]for j in row)%2==0 for row in sample['triples'])]
    assert len(interior)==4
    for t in sample['triples']:
        assert set(tuple(v[j]for j in t)for v in interior)=={p for p in inputs(3) if sum(p)%2==0}
    for i,j in combinations(sample['triples'],2):
        e=sorted(set(i)^set(j))
        assert set(tuple(v[k]for k in e)for v in markings)=={p for p in inputs(4) if sum(p)%2==0}
    # A separate, direction-free source of the three-port relation. The
    # comparisons on the three sides of any triangle of records have even parity.
    cells=[]
    for t in combinations(range(4),3):
        edges=[sites.index(q)for q in combinations(t,2)]
        values=sorted({tuple(v[j]for j in edges)for v in markings})
        assert values==[p for p in inputs(3) if sum(p)%2==0]
        cells.append(dict(records=t,sites=edges,values=values))
    return dict(m=sample['m'],sites=sites,markings=sorted(markings),cells=cells)
def glue(R,k):
    extended=set()
    for args in inputs(k):
        possible=[(u,v)for u,v in inputs(2) if (*args[:2],u)in R and
                 ((u,*args[2:])in R if k==4 else (u,args[2],v)in R and (v,*args[3:])in R)]
        if possible:extended.add(args)
    return extended
def main():
    old=[records(row)for row in get('direct.json')]
    rows=[]
    for g in range(256):
        solved=[i for i in range(5)if solves(g,i)]
        assert 1 in solved and 3 in solved
        rows.append(dict(rule=g,solved=solved,affine=parity(g)))
    both=[r for r in rows if 2 in r['solved'] and 4 in r['solved']]
    assert len(both)==4 and all(r['affine'] is not None for r in both)
    for row in old:
        for cell in row['cells']:
            for n in (4,5):
                R=glue(cell['values'],n)
                assert R=={p for p in inputs(n) if sum(p)%2==0}
    counts=collections.Counter(tuple(r['solved'])for r in rows)
    # Check the larger space of all north-as-output tables as well.
    accepted=[]
    for h in range(65536):
        if all(((h>>i)^(h>>(i+2)))&1 for i in range(16)if not i&2):
            accepted.append(sum(((h>>(4*c*2+4*e+w))&1)<<(4*c+2*e+w)for c,e,w in inputs(3)))
    assert sorted(accepted)==list(range(256))
    print(counts,both,flush=True)
    save('relations.json',dict(records=old,rules=rows,isotropic=both,axis_count=len(accepted)))
if __name__=='__main__':main()
