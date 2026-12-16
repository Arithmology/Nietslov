"""Exact information across every lag and spatial displacement in a closed history."""
from lib import *
def rotate(a,n,k=1):
    k%=n
    return ((a<<k)&((1<<n)-1)) | (a>>(n-k))
def step(pair,n,c=1,d=0):
    a,b=pair
    return b, a^rotate(b,n,1)^rotate(b,n,-1)^(b if c else 0)^(((1<<n)-1) if d else 0)
def power(pair,n,t,c=1,d=0):
    if t<0:return power(pair[::-1],n,-t,c,d)[::-1]
    for _ in range(t):pair=step(pair,n,c,d)
    return pair
def dim(rows):
    pivots={}
    for v in rows:
        while v:
            i=v.bit_length()
            if i not in pivots:
                pivots[i]=v;break
            v^=pivots[i]
    return len(pivots)
def translate(pair,n,i):
    a,b=pair
    return rotate(a,n,i)|(rotate(b,n,i)<<n)
def period(n,c):
    pair=(1,0);rows=[]
    while True:
        rows.append(pair)
        pair=step(pair,n,c)
        if pair==(1,0):break
        assert len(rows)<=2*n
    # T*(1,0) = (0,1). Translation and linearity extend this to all inputs.
    assert len(rows)==(3*n//2 if c else n)
    return rows
def profile(n,c,w,v,history):
    masks=[translate(((1<<v)-1,(1<<v)-1),n,k)for k in range(n)]
    seq=[];best=[];fixed=[];hits=[]
    for t,p in enumerate(history):
        q=history[(t+1)%len(history)]
        # The linear part is symmetric. These are source characters
        # expressed on a cut t steps away, equally in inverse time by row swap.
        basis=[translate(a,n,i)for a in (p,q)for i in range(w)]
        assert dim(basis)==2*w
        info=[2*w-dim(u&~mask for u in basis)for mask in masks]
        best.append(max(info));fixed.append(info[0]);hits.append(sum(x>0 for x in info))
        if n==32:seq.append(info)
    assert best==[best[-i]for i in range(len(best))]
    if not c and min(w,v)>1:assert min(best)>0
    return dict(n=n,center=c,width=w,observer=v,period=len(history),any_location=best,
                same_location=fixed,locations_with_signal=hits,independent=best.count(0),
                table=seq)
def single(n,c,H):
    # For one bit the minimal spatial aperture is the complement of the
    # longest cyclic gap. Its bit count is a separate quantity.
    rows=[]
    for a,b in H:
        string=bin(a|b)[2:].zfill(n)
        width=n-max(map(len,(string*2).split('1')))
        rows.append([width,a.bit_count()+b.bit_count()])
    return dict(n=n,center=c,profile=rows)
def main():
    report=[];singles=[]
    for n in (8,16,32,64,128,256):
        for c in (0,1):
            H=period(n,c);singles.append(single(n,c,H))
            for w,v in ((1,1),(2,2),(3,3),(4,4),(2,4),(4,2),(4,8),(8,8)):
                if max(w,v)>n//2:continue
                t=profile(n,c,w,v,H);report.append(t)
                if w==v==4:
                    print(n,c,len(H),t['independent'],''.join(str(k)for k in t['any_location'][:24]),flush=True)
    save('closed.json',report);save('single.json',singles)
if __name__=='__main__':main()
