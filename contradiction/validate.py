"""Score frozen laws by the original simulated machine and verify erasures and controls."""
from clauses import *
from random import Random
from functools import lru_cache

# Reproduce the apparatus of interpretation/worlds.py, using its audit key only for scoring.
@lru_cache(None)
def isolated(m):
    end={m[m[m[x]]] for x in range(4)}
    return len(end)==1 and {m[x] for x in end}==end
def oracle():
    rng=Random(1020261216)
    order=rng.sample(range(8),8)
    codes=[rng.sample(range(4),4)for _ in range(8)]
    key=get('key.json')
    neighbors=((1,2,2,0),(0,0,3,0))
    def test(bag):
        r=[None]*8
        for atom in bag:
            i,x=key[atom]
            assert r[order[i]] is None
            r[order[i]]=codes[i].index(x)
        assert None not in r
        a,b=tuple(r[:4]),tuple(r[4:])
        if not (isolated(a)and isolated(b)):return False
        return not any((a,b)[z//2][x]==x and neighbors[x//2][y]==y and neighbors[y//2][z]==z
                       for x,y,z in product(range(4),repeat=3))
    return test

def transfer(source,model,good):
    return {s:spans(space(model,s),good)for s in source['minimal']}
def coarsen(m,n):
    out={}
    for k,b in n['extra'].items():
        E=matrix(b['columns'])
        keys=''.join(j for j,a in m['extra'].items()if not (matrix(a['columns']).T*E).is_zero_matrix)
        T=Matrix.hstack(*(matrix(m['extra'][j]['columns'])for j in keys))
        assert T.cols==E.cols==T.row_join(E).rank()
        out[k]=keys
    return out

def main():
    data=get('records.json')
    rows=inputs()
    cases,erased=get('clauses.json')
    normal,hidden=get('families.json')
    merging=[coarsen(m,n)for m,n in zip(normal,hidden)]
    # Only one side's negative labels select the families for its partner.
    # The partner still uses all 32 working records to fit its own equalities.
    transfer_sets=[transfer(cases[1-i],normal[i],data[i]['working'])for i in [0,1]]
    assert all([b['signature'] for b in a['extra'].values()]==[b['signature'] for b in normal[0]['extra'].values()]for a in normal)
    full=[list(range(len(R))) for R in rows]
    predictions={s+t:set(product(transfer_sets[0][s],transfer_sets[1][t]))
                 for s in transfer_sets[0]for t in transfer_sets[1]}
    for label,rule in [('single',lambda c:''),('pair',lambda c:c['audit']['pairs']),('mandatory',lambda c:c['mandatory'])]:
        predictions[label]=set(product(*(spans(space(m,rule(d)),r['working']) for m,d,r in zip(normal,cases,data))))
    predictions['hidden']=set(product(*(spans(space(m,d['mandatory']),r['working'])for m,d,r in zip(hidden,erased,data))))
    # The full binary scoring oracle is accessed only here.
    sim=oracle()
    truth={(i,j)for i,j in product(*full)if sim(rows[0][i]|rows[1][j])}
    scores={name:dict(admitted=len(vals),misses=len(truth-vals),extras=len(vals-truth))for name,vals in predictions.items()}
    for name,q in scores.items():
        assert q['misses']==0 and (q['extras']==0 or name in ('single','pair','mandatory'))
    assert len(truth)==1024
    assert [scores[k]['admitted']for k in ('single','pair','mandatory')]==[2916,1296,1296]
    print('mergers',merging,'scores',scores)
    save('validation.json',dict(mergers=merging,candidates=len(set(product(*full))),working=len(truth),scores=scores))
if __name__=='__main__':main()
