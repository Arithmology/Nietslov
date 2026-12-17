"""One exact representation of a vector of numbers. No model of a fault or reference decoder."""
from number import Field,prime
from nietslov import factor

def pack(X,p=prime):
    model=factor(X,modulus=p or None)
    ports=model['ports']
    return ports,model['weights'],[X[i][:] for i in ports]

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
