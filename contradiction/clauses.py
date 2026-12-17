"""A broken identity forbids exactly the extensions that still annihilate it."""
from families import *
from lib import get,save
from itertools import chain
from nietslov import factor,supports

def subsets(names):
    for k in range(len(names)+1):
        for s in combinations(names,k): yield ''.join(s)
def minimal(items):
    return [s for s in sorted(set(items),key=lambda q:(len(q),q)) if not any(set(x)<set(s)for x in items)]
def models(names,clauses):
    if not clauses:return list(subsets(names))
    keys=list(names)
    rows=[[int(k in c) for k in keys] for c in clauses]
    hits=supports(rows,[1]*len(rows),list(map(sum,rows)))
    return sorted((''.join(keys[i] for i in t) for t in hits),key=lambda s:(len(s),s))
def project(M,good):
    return factor(M[good,:].tolist(),queries=M.tolist())
def spans(M,good):
    return [i for i,weights in enumerate(project(M,good)['queries']) if weights is not None]
def requirements(model,good):
    H=base_matrix(model)
    extra=model['extra']
    bad=sorted(set(range(H.rows))-set(good))
    # w is supported on the working rows plus the particular failure t.
    # Work simultaneously on all such t by solving on good rows once per support.
    by_case={t:{}for t in bad}
    for allowed in subsets(extra):
        pending=[t for t in bad if not any(set(k)<=set(allowed)for k in by_case[t])]
        if not pending:continue
        M=space(model,set(extra)-set(allowed))
        model_fit=project(M,good)
        ids=[good[i] for i in model_fit['ports']]
        for t in pending:
            weights=model_fit['queries'][t]
            if weights is None:continue
            w=zeros(1,H.rows)
            w[0,t]=1
            for i,v in zip(ids,weights):w[0,i]=-v
            assert (w*M).is_zero_matrix
            assert all(not (w*matrix(extra[k]['columns'])).is_zero_matrix for k in allowed)
            by_case[t][allowed]=primitive(w)
    clauses=minimal([k for v in by_case.values()for k in v])
    successes=models(extra,clauses)
    must=''.join(sorted(set.intersection(*map(set,successes))))
    table={}
    for s in subsets(extra):
        actual=spans(space(model,s),good)
        errors=[t for t in bad if t in actual]
        assert errors==[t for t in bad if s not in models(extra,by_case[t])]
        table[s]=dict(dim=space(model,s).cols,errors=errors)
    # Minimum number of local negative examples sufficient to force all clauses.
    for n in range(1,len(bad)+1):
        sets=[ts for ts in combinations(bad,n)if minimal([c for t in ts for c in by_case[t]])==clauses]
        if sets:break
    print('clauses',clauses,'common',must,'smallest',minimal(successes),'cover',n,len(sets),sets[:1])
    print('individual',Counter(tuple(v.keys())for v in by_case.values()))
    return dict(witnesses=by_case,clauses=clauses,mandatory=must,minimal=minimal(successes),table=table,
                smallest_covers=sets)

def audit(rows,model,good,d):
    # Only now bring back the previous pair language and compare it with the result.
    pair=old(rows,2)
    extra=model['extra']
    families=''.join(k for k,b in extra.items()if not (matrix(b['columns']).T*pair).is_zero_matrix)
    M=space(model,families)
    assert M.cols==M.row_join(pair).rank()==pair.rank()
    # With no requirement of reusable syntax two one-column patches suffice separately.
    base=base_matrix(model)
    f=Matrix([int(i not in good)for i in range(base.rows)])
    g=f.copy()
    g[next(iter(d['witnesses']))]=2
    assert base.row_join(f).row_join(g).rank()==base.cols+2
    for v in [f,g]:assert spans(base.row_join(v),good)==good
    return dict(pairs=families,remaining=d['table'][families]['errors'],independent_patches=columns(f.row_join(g)))
if __name__=='__main__':
    cases=[]
    for group in get('families.json'):
        results=[]
        for m,R,r in zip(group,inputs(),get('records.json')):
            good=r['working']
            d=requirements(m,good)
            d['audit']=audit(R,m,good,d)
            print('pairs',d['audit']['pairs'],d['audit']['remaining'])
            results.append(d)
        cases.append(results)
    save('clauses.json',cases)
