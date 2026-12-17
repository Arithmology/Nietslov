"""Independent audit of fixed network spaces and the exact trajectory lower bound."""
from lib import get,save
from number import Field,prime
from codec import pack,read,advance
from fractions import Fraction as Q
from itertools import combinations,combinations_with_replacement
from collections import Counter
import sympy as sp

def cast(v):
    x=Q(v)
    return x.numerator*pow(x.denominator,-1,prime)%prime
def reduction(P):return [[cast(v) for v in row]for row in P]
def flip(g,pair):return sorted(set(map(tuple,g))^{tuple(pair)})
def extra(P,edges):
    # Independent coefficient-level calculation for the offline bound only.
    n,r=len(P),len(P[0])
    S=[[0]*r for _ in P]
    for i,j in edges:
        for k in range(r):
            S[i][k]+=P[j][k]
            S[j][k]+=P[i][k]
    B=[[Q(1)]+list(u)for u in P]
    for i,j in combinations_with_replacement(range(r),2):
        for v,(u,w)in enumerate(zip(P,S)):
            B[v].append(u[i]*w[j]+(u[j]*w[i]if i!=j else 0))
    return B
def envelope(P,edges):
    # Least invariant linear envelope containing the incoming columns.
    while True:
        J,M,_=pack(extra(P,edges),0)
        if len(J)==len(P[0]):return P
        P=M
def frozen(g):
    return [[Q(v)for v in row]for row in g['decoder']]
def runs(g,horizon=4):
    F=Field()
    x=F.zero()
    hist=[]
    for _ in range(horizon):
        x=F.step(g['edges'],x)
        hist.append(len(pack(x)[0]))
    return x,hist
def shadow(X,ports,P):
    return [[sum(a*b for a,b in zip(w,v))%prime for v in zip(*(X[i]for i in ports))]for w in P]
def stationary(g):
    F=Field()
    x,h=runs(g)
    P=frozen(g)
    assert envelope(P,g['edges'])==P
    J,M,Z=pack(x)
    assert J==g['ports'] and M==reduction(P) and read(F,(J,M,Z))==x
    return dict(id=g['id'],ranks=h)
def edits(g,x):
    F=Field()
    for pair in combinations(range(6),2):
        edges=flip(g['edges'],pair)
        P=frozen(g)
        upper=envelope(P,edges)
        old=reduction(P)
        upperDim=len(upper[0])
        U=reduction(upper)
        J=pack(U)[0]
        history=[];violation=[]
        y=x
        state=pack(x)
        for k in range(1,6):
            y=F.step(edges,y)
            state=advance(F,state,edges)
            assert y==read(F,state)
            assert shadow(y,J,U)==y
            history.append(len(state[0]))
            violation.append(y!=shadow(y,g['ports'],old))
            if history[-1]==upperDim:assert state[1]==U
        yield dict(id=g['id'],edge=list(pair),before=len(P[0]),bound=upperDim,
                   ranks=history,off=violation,first=next((i+1 for i,r in enumerate(history) if r==upperDim),None))
def main():
    G=get('networks.json')
    ss=[stationary(g)for g in G]
    print('stationary',len(ss),Counter(s['ranks'][-1] for s in ss),flush=True)
    save('stationary.json',ss)
    rows=[s for g in G for s in edits(g,runs(g)[0])]
    print('edits',len(rows),Counter((s['first'],s['off'][0])for s in rows))
    print('nonmonotone',sum(s['ranks']!=sorted(s['ranks'])for s in rows))
    print('example',next((s for s in rows if s['first']==None),None))
    save('switches.json',rows)
if __name__=='__main__':main()
