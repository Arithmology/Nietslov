"""One exact representation of a vector of numbers. No model of a fault or reference decoder."""
from number import Field,prime
from fractions import Fraction

def pack(X,p=prime):
    # Row reduction on X with one companion identity. P lists each row
    # in the basis Z of independent original rows (the live coordinates).
    U=[];E=[];P=[];ports=[];Z=[]
    def mod(x):return x%p if p else x
    for i,x in enumerate(X):
        row=x[:]
        coeff=[0]*len(U)
        for (k,v),basis in zip(U,E):
            a=row[k]
            row=[mod(b-a*c)for b,c in zip(row,v)]
            for j,c in enumerate(basis):coeff[j]=mod(coeff[j]+a*c)
        k=next((k for k,x in enumerate(row)if x),None)
        if k is None:
            P.append(coeff)
        else:
            inv=pow(row[k],-1,p) if p else Fraction(1,row[k])
            U.append((k,[mod(x*inv)for x in row]))
            E.append([mod(-c*inv)for c in coeff]+[inv])
            Z.append(x[:]);ports.append(i)
            P.append([0]*(len(Z)-1)+[1])
    return ports,[r+[0]*(len(Z)-len(r)) for r in P],Z

def row_value(F,r,Z):
    return [F.norm(sum(a*v[j]for a,v in zip(r,Z)))for j in range(F.d)]
def read(F,state):
    _,P,Z=state
    return [row_value(F,r,Z)for r in P]
def advance(F,state,edges,drive=None):
    # Compute in the stored coordinates. The only object kept for the
    # next call is the new factorization. No copy of the old signal persists.
    _,P,Z=state
    D=F.generator if drive is None else drive
    neighbors=[[0]*len(Z) for _ in P]
    for i,j in edges:
        for k in range(len(Z)):
            neighbors[i][k]+=P[j][k]
            neighbors[j][k]+=P[i][k]
    def output(r,s):
        x=row_value(F,r,Z)
        u=F.product(x,row_value(F,s,Z))
        return [F.norm((7*a+b-c)*F.eighth)for a,b,c in zip(x,D,u)]
    return pack([output(r,s)for r,s in zip(P,neighbors)],F.p)

if __name__=='__main__':
    # Independent stream process. Only a sequence of live adjacency lists on stdin.
    import json,sys
    field=Field()
    state=pack(field.zero())
    for line in sys.stdin:
        state=advance(field,state,json.loads(line))
        print(json.dumps(state,separators=(',',':')),flush=True)
