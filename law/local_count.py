"""Exact rational stationary distribution of the six-site inventory model."""
from lib import *
from itertools import permutations,combinations,product
from math import perm
from functools import lru_cache
from fractions import Fraction as Q
def bits(x):
    while x:
        b=x&-x;yield b.bit_length()-1;x^=b

def catalogue(n):
    E=list(combinations(range(n),2));P=list(permutations(range(n)))
    ren=[[1<<E.index(tuple(sorted((p[x],p[y]))))for x,y in E]for p in P]
    canon={}
    for mask in range(1<<len(E)):
        if mask in canon:continue
        indexes=list(bits(mask))
        for r in ren:canon[sum(r[x]for x in indexes)]=mask
    classes=collections.Counter(canon.values())
    shapes={};splits={}
    for m in classes:
        edges=[E[i]for i in bits(m)]
        h=collections.Counter()
        for signs in product([-1,1],repeat=len(edges)):
            a=[0]*n
            for (x,y),s in zip(edges,signs):a[x]+=s;a[y]-=s
            if max(map(abs,a))<=1:h[a.count(1)]+=1
        shapes[m]=h
        if not m:continue
        first=m&-m;rest=m^first;u=rest;c=collections.Counter()
        while True:
            c[canon[first|u],canon[rest^u]]+=1
            if not u:break
            u=(u-1)&rest
        splits[m]=c
    return E,classes,shapes,splits

def distribution(graph,q,d):
    # Scale each occupied link by d. A type with e links and j sites at
    # inventory 2 has integer scaled weight d**(e-j).
    E,classes,shapes,splits=graph
    W={m:sum(c*d**(m.bit_count()-j)for j,c in h.items())for m,h in shapes.items()}
    dp={0:[1]};mass=0
    for m,count in classes.items():
        size=m.bit_count()
        if m:
            row=[0]*(size+1)
            for (a,b),c in splits[m].items():
                factor=c*W[a]
                if not factor:continue
                for j,v in enumerate(dp[b]):row[j+1]+=factor*v
            dp[m]=row
        mass+=count*d**(len(E)-size)*sum(perm(q,k)*v for k,v in enumerate(dp[m]))
    return Q(mass,d**len(E))

def main():
    graph=catalogue(6)
    assert len(graph[1])==156
    data=get('counts.json')[3]
    q=256
    z=sum(perm(q,k)*a for m,k,a in data['closed'])
    good=480*perm(q,4);out=[]
    for d in (1,16,64,144,256,576,1024,4096,16384,65536):
        total=distribution(graph,q,d)
        p=good*(1+Q(2*(q-4),d))**3/total
        out.append(dict(q=q,d=d,total=str(total),exact=str(p),intact=float(p),balanced=float(z/total)))
        print(d,float(p),float(z/total),flush=True)
    save('local-counts.json',out)
if __name__=='__main__':main()
