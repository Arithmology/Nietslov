"""One real, autonomous flow with rational unit drive. Formal differentiation is an audit only."""
from audit import *
from math import comb

def derivative_history(edges,n):
    S=[[0]*6];R=[[0]*6]
    for k in range(n):
        X=[int(k==0)-S[k][i]-sum(comb(k,j)*S[j][i]*R[k-j][i] for j in range(k+1))
           for i in range(6)]
        S.append(X)
        v=[0]*6
        for i,j in edges:v[i]+=X[j];v[j]+=X[i]
        R.append(v)
    return S
def history(g):
    D=derivative_history(g['edges'],24)
    J,P,_=pack([list(map(Q,col))for col in zip(*D)],0)
    assert P==frozen(g)
    return dict(id=g['id'],orders=list(sp.Matrix(D).T.rref()[1]))

# Coefficients modulo a small prime prove that a rational Taylor coefficient is nonzero.
# Each multiplication is truncated in T (time on the original wiring).
import numpy as np
p=1009
N=42
def product(x,y):
    return np.convolve(x,y)[:N]%p
def one():
    a=np.zeros(N,dtype=np.int64);a[0]=1
    return a
def initial(g):
    D=derivative_history(g['edges'],N-1)
    import math
    return np.array([[x*pow(math.factorial(k),-1,p)%p for k,x in enumerate(v)]for v in zip(*D)],dtype=np.int64)
def jets(edges,X,m):
    D=[X]
    sums=[]
    for k in range(m):
        S=np.zeros_like(X)
        for i,j in edges:S[i]+=D[k][j];S[j]+=D[k][i]
        sums.append(S%p)
        Y=-D[k]
        if k==0:Y[:,0]+=1
        for j in range(k+1):
            for i in range(6):
                Y[i]-=comb(k,j)*product(D[j][i],sums[k-j][i])
        D.append(Y%p)
    return D
def determinant(M):
    # Subset expansion along successive rows. All entries are truncated series.
    n=len(M)
    terms={0:one()}
    for row in M:
        nxt={}
        for mask,v in terms.items():
            for j in range(n):
                b=1<<j
                if b&mask:continue
                key=b|mask
                sign=(-1)**((mask>>(j+1)).bit_count())
                if key not in nxt:nxt[key]=np.zeros(N,dtype=np.int64)
                nxt[key]+=sign*product(v,row[j])
        terms={k:x%p for k,x in nxt.items()}
    return terms[(1<<n)-1]
def switch(g,X,pair):
    edges=flip(g['edges'],pair)
    U=envelope(frozen(g),edges)
    J=pack(U,0)[0];r=len(J)
    D=jets(edges,X,r-1)
    coeff=determinant([[column[i]for column in D]for i in J])
    loc=np.flatnonzero(coeff)
    assert loc.size
    j=int(loc[0])
    return dict(id=g['id'],edge=list(pair),sites=J,orders=list(range(r)),power=j,residue=int(coeff[j]))
def main():
    G=get('networks.json')
    data=[history(g)for g in G]
    print('original',Counter(tuple(v['orders'])for v in data),flush=True)
    flipped=[]
    for g in G:
        X=initial(g)
        for pair in combinations(range(6),2):flipped.append(switch(g,X,pair))
    print('changes',len(flipped),Counter(v.get('power')for v in flipped))
    save('flow.json',dict(original=data,changes=flipped,modulus=p,terms=N))
if __name__=='__main__':main()
