"""Use the complete native interaction as the unit of observation."""
from closed import *
from implication import arms
from itertools import product
def check():
    n=4096
    H=period(n,1)
    def cell(i,j):
        return [translate(H[t%len(H)],n,s)for t,s in arms(i,j,1)]
    center=cell(0,0)
    pairs=[]
    for i,j in product(range(8),repeat=2):
        second=cell(i,j)
        k=dim(center+second)
        common=len(set(center)&set(second))
        if i or j:assert k==8-common
        pairs.append(dict(i=i,j=j,rank=k,shared=common))
    data=[]
    for r in list(range(1,65))+[128,256,512,1024]:
        cells=[cell(i,j)for i,j in arms(0,0,r)]
        rank=dim(sum(cells,[]))
        minus=[dim(sum(cells[:k]+cells[k+1:],[]))for k in range(5)]
        if r>=4 and r&(r-1)==0:
            assert rank==16 and minus==[16]*5
            for line in zip(*cells):
                a,b,c,d,e=line
                assert not a^b^c^d^e
        data.append(dict(r=r,total=rank,omit=minus))
    return dict(pairs=pairs,groups=data)
def sharp():
    # The upper bound is attained for every equal width. Check
    # constructive witnesses independently of the rank search.
    rows=[]
    for w in range(1,257):
        n=1024;k=w//2;pair=(1,0)if w%2 else (1,2)
        A=power(pair,n,-k);B=power(pair,n,w-k)
        assert power(A,n,w)==B
        def size(p):
            x=bin(p[0]|p[1])[2:].zfill(n)
            return n-max(map(len,(x+x).split('1')))
        assert size(A)==size(B)==w
        rows.append([w,sum(t.bit_count()for t in A),sum(t.bit_count()for t in B)])
    return rows
if __name__=='__main__':
    data=check();data['witnesses']=sharp()
    print(data['groups'][:5],len(data['witnesses']))
    save('whole.json',data)
