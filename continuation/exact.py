"""Recompute the first seven instants without modular reduction and without using any decoder."""
from audit import *

def rational_step(edges,X):
    # Independent integer polynomial calculation, X=(numerator matrix, common denominator).
    A,b=X
    adj=[[0]*6 for _ in A]
    for i,j in edges:adj[i][j]=adj[j][i]=1
    Y=[]
    for i,x in enumerate(A):
        z=[sum(adj[i][j]*A[j][k]for j in range(6)) for k in range(7)]
        y=[7*b*v for v in x]
        y[1]+=b*b
        for j,a in enumerate(x):
            for k,c in enumerate(z):
                power,pos=divmod(j+k,7)
                y[pos]-=a*c*3**power
        Y.append(y)
    return Y,8*b*b
def fresh():return ([[0]*7 for _ in range(6)],1)
def inspect(X,dim):
    A,b=X
    assert b>0
    M=sp.Matrix(A)
    J=list(M.T.rref()[1])
    assert len(J)==dim
    cols=list(M[J,:].rref()[1])
    P=M[:,cols]*M[J,cols].inv()
    assert P*M[J,:]==M
    return J,[[Q(v)for v in row]for row in P.tolist()]
def main():
    lookup={(d['id'],tuple(d['edge'])):d for d in get('switches.json')}
    stats=Counter()
    for g,s in zip(get('networks.json'),get('stationary.json'),strict=True):
        assert s['id']==g['id']
        X=fresh()
        for d in s['ranks']:
            X=rational_step(g['edges'],X)
            J,P=inspect(X,d)
            stats['before']+=1
        assert P==frozen(g)
        for pair in combinations(range(6),2):
            a=lookup[g['id'],pair]
            H=flip(g['edges'],pair)
            W=X
            U=envelope(P,H)
            for i in range(3):
                W=rational_step(H,W)
                ports,V=inspect(W,a['ranks'][i])
                if i+1>=a['first']:assert V==U
                if i==0:assert (P!=V)==a['off'][0]
                stats['after']+=1
            stats['changes']+=1
    save('exact.json',dict(stats))
    print(stats)
if __name__=='__main__':main()
