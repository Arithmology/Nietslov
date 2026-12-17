"""Independent integer check of every determinant. Entries are derivatives rather than coefficients."""
from audit import *
from math import comb,factorial
from functools import lru_cache

@lru_cache(None)
def weights(n):
    return [[comb(k,i)for i in range(k+1)]for k in range(n)]
def times(x,y):
    # Leibniz rule on the list of derivatives with respect to the switch time.
    return [sum(c*a*y[k-i]for i,(c,a)in enumerate(zip(row,x)))for k,row in enumerate(weights(len(x)))]
def plus(x,y,m=1):return [a+m*b for a,b in zip(x,y)]
def differentials(g,start,num):
    n=len(start[0])
    S=[start]
    for k in range(num):
        nxt=[]
        for i in range(6):
            z=plus([int(k==0)]+[0]*(n-1),S[k][i],-1)
            for a,b in g:
                if i not in (a,b):continue
                for j in range(k+1):
                    z=plus(z,times(S[j][i],S[k-j][a+b-i]),-comb(k,j))
            nxt.append(z)
        S.append(nxt)
    return S
def det(rows):
    n=len(rows[0][0])
    @lru_cache(None)
    def expand(indices):
        if not indices:return [1]+[0]*(n-1)
        j=len(indices)-1;v=[0]*n
        for k,i in enumerate(indices):
            cofactor=expand(indices[:k]+indices[k+1:])
            v=plus(v,times(rows[i][j],cofactor),(-1)**(k+j))
        return v
    return expand(tuple(range(len(rows))))
def main():
    data=get('flow.json')
    graphs={g['id']:g for g in get('networks.json')}
    histories={}
    out=[]
    for g in graphs.values():
        D=differentials(g['edges'],[[0]for _ in range(6)],max(13,max(x['power']for x in data['changes'])))
        histories[g['id']]=[list(row)for row in zip(*[[v[0]for v in col]for col in D])]
        P=sp.Matrix(frozen(g));H=sp.Matrix(histories[g['id']])
        assert P*H[g['ports'],:]==H and H.rank()==P.cols
    for v in data['changes']:
        k=v['power'];g=graphs[v['id']]
        E=flip(g['edges'],v['edge'])
        X=[a[:k+1]for a in histories[g['id']]]
        J=differentials(E,X,len(v['sites'])-1)
        D=det([[step[i]for step in J]for i in v['sites']])
        assert not any(D[:k]) and D[k]!=0
        assert D[k]%data['modulus']==factorial(k)*v['residue']%data['modulus']
        out.append(dict(id=g['id'],edge=v['edge'],degree=k,leading=str(Q(D[k],factorial(k)))))
    print(len(out),'integer determinants',[(s['edge'],s['leading'])for s in out if s['id']==954])
    save('leading.json',out)
if __name__=='__main__':main()
