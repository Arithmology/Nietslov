"""Remove the hand-picked division into two components. Exhaust every nontrivial cut."""
from contexts import *

def physical_table(which,seed):
    alph,f,pack,inv=fixture(which)
    rng=random.Random(seed)
    perm=rng.sample(range(4),4)
    code=[[f'w{x:06x}' for x in rng.sample(range(1<<24),7)] for i in perm]
    def anonymize(state):
        z=inv[0][state[0]]+inv[1][state[1]]
        return tuple(sorted(code)[perm[i]][z[perm[i]]] for i in range(4))
    table={anonymize(x):anonymize(f(x)) for x in itertools.product(*alph)}
    return dict(sorted(table.items())),perm,code

def split(table,S):
    other=[i for i in range(len(next(iter(table)))) if i not in S]
    def parts(x):return tuple(x[i] for i in S),tuple(x[i] for i in other)
    rows={}
    for x,y in table.items():
        a,b=parts(x)
        rows.setdefault(a,{})[b]=parts(y)
    states=sorted(rows);outside=sorted(next(iter(rows.values())))
    assert len(table)==len(states)*len(outside)
    P=dict.fromkeys(states,0)
    rounds=[1]
    while True:
        d={}
        def key(a):
            return P[a],tuple((b,P[y]) for y,b in (rows[a][z] for z in outside))
        Q={a:d.setdefault(key(a),len(d)) for a in states}
        if P==Q:break
        P=Q;rounds.append(len(d))
    # Deploy the new table at this cut, proving that it tracks the other side exactly.
    reduced={}
    for x,y in table.items():
        a,b=parts(x);c,e=parts(y)
        assert reduced.setdefault((P[a],b),(P[c],e))==(P[c],e)
    return dict(sites=list(S),classes=len(set(P.values())),states=len(states),rounds=rounds,
                deployed_rows=len(reduced)),P

def scan(table):
    indices=range(len(next(iter(table))))
    results=[];candidates=[]
    for k in range(1,len(indices)):
        for S in itertools.combinations(indices,k):
            report,partition=split(table,S)
            results.append(report)
            if (1<report['classes']<report['states'] and
                all(x['classes']==x['states'] for x in results if set(x['sites'])<set(S))):
                candidates.append([S,partition])
    return results,candidates

if __name__=='__main__':
    all_runs=[]
    for which in range(4):
        for seed in range(362,366):
            table,perm,code=physical_table(which,seed)
            rows,choices=scan(table)
            # Look up the hidden meaning only after candidate cuts have been generated.
            found=[]
            for S,partition in choices:
                old=[perm[i] for i in S]
                classes=sorted([sorted([tuple(sorted(code)[j].index(t[i]) for i,j in enumerate(old)) for t,v in partition.items() if v==c]) for c in set(partition.values())])
                found.append(dict(original=old,classes=classes))
            if seed==362:print(which,[(sorted(perm[i] for i in u['sites']),u['classes']) for u in rows],[(s['original'],len(s['classes'])) for s in found])
            all_runs.append(dict(case=which,seed=seed,position_permutation=perm,splits=rows,candidates=found))
    save('boundary.json',all_runs)
