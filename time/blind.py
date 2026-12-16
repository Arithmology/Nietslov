"""Decode using only anonymous sets of positions. No metric, central slot or order is passed."""
from collections import Counter,defaultdict
from itertools import combinations
def mask(s):
    return sum(1<<j for j in s)
def smallest(events):
    # Meet in the middle. An equality between disjoint sums of three
    # sets is a six-way cancellation. Smaller ones are ruled out directly.
    codes={i:mask(v)for i,v in events.items()}
    distinct=set(codes.values())
    assert len(distinct)==len(events) and 0 not in distinct
    pairs={codes[i]^codes[j] for i,j in combinations(codes,2)}
    assert len(pairs)==len(events)*(len(events)-1)//2 and not pairs&distinct
    triples={};found=set();collisions=0
    for i,j,k in combinations(codes,3):
        part=codes[i]^codes[j]^codes[k]
        assert part not in pairs and part not in distinct and part
        if part in triples:
            other=triples[part]
            for t in other:
                full=frozenset(t+(i,j,k))
                assert len(full)==6
                found.add(full);collisions+=1
            other.append((i,j,k))
        else:
            triples[part]=[(i,j,k)]
    assert collisions==10*len(found)
    return found
def local(events):
    # A faster independent search after establishing the common position
    # theorem. A common cell is tried at every possible site.
    incidence=defaultdict(list)
    for k,S in events.items():
        for x in S:incidence[x].append(k)
    codes={i:mask(v)for i,v in events.items()}
    found=set()
    for pos,ids in incidence.items():
        triples=defaultdict(list)
        for i,j,k in combinations(ids,3):
            block=codes[i]^codes[j]^codes[k]
            for other in triples[block]:
                joint=frozenset(other+(i,j,k))
                if len(joint)==6:found.add(joint)
            triples[block].append((i,j,k))
    return found
def relate(blocks):
    # Count reuse with another member of this very same cancellation.
    reuse=Counter(frozenset(p) for b in blocks for p in combinations(b,2))
    results={}
    for b in blocks:
        degree={i:sum(reuse[frozenset((i,j))]>1 for j in b if i!=j)for i in b}
        quiet={i for i in b if degree[i]==0}
        hub={i for i in b if degree[i]==4}
        results[b]=(quiet,hub,degree)
    return results
def decode(events,blocks):
    edges={};unresolved=[]
    for b,(quiet,hub,degree)in relate(blocks).items():
        if len(quiet)!=1:
            unresolved.append(b);continue
        point,=frozenset.intersection(*(events[i]for i in b))
        target,=quiet
        edges[target]=(b-{target},next(iter(hub)) if len(hub)==1 else None,point)
    return edges,unresolved
