"""Start with a causal pattern and arbitrary transitions, without coordinates."""
from itertools import product, permutations, combinations
import numpy as np
from collections import Counter
from nietslov import nullspace
from census import inspect,code
from lib import save,get
# x,q,r are the common receiver states. a,b are the two initial partner
# states and c,d are the two states reached after the receiver changes.
U=[(0,3),(1,3),(2,5)]
V=[(0,4),(1,4),(2,6)]
free=sorted(set(combinations(range(7),2))-set(U+V))
def all_cycles():
    t=np.array([[(i,j)if b==0 else (j,i)for (i,j),b in zip(p,r)]for p in permutations(free,3)for r in product([0,1],repeat=3)])
    for j,swap in product(range(3,7),range(2)):
        h=np.empty((len(t),9,2),dtype=np.int16);h[:,:3]=U
        h[:,j:j+3]=V if not swap else [p[::-1]for p in V]
        h[:,[x for x in range(3,9)if not j<=x<j+3]]=t
        yield np.concatenate([h,h[:,:,::-1]],axis=1),j+9*swap

def matrix(C):
    n=len(C);D=np.zeros((n,18,14),dtype=np.int64)
    i=np.arange(n)[:,None];j=np.arange(18)[None,:]
    D[i,j,C[:,:,0]]-=1;D[i,j,np.roll(C[:,:,0],-1,axis=1)]+=1;D[i,j,C[:,:,1]+7]-=1
    return D
def deficient(D):
    # Rank 13 over one finite field proves rank 13 over the rationals
    # because the constant assignment bounds the rank from above.
    p=1009;M=D[:,:,1:].copy()%p;ids=np.arange(len(D));lost=[]
    inv=np.array([pow(k,p-2,p)for k in range(p)])
    for k in range(13):
        can=(M[:,k:,k]!=0).any(axis=1)
        lost.extend(ids[~can]);M=M[can];ids=ids[can]
        rows=np.arange(len(M));piv=k+np.argmax(M[:,k:,k]!=0,axis=1)
        M[rows,k],M[rows,piv]=M[rows,piv].copy(),M[rows,k].copy()
        factor=inv[M[:,k,k]]
        norm=(M[:,k,k:]*factor[:,None])%p
        M[:,k+1:,k:]=(M[:,k+1:,k:]-M[:,k+1:,k,None]*norm[:,None,:])%p
    return sorted(map(int,lost))

def main():
    stats=Counter();examples=[];near=[]
    for C,b in all_cycles():
        stats.update(total=len(C))
        C=C[C[:,3,0]!=C[:,(b+3)%18,0]];stats.update(separated=len(C))
        # Equal responses to one partner from two different states would
        # force those two numerical coordinates to be equal.
        valid=np.ones(len(C),dtype=bool)
        for i,j in combinations(range(18),2):
            valid&=~((C[:,i,1]==C[:,j,1])&(C[:,(i+1)%18,0]==C[:,(j+1)%18,0]))
        C=C[valid];stats.update(no_collapse=len(C))
        D=matrix(C)
        for k in deficient(D):
            c=C[k].tolist();N=nullspace(D[k].tolist())['basis']
            if len(N)==1:continue
            stats.update(nonconstant=1)
            distinct=len({tuple(v[i]for v in N)for i in range(7)})==7
            near.append(dict(half=c[:9],injective=distinct))
            if distinct:examples.append(inspect(c[:9]))
    assert len(examples)==2
    assert {e['word'] for e in examples}=={r['word']for r in get('census.json')['grid']}
    save('contacts.json',dict(counts=stats,examples=examples,nonconstant=near))
    print(stats,len(examples))
if __name__=='__main__':main()
