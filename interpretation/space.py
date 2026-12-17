"""Nonnegative additive observations with no named coordinates."""
from itertools import product,combinations
from math import lcm,gcd
from sympy import Matrix
from nietslov import nullspace,supports

def primitive(v):
    scale=lcm(*(int(x.q) for x in v))
    row=[int(x*scale) for x in v]
    d=gcd(*row)
    return tuple(x//d for x in row)

def cone(observed):
    n=len(set().union(*observed))
    assert set().union(*observed)==set(range(n))
    A=Matrix([[int(j in s) for j in range(n)] for s in observed])
    D=A[1:,:]-Matrix.ones(A.rows-1,1)*A[0,:]
    kernel=nullspace(D.tolist())
    pivots=kernel['pivots']
    checked=kernel['free']
    basis=[primitive(Matrix(v)) for v in kernel['basis']]
    assert len(checked)==len(basis) and basis
    # Start with the free coordinates nonnegative. Then impose nonnegativity
    # on one more coordinate at a time, keeping the extreme directions only.
    rays=basis[:]
    while pivots:
        j=min(pivots,key=lambda i:sum(v[i]<0 for v in rays)*sum(v[i]>0 for v in rays))
        pivots.remove(j);checked.append(j)
        good=[v for v in rays if v[j]>=0]
        for a,b in product([v for v in rays if v[j]>0],[v for v in rays if v[j]<0]):
            c=[a[j]*y-b[j]*x for x,y in zip(a,b)]
            d=gcd(*c);good.append(tuple(t//d for t in c))
        candidates={sum(1<<i for i in checked if v[i]):v for v in good}
        keep=[]
        for s in sorted(candidates,key=int.bit_count):
            if not any(t&s==t for t in keep):keep.append(s)
        rays=[candidates[s] for s in keep]
    laws=[]
    for r in sorted(rays):
        k,={sum(r[j] for j in s) for s in observed}
        support=[i for i,w in enumerate(r) if w]
        assert min(r)>=0 and k>0 and D[:,support].rank()==len(support)-1
        laws.append(dict(total=k,weights=r))
    return len(basis),laws
def binary(rows,N):
    coefficients,totals=zip(*rows)
    assert all(len(row)==N for row in coefficients)
    return list(map(frozenset,supports(coefficients,totals)))

def derive(S):
    dim,laws=cone(S)
    n=len(laws[0]['weights'])
    candidates=binary([(r['weights'],r['total']) for r in laws],n)
    assert set(S)<=set(candidates)
    # Exact-one questions are selected only after the cone is recovered.
    units=[a['weights'] for a in laws if a['total']==1]
    questions=[tuple(i for i,x in enumerate(v) if x) for v in units]
    systems=binary([([q[i] for q in units],1) for i in range(n)],len(units)) if units else []
    return dict(dim=dim,laws=laws,questions=questions,systems=[sorted(t)for t in systems]),candidates
