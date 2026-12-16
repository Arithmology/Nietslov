"""From a scrambled space of possible assignments, discover the small constraints first."""
from field import coordinates,dim,save,product,combinations,bit
from blind import smallest,local,decode
from random import Random
from collections import Counter
import math
def circuits(V):
    assert len(set(V))==len(V) and 0 not in V
    K=range(len(V))
    pairs={V[i]^V[j]:(i,j)for i,j in combinations(K,2)}
    assert len(pairs)==math.comb(len(V),2) and set(pairs).isdisjoint(V)
    # A fifth site plus four more, without deciding its role.
    supports=set()
    for i,x in enumerate(V):
        for pair,(j,k) in pairs.items():
            if i>=j:continue
            q=pairs.get(pair^x)
            if q is not None and k<q[0]:supports.add((i,j,k,*q))
    return {i:frozenset(v)for i,v in enumerate(sorted(supports))}
def run(n,seed):
    F=coordinates(n);rng=Random(seed)
    P=list(product(range(n),repeat=2));rng.shuffle(P)
    raw=[F[p] for p in P];rank=dim(raw)
    # A random full-rank set of alternative fields, relative to a random reference.
    V=[0]*len(P)
    while dim(V)<rank:
        row=rng.getrandbits(max(raw).bit_length())
        V=[(v<<1)|((row&t).bit_count()%2)for v,t in zip(V,raw)]
    ann=circuits(V);B=smallest(ann)
    assert B==local(ann)
    result,unsure=decode(ann,B)
    # Only now open the location key for scoring.
    def key(i):
        points=[P[k]for k in ann[i]]
        x,y=map(lambda z:sum(z)//5,zip(*points))
        r=max(a-x for a,b in points)
        assert set(points)=={(x,y),(x+r,y),(x-r,y),(x,y+r),(x,y-r)}
        return r,x,y
    for i,(parents,h,p)in result.items():
        r,x,y=key(i)
        assert (x,y)==P[p] and key(h)==(r//2,x,y)
        assert all(key(j)[0]*2==r for j in parents)
    assert len(B)==len(result)+len(unsure)
    return dict(n=n,seed=seed,rank=rank,events=len(ann),cancellations=len(B),identified=len(result),ambiguous=len(unsure))
if __name__=='__main__':
    data=[run(n,13000+31*n+i) for n in (7,9,11)for i in range(3)]
    print(data[::3]);save('unlabeled.json',data)
