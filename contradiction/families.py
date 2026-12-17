"""Recover every rename-invariant linear space from unlabeled incidence alone."""
from lib import get,save
from itertools import product,combinations
from collections import Counter
from sympy import Matrix,eye,zeros
from math import gcd,lcm

def permutations_of_rows(rows):
    tokens=sorted(set().union(*rows))
    index={s:i for i,s in enumerate(rows)}
    assert len(index)==len(rows)
    table={(i,j):sum(i in r and j in r for r in rows)for i in tokens for j in tokens}
    tokens.sort(key=lambda i:-table[i,i])
    def extend(d):
        if len(d)==len(tokens):
            p=[index.get(frozenset(d[i]for i in r))for r in rows]
            if None not in p:yield tuple(p)
            return
        i=tokens[len(d)]
        for j in tokens:
            if j in d.values() or table[i,i]!=table[j,j]:continue
            if all(table[i,a]==table[j,b]for a,b in d.items()):
                yield from extend(d|{i:j})
    return sorted(set(extend({})))

def commutant(G,n):
    remaining=set(product(range(n),repeat=2))
    As=[]
    while remaining:
        i,j=min(remaining)
        orbit={(p[i],p[j])for p in G}
        A=zeros(n)
        for a,b in orbit:A[a,b]=1
        assert A==A.T,'general noncommutative case needs a different decomposition'
        As.append(A)
        remaining-=orbit
    return As

def blocks(As):
    # Decompose the entire commuting algebra, independent of all outcomes.
    parts=[eye(As[0].rows)]
    for A in As:
        new=[]
        for B in parts:
            piv=list(B.T.rref()[1])
            M=B[piv,:].inv()*(A*B)[piv,:]
            for v,m,W in M.eigenvects():
                D=B*Matrix.hstack(*W)
                assert D.cols==m and A*D==v*D
                new.append(D)
        parts=new
        if len(parts)==len(As):break
    assert len(parts)==len(As)
    assert sum(e.cols for e in parts)==As[0].rows
    for e in parts:
        i=next(i for i in range(e.rows)if e[i,0])
        vals=[(a*e)[i,0]/e[i,0] for a in As]
        assert all(v.is_Integer and a*e==v*e for a,v in zip(As,vals))
        yield e,list(map(int,vals))

def primitive(v):
    scale=lcm(*(int(x.q)for x in v))
    row=[int(x*scale) for x in v]
    d=gcd(*row)
    return [x//d for x in row]
def columns(B):
    return [primitive(v)for v in B.T.tolist()]
def matrix(cols):
    return Matrix(cols).T
def old(rows,order=1):
    available=sorted({s for row in rows for k in range(order+1) for s in combinations(sorted(row),k)})
    return Matrix([[int(set(s)<=row) for s in available]for row in rows])
def build(data,erase):
    rows=[frozenset(s) for s in data]
    freq=Counter(x for row in rows for x in row)
    hidden={x for x,n in freq.items() if n==max(freq.values())}if erase else set()
    original=rows
    rows=[s-hidden for s in rows]
    single=old(rows)
    assert single.rank()==single.row_join(old(original)).rank()
    G=permutations_of_rows(rows)
    As=commutant(G,len(rows))
    eig=list(blocks(As))
    inside=[(E,v) for E,v in eig if (E.T*single).is_zero_matrix is False]
    outside=sorted([(E,v)for E,v in eig if (E.T*single).is_zero_matrix],key=lambda t:(-t[0].cols,t[1]))
    assert sum(B.cols for B,_ in inside)==single.rank()
    names='ABCDEFGHIJKLMNOPQRSTUVWXYZ'
    def pack(E,v):return dict(dim=E.cols,signature=v,columns=columns(E))
    result=dict(hidden=sorted(hidden),group=len(G),orbits=[list(map(int,A))for A in As],
                initial=[pack(*ev)for ev in inside],
                extra={names[i]:pack(*ev)for i,ev in enumerate(outside)})
    print('group',len(G),'old',single.rank(),'extra',[(k,v['dim'])for k,v in result['extra'].items()],flush=True)
    return result

def inputs():
    return [[frozenset(s)for s in d['records']]for d in get('records.json')]
def base_matrix(model):
    return matrix([c for b in model['initial']for c in b['columns']])
def space(model,names):
    return Matrix.hstack(base_matrix(model),*(matrix(model['extra'][k]['columns'])for k in sorted(names)))
if __name__=='__main__':
    save('families.json',[[build(R,erase)for R in inputs()]for erase in [False,True]])
