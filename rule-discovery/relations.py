"""One generic search performed repeatedly on relations of any positive arity.
A candidate is an arbitrary function on the observed symbols and a nonempty
choice of positions. Keep functions for which each rewritten fact is a fact.
A column that names functions bijectively allows all of them to become new data.
"""
from kernel import load,save,run,itertools

def input_facts(graph):
    # All the edges for each button. Discard button labels, keeping relations separate.
    return tuple(frozenset(enumerate(t)) for t in zip(*graph['next']))

def maps_for(facts,mask,domain):
    # Backtracking over every possible total map. Reject a partial map only when
    # every name in the edited part of a row is bound and the row violates inclusion.
    by_last=[[] for i in domain]
    for rel in facts:
        for row in sorted(rel):
            needed=[item for item,edit in zip(row,mask) if edit]
            by_last[max(needed)].append((rel,row))
    def visit(h):
        if len(h)==len(domain):
            yield h
            return
        for y in domain:
            g=h+(y,)
            if all(tuple(g[x] if edit else x for x,edit in zip(row,mask)) in rel
                   for rel,row in by_last[len(h)]):
                yield from visit(g)
    return list(visit(()))

def lift(facts,domain):
    # No special treatment of the first column, last column, or any particular symbol.
    arity=len(next(iter(facts[0])))
    for mask in itertools.product((0,1),repeat=arity):
        if not any(mask):continue
        family=maps_for(facts,mask,domain)
        keys=[i for i in domain if sorted(h[i] for h in family)==list(domain)]
        choices=[]
        for key in keys:
            family_by_name=sorted(family,key=lambda h:h[key])
            choices.append(dict(key=key,rows=family_by_name))
        yield dict(mask=mask,maps=family,choices=choices)

def as_facts(t):
    return (frozenset((i,j,y) for i,row in enumerate(t) for j,y in enumerate(row)),)

def grow(graph,limit):
    domain=range(len(graph['out']))
    current=input_facts(graph)
    history=[]
    # Record every possible name. For the next iteration use the first fresh table
    # under search order. Stop at a repeat or the depth budget.
    used=[]
    for step in range(limit):
        alternatives=list(lift(current,domain))
        available=[]
        for family in alternatives:
            for choice in family['choices']:
                t=choice['rows']
                if t not in used and t not in available:available.append(t)
        if not available:
            history.append(dict(search=alternatives,fresh=0,chosen=None))
            break
        chosen=available[0]
        history.append(dict(search=alternatives,fresh=len(available),chosen=chosen))
        used.append(chosen)
        current=as_facts(chosen)
    return history

if __name__=='__main__':
    report={}
    for tag in 'AB':
        model=load(tag+'.json')['learned']['model']
        history=grow(model,3)
        report[tag]=history
        for i,step in enumerate(history):
            print(tag,i,step['fresh'],[(f['mask'],len(f['maps']),[c['key'] for c in f['choices']]) for f in step['search']])
    save('relations.json',report)
