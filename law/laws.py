"""Reconstruct the exchange law from directed currents, without an input table."""
from lib import *
from itertools import combinations as choose, permutations,product
from collections import Counter
from nietslov import supports,binary_span
def triangles(n):
    k={6:4,7:7}[n];V=range(n)
    triples=list(choose(V,3))
    # Select k triples with at most one incidence per edge.
    edges=[[int(x in t and y in t) for t in triples] for x,y in choose(V,2)]
    sets=supports([[1]*len(triples),*edges],[k]+[0]*len(edges),[k]+[1]*len(edges))
    return [tuple(triples[i] for i in chosen) for chosen in sets]

def routes(n,arcs):
    # A passive signal advances through its current vertex on any outgoing
    # link of its own type. If there is one continuation this defines a
    # function. Read off the change of the endpoint left behind.
    moves={};triples=[]
    for c,edges in arcs.items():
        vertices=sorted({x for p in edges for x in p})
        triples.append(tuple(vertices))
        for x,y in edges:
            z,=[v for u,v in edges if u==y]
            assert x!=z and (z,x) in edges
            assert (x,y)not in moves and (y,x)not in moves
            moves[x,y]=z
    # For a directed link x -> y, only the trailing end can advance.
    t=tuple(tuple(moves.get((x,y),x) for y in range(n))for x in range(n))
    changes={};by_edge={}
    for (x,y),z in moves.items():
        assert t[y][x]==y and t[z][y]==z and t[y][z]==x
        key=tuple(sorted((x,z)))
        assert key not in changes
        changes[key]=y
        by_edge[key]=tuple(sorted((x,y,z)))
    assert len(changes)==3*len(arcs)
    return t,tuple(sorted(triples))

def oriented(system,bits):
    return {i:[(u,v),(v,w),(w,u)]for i,(t,b)in enumerate(zip(system,bits))
            for u,v,w in [t if b==0 else t[::-1]]}

def parity(n,system):
    # Test every binary marking. Retain the ones having even parity on
    # every circuit. Independently search all ways to use three as addresses.
    tests=[t for t in product((0,1),repeat=n) if all(sum(t[x]for x in line)%2==0 for line in system)]
    assert len(tests)==1<<(n-len(binary_span(sum(1<<j for j in t) for t in system)))
    coords=[]
    for basis in choose(tests,3):
        h=[4*a+2*b+c for a,b,c in zip(*basis)]
        if len(set(h))==n and min(h)>0:coords.append(h)
    assert len(tests)==8 and len(coords)==28
    h=min(coords)
    assert all(h[x]^h[y]==h[z]for x,y,z in system)
    return h,tests

def reference():
    d=get('prior.json');letters='ABCDUV'
    return tuple(tuple(letters.index(d[x][y])for y in letters)for x in letters)

def renamed(T,p):
    inv=[p.index(i)for i in range(len(p))]
    return tuple(tuple(p[T[x][y]]for y in inv)for x in inv)

def analyze(n):
    systems=triangles(n);assert len(systems)==30
    prior=reference()
    iso={renamed(prior,p):p for p in permutations(range(6))}
    matches=total=0;counts=Counter();examples=[];values=[]
    entry={}
    for s in systems:
        h,tests=parity(n,s)
        # Exact completion under disjointness. No XOR constraint is used here.
        for j,t in enumerate(s):
            rest=set(s)-{t}
            assert [v for v in systems if rest<=set(v)]==[s]
        if n==6:
            missing,=set(range(1,8))-set(h)
            pairs=[(x,y)for x,y in choose(range(6),2)if h[x]^h[y]==missing]
            assert len(pairs)==3
            extension=tuple(sorted(s+tuple((x,y,6)for x,y in pairs)))
            values.append(extension)
        for bits in product((0,1),repeat=len(s)):
            T,check=routes(n,oriented(s,bits));assert check==s
            total+=1;matches+=int(T in iso)
            if n==6:
                # The earlier system's startup needs four distinct input sites,
                # with the first response splitting them two and two.
                ways=0
                for sources in product(*s):
                    if sorted(Counter(sources).values())!=[2,2]:continue
                    y=[next(v for v in t if T[x][v]!=x)for x,t in zip(sources,s)]
                    ways+=int(len(set(y))==4)
                assert bool(ways)==(T in iso)
                counts[ways]+=1
        examples.append(dict(triples=s,coordinates=h))
    if n==6:
        assert len(set(values))==30 and matches==len(iso)
        entry=dict(matches=matches,ways=dict(counts))
    return dict(n=n,systems=examples,oriented=total,entry=entry)

def parse(n,edges):
    arcs=collections.defaultdict(list)
    for (x,y),v in zip(choose(range(n),2),edges,strict=True):
        if v:arcs[abs(v)].append((x,y)if v>0 else(y,x))
    return dict(arcs)

def sample(r):
    n=r['n'];arcs=parse(n,r['first'])
    T,s=routes(n,arcs);h,tests=parity(n,s)
    match=next((p for p in permutations(range(6)) if renamed(reference(),p)==T),None) if n==6 else None
    return dict(n=n,q=r['q'],step=r['data'][0][0],duration=r['data'][0][1],arcs=arcs,table=T,
                triples=s,coordinates=h,parities=tests,prior_relabel=match)

if __name__=='__main__':
    data=[analyze(n)for n in (6,7)]
    assert {v['triples']for v in data[1]['systems']}=={
        tuple(sorted(s['triples']+tuple((i,j,6)for i,j in choose(range(6),2)
                     if (s['coordinates'][i]^s['coordinates'][j])not in s['coordinates'])))
        for s in data[0]['systems']}
    examples=[sample(r)for r in get('trials.json')if r['first']]
    print(data[0]['entry'],[(r['n'],r['q'],r['step'],r['duration'],r['prior_relabel'])for r in examples])
    save('laws.json',dict(census=data,samples=examples))
