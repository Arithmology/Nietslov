"""Enumerate four edge-disjoint triangles without assigning input or output roles."""
from lib import *
from itertools import combinations,permutations,product
from collections import Counter
def classify(T):
    degree=Counter(x for t in T for x in t)
    unique=[sum(degree[x]==1 for x in t)for t in T]
    return len(degree),tuple(sorted(unique))

def canonical(T):
    vertices=sorted(set().union(*T))
    return min(tuple(sorted(sum((x in t)<<i for i,t in enumerate(q))for x in vertices))for q in permutations(T))

def enumerate_sets():
    tris=list(combinations(range(8),3))
    pairs=list(combinations(range(8),2))
    E=[sum(1<<pairs.index(p)for p in combinations(t,2))for t in tris]
    summary=Counter();examples={}
    for a,b,c,d in combinations(range(len(tris)),4):
        if E[a]&E[b] or (E[a]|E[b])&E[c] or (E[a]|E[b]|E[c])&E[d]:continue
        T=[tris[j]for j in (a,b,c,d)]
        n,profile=classify(T)
        if max(max(t)for t in T)!=n-1:continue # retain the first n names
        key=n,profile
        summary[key]+=1
        examples.setdefault(key,T)
    return [dict(n=n,private=prof,packings=count,
                 mixed=all(p<=1 for p in prof),local=sum(p>0 for p in prof),
                 example=examples[n,prof],form=canonical(examples[n,prof]))
            for (n,prof),count in sorted(summary.items())]

def main():
    report=enumerate_sets()
    for r in report:print(r['n'],r['private'],r['packings'],r['mixed'],r['local'],r['example'])
    save('packing.json',report)
if __name__=='__main__':main()
