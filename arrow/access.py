"""Ask Milfoil directly for surviving local parities and for missing cross values."""
from certify import *
from closed import period,translate,dim
def witness(t,w,v,c,n,k,H):
    # Can any nonempty parity of a 2 by w patch equal a parity
    # supported on a 2 by v patch, offset k, after t applications?
    basis=[translate(a,n,i)for a in (H[t],H[(t+1)%len(H)])for i in range(w)]
    keys=['x'+str(i)for i in range(len(basis))]
    mask=translate(((1<<v)-1,)*2,n,k)
    A=binary(keys);columns=set()
    for j in range(2*n):
        if (mask>>j)&1:continue
        row=tuple(x for x,b in zip(keys,basis)if b>>j&1)
        if row:columns.add(row)
    for i,col in enumerate(sorted(columns)):A.append(parity(col,'q'+str(i)))
    B=cmp({x:1 for x in keys},'==')
    name=f'lag{t}w{w}v{v}c{c}n{n}k{k}'
    return spec(name,A,B,'Only the empty parity fits in the second patch.'),dim(x&~mask for x in basis)==len(basis)
def access():
    n=32
    for c in (0,1):
        H=period(n,c)
        for t in (4,5,7):
            for k in range(n):
                yield witness(t,4,4,c,n,k,H)
        for t in (1,len(H)//2,len(H)-1):
            for k in (0,1,7,8,16,24,31):
                yield witness(t,4,4,c,n,k,H)
    H=period(64,1)
    for w in range(1,9):
        for lag in (w,w+1):
            for k in (0,1,63):
                yield witness(lag,w,w,1,64,k,H)

def missing():
    # Build single-cell conditions on a diamond of radius r.
    # Compose local equations for dyadic radii. Use exact elimination for 5, 6 and 7.
    def key(i,j):return f'v{i+20}x{j+20}'
    for r in (1,2,3,4,5,6,7,8):
        def cross(x,y,d):return [key(x+i,y+j)for i,j in [(0,0),(0,d),(d,0),(0,-d),(-d,0)]]
        eq=[];names=set()
        c,*arms=cross(0,0,r)
        if r<=3 or r in (4,8):
            # For 4 and 8, compose the already established relation at
            # half the spacing instead of asking the solver to rediscover it.
            unit=r//2 if r in (4,8) else 1
            q=r//unit
            for i,j in product(range(1-q,q),repeat=2):
                if abs(i)+abs(j)>=q:continue
                local=cross(i*unit,j*unit,unit)
                names.update(local);eq.append(parity(local,'q'+str(len(eq))))
            B=binary(sorted(names))+eq
        else:
            # Reduce the four arms and center to parities in free rows.
            # A ring strictly wider than the full cones prevents wraparound.
            n=64;H=period(n,1)
            arm_vectors=[translate(H[t%len(H)],n,i)for t,i in [(0,0),(0,r),(0,-r),(r,0),(-r,0)]]
            names=set();eq=[]
            for var,vec in zip([c]+arms,arm_vectors):
                cols=['b'+str(j) for j in range(2*n) if vec>>j&1]
                names.update(cols+[var]);eq.append(parity(cols+[var],'q'+var))
            B=binary(sorted(names))+eq
        for number,word in enumerate(inputs(4)):
            # An alternative center must exist at non-dyadic spacings.
            A=B+[cmp({p:1},'==',v)for p,v in zip(arms,word)]
            yield spec(f'radius{r}word{number}',A,cmp({c:1},'==',sum(word)%2),
                 'These four distant bits force the same center as four nearest neighbors.'),r&(r-1)==0
if __name__=='__main__':
    perform('access',access())
    perform('missing',missing())
