"""Supply the unobserved table entries, then emit a device with opaque states."""
from lib import get,save
from itertools import product
from collections import Counter
from random import Random

def make():
    row=get('census.json')['grid'][0];g=row['shift']
    H=list(map(tuple,row['half']));C=H+[p[::-1]for p in H];core=set(C)
    N=range(7);effects=sorted(set(g))
    # Preserve the recurrent transitions. Give sources with the same recovered
    # displacement the same action everywhere, including away from the orbit.
    needed={(x,g[y]):C[(t+1)%18][0] for t,(x,y) in enumerate(C)}
    assert len(needed)==15 and all(needed[x,g[y]]==x+g[y] for x,y in C)
    rng=Random(1)
    histogram=Counter();best=100;chosen=None
    for sample in range(5000):
        f=dict(needed)
        for x in N:
            available=sorted(set(N)-{f[x,s]for s in effects if (x,s) in f})
            rng.shuffle(available)
            for s in effects:
                if (x,s)not in f:f[x,s]=available.pop()
        assert all(len({f[x,s]for s in effects})==4 for x in N)
        T={}
        for start in product(N,repeat=2):
            a=start;seen=set()
            while a not in core and a not in seen:
                seen.add(a);i,j=a;a=f[i,g[j]],f[j,g[i]]
            T[start]=len(seen) if a in core else -1
        num=sum(v>=0 for v in T.values());histogram[num]+=1
        if num==42 and max(T.values())<best:
            best=max(T.values());chosen=sample,f
    sample,f=chosen
    names='FDACGBE'
    table={names[i]:{names[j]:names[f[i,g[j]]] for j in N}for i in N}
    raw={x:{y:table[x][y]for y in sorted(names)}for x in sorted(names)}
    save('device.json',raw)
    save('construction.json',dict(seed=1,selected=sample,recovery=best,by_basin=histogram,
            names=names,fixed_entries=len(needed),free_entries=len(N)*len(effects)-len(needed)))
    print(sample,best,histogram)
if __name__=='__main__':make()
