"""Blind both record order and token names, then align the resulting subspaces by exact span."""
from clauses import *
from random import Random

def verify(R,r,m,d,rng):
    order=rng.sample(range(len(R)),len(R))
    newnames=dict(zip(sorted(set().union(*R)),rng.sample(range(100,999),len(set().union(*R)))))
    scrambled=[frozenset(newnames[x]for x in R[i])for i in order]
    model=build(scrambled,bool(m['hidden']))
    assert model['group']==m['group']
    alignment={}
    for k,b in model['extra'].items():
        E=matrix(b['columns'])[[order.index(i)for i in range(len(R))],:]
        key,=[name for name,a in m['extra'].items()if not (matrix(a['columns']).T*E).is_zero_matrix]
        assert E.row_join(matrix(m['extra'][key]['columns'])).rank()==E.cols==m['extra'][key]['dim']
        alignment[k]=key
    fit=requirements(model,sorted(order.index(i)for i in r['working']))
    for s,observed in fit['table'].items():
        original=d['table'][''.join(sorted(alignment[k]for k in s))]
        assert original['dim']==observed['dim'] and original['errors']==sorted(order[i]for i in observed['errors'])
    return dict(order=order,tokens=newnames,alignment=alignment,spaces=len(fit['table']))
if __name__=='__main__':
    rng=Random(20261216)
    save('rename.json',[[verify(R,r,m,d,rng)for R,r,m,d in zip(inputs(),get('records.json'),ms,ds)]
                      for ms,ds in zip(get('families.json'),get('clauses.json'))])
