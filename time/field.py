"""Forms on two free rows. Padding keeps the finite calculations on the plane."""
from lib import *
from itertools import product,combinations
def bit(i):return 1<<i
def dim(rows):
    pivot={}
    for v in rows:
        while v:
            k=v.bit_length()
            if k not in pivot:
                pivot[k]=v;break
            v^=pivot[k]
    return len(pivot)
def coordinates(radius):
    # Rows zero and one are free. Only coordinates used inside the cone matter.
    m=2*radius+3
    F={(x,y):bit(x+m+y*(2*m+1))for x in range(-m,m+1)for y in (0,1)}
    for t in (1,-1):
        for j in range(1 if t<0 else 2,radius+1):
            y=t*j
            for x in range(-m+j,m-j+1):
                F[x,y]=F[x,y-2*t]^F[x,y-t]^F[x-1,y-t]^F[x+1,y-t]
    return F
def arms(r):
    return [(0,-r),(r,0),(0,r),(-r,0)]
def ring(r):
    a=arms(r)
    return [(x+u,y+v)for (x,y),(u,v)in zip(a,a[1:]+a[:1])]
def rows(F,pts):
    return [F[p] for p in pts]
def image(forms):
    basis={}
    for j in range(max(forms).bit_length()):
        v=sum(((q>>j)&1)<<i for i,q in enumerate(forms))
        while v:
            k=v.bit_length()
            if k not in basis:basis[k]=v;break
            v^=basis[k]
    ans={0}
    for v in basis.values():ans.update([p^v for p in ans])
    assert len(ans)==1<<dim(forms)
    return ans
def project(n,k):
    return tuple(n>>i&1 for i in range(k))
def word(v):return ''.join(map(str,v))
def test():
    R=128;F=coordinates(R)
    single=[];store=[F[0,0]];probes=[]
    for r in (1,2,4,8,16,32,64):
        A=rows(F,arms(r));B=rows(F,arms(2*r));D=rows(F,ring(r))
        store.extend(A);probes.extend(A+D)
        # Compare incoming and outgoing contexts, including their common center.
        data=dict(spacing=r,both=dim([F[0,0]]+A+B),step=dim(A+B+D+[F[0,0]]),
                  arms_cumulative=dim(store),full_cumulative=dim(probes))
        print(data,flush=True)
        single.append(data)
    return single
def block():
    F=coordinates(2)
    order=[(0,0)]+arms(1)+arms(2)+ring(1)
    records=[]
    for v in sorted(image(rows(F,order))):
        b=project(v,13)
        c=b[0];a=b[1:5];y=b[5:9];d=b[9:]
        assert sum(a)%2==sum(y)%2==c
        diff=tuple(a[i]^y[i]for i in range(4))
        assert diff==tuple(c^d[i-1]^d[i]for i in range(4))
        records.append(dict(c=c,a=word(a),b=word(y),d=word(d),change=word(diff)))
    print('block',len(records))
    return records
if __name__=='__main__':
    save('field.json',dict(ranks=test(),assignments=block()))
