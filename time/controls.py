"""All 735,471 eight-versus-sixteen partitions of the observed sites."""
from empty import *
def controls():
    p,_,f=geometry()
    V=rows(coordinates(8),p+f)
    assert dim(V)==16
    dist=collections.Counter();minima=[]
    K=set(range(24))
    for selection in combinations(range(24),8):
        A=dim(V[k] for k in selection);B=dim(V[k]for k in K.difference(selection))
        dist[A,B]+=1
        if A+B<=20:minima.append(selection)
    print(dist,len(minima),minima[:3],flush=True)
    table=[dict(small=i,large=j,common=i+j-16,number=v)for (i,j),v in sorted(dist.items())]
    assert sum(dist.values())==math.comb(24,8)
    return dict(total=sum(dist.values()),histogram=table,at_most_four=len(minima),examples=minima[:6])
if __name__=='__main__':save('controls.json',controls())
