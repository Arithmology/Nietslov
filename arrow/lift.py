"""Refinement, reversal, and an independent count on small closed fields."""
from closed import *
from itertools import product
from collections import Counter
def split(row,n):
    return tuple(sum((row>>(2*j+i)&1)<<j for j in range(n))for i in range(2))
def weave(even,odd,n):
    return sum((((even>>j)&1)+2*((odd>>j)&1))<<(2*j)for j in range(n))
def extend(pair,n,extra):
    a,b=pair;u,v=extra
    x=weave(a,u,n)
    # Fine row two on the even columns must equal b. Odd columns
    # of the first two fine rows are arbitrary.
    even=a^b^v^rotate(v,n,1)
    y=weave(even,v,n)
    return x,y
def project(f,n):
    x,y=f
    z=step((x,y),2*n)[1]
    return split(x,n)[0],split(z,n)[0]
def verify(n):
    m=1<<n
    table=Counter()
    for small in product(range(m),repeat=2):
        for aux in product(range(m),repeat=2):
            f=extend(small,n,aux)
            assert project(f,n)==small
            assert tuple(split(row,n)[1]for row in f)==aux
            assert project(step(step(f,2*n),2*n),n)==step(small,n)
            table[small]+=1
    assert len(table)==m*m and set(table.values())=={m*m}
    return dict(n=n,coarse=len(table),fine=sum(table.values()),per_coarse=m*m)
def validate(n):
    # Literal point update. Enumerate every state, no rank formula.
    mask=(1<<n)-1
    def advance(i,c):
        lo,hi=i&mask,i>>n
        k=0
        for j in range(n):
            values=[(lo>>j)&1]+[(hi>>((j+r)%n))&1 for r in (-1,1)]
            if c:values.append((hi>>j)&1)
            k+=sum(values)%2<<j
        return hi|(k<<n)
    data=[]
    for c in (0,1):
        m=1<<(2*n)
        arr=[advance(i,c)for i in range(m)]
        assert sorted(arr)==list(range(m))
        def inv(i):return (i>>n)|((i&mask)<<n)
        assert all(inv(arr[inv(arr[i])])==i for i in range(m))
        rows=[r for r in get('closed.json')if r['n']==n and r['center']==c and r['width']==r['observer']==2]
        row,=rows;w=2;tally=[]
        def block(i,start):
            return sum((((i>>((j+start)%n+n*h))&1)<<(j+w*h))for h in (0,1) for j in range(w))
        if n!=8:raise ValueError(n)
        windows=[[block(i,j)for i in range(m)] for j in range(n)]
        states=list(range(m))
        for t in range(row['period']):
            sizes=[len({(a<<4)|b[i] for a,i in zip(windows[0],states)})for b in windows]
            assert min(sizes)==1<<(4*w-row['any_location'][t])
            tally.append(sizes)
            states=[arr[i]for i in states]
        assert states==list(range(m))
        data.append(dict(center=c,states=m,window_pairs=tally))
    return data
if __name__=='__main__':
    data=[verify(n)for n in (2,3,4)]
    print(data)
    save('lift.json',dict(lifts=data,exhaustive=validate(8)))
