"""Recheck the four-state classification with local receiver histories."""
from lib import *
from access import repeated,conflict
from unclocked import graph,witness,reach,op,algebra
from itertools import permutations,product,combinations

def canonical(T):
    # List old state names in their new order, then remap every output.
    return min(''.join(str(p.index(T[s][x]))for s in p for x in p)
               for p in permutations(range(len(T))))

def shortest(T):
    S=range(len(T))
    # With X held fixed at x, the partner may take any number of steps.
    partners={}
    for x,s in product(S,repeat=2):
        orbit=set();y=s
        while y not in orbit:orbit.add(y);y=T[x][y]
        partners[x,s]=orbit
    shortest=None
    for a,b in combinations(S,2):
        queue=[(a,b,s,1)for s in S];done=set()
        for x,u,s,n in queue:
            if shortest is not None and n>=shortest:break
            if (x,u,s)in done:continue
            done.add((x,u,s))
            x,u=T[s][x],T[s][u]
            if (x==a)!=(u==b):shortest=n;break
            queue.extend((x,u,y,n+1)for y in partners[x,s]&partners[u,s])
    return shortest

def accessible_probe(T,components):
    # The partner states may be immediately aliased yet reside in disjoint
    # pair components. Compare XYX and YXX only within one component.
    n=len(T)
    for a,b in combinations(range(n),2):
        if T[a]!=T[b]:continue
        for p in range(n):
            if n*p+b not in components[n*p+a]:continue
            def first(y):
                x=T[y][p];z=T[x][y]
                return T[z][x]
            def control(y):
                z=T[p][y]
                return T[z][T[z][p]]
            if T[first(a)]!=T[first(b)] and control(a)==control(b):return True
    return False

def main():
    S=range(4)
    # Test all 256 individual maps, with no permutation restriction.
    maps=[m for m in product(S,repeat=4)if repeated(m)]
    assert len(maps)==10
    failures=collections.Counter();classes=collections.Counter()
    all_failures=collections.Counter();totals=collections.Counter();examples={}
    for T in product(maps,repeat=4):
        g=graph(T)
        components=[reach(g,i)for i in range(16)]
        full=all(len(c)==16 for c in components)
        d=shortest(T)
        assert bool(d)==bool(conflict(T))
        if d:
            all_failures[d]+=1
            if full:failures[d]+=1
            continue
        totals['consistent']+=1
        possible=bool(witness(T));available=accessible_probe(T,components)
        if possible:totals['probe']+=1
        if available:
            assert possible
            totals['same_component']+=1
            if all(op(u,v)==op(v,u)for u,v in combinations(T,2)):
                totals['same_commuting']+=1
                if len(reach(list(zip(*T)),0))==4 and algebra(T)['cyclic']:
                    totals['same_cyclic']+=1
        if possible and not full:examples.setdefault('reachable'if available else 'separate',dict(T=T,components=sorted({tuple(sorted(c))for c in components})))
        if not full:continue
        assert possible==available
        classes[canonical(T),len(set(T)),possible]+=1
    assert len({k[0]for k in classes})==len(classes)
    counts=get('access.json')['survey'][-1]['counts']
    assert sum(classes.values())==counts['consistent']
    assert sum(failures.values())+sum(classes.values())==counts['strong']
    assert sum(v for (_,_,probe),v in classes.items()if probe)==counts['consistent_probe']
    print('Shortest failure by received word length',failures,'classes',len(classes))
    print('No access filter',all_failures,totals)
    save('crosscheck.json',dict(shortest_failure=failures,unrestricted=dict(shortest_failure=all_failures,counts=totals,examples=examples),classes=[
         dict(table=k,signals=b,probe=c,labels=v) for (k,b,c),v in sorted(classes.items())]))
if __name__=='__main__':main()
