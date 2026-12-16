"""Brute-force cross-check of both exact counters, connectivity and rate weights."""
from local_count import catalogue,distribution,product,combinations,Q
from count import counts
from lib import get,save
from collections import Counter

def check(n,q):
    links=list(combinations(range(n),2))
    states={}
    O=[0]*(n*q)
    O[0]=-1;O[q]=1
    for s in product(range(-q,q+1),repeat=len(links)):
        a=[0]*(n*q)
        for k,(x,y) in zip(s,links):
            if k:
                if k<0:x,y=y,x
                a[x*q+abs(k)-1]-=1
                a[y*q+abs(k)-1]+=1
        if all(abs(t)<=1 for t in a):states[s]=a
    z,o,_=counts(get('counts.json')[n-3],q)
    hist=Counter(a.count(1)for a in states.values())
    assert z==hist[0] and o==sum(a==O for a in states.values())
    graph=catalogue(n)
    for m in (1,3,4):
        assert distribution(graph,q,m*m)==sum(Q(c,m**(2*d))for d,c in hist.items())
    start=(0,)*len(links)
    seen={start};todo=[start];total=0
    while todo:
        s=todo.pop();a=states[s]
        for j,(x,y) in enumerate(links):
            for h in range(1,q+1):
                for i,u,v in [(h,x,y),(-h,y,x)]:
                    if s[j] not in (0,-i):continue
                    p=u*q+h-1;r=v*q+h-1
                    if a[p]<0 or a[r]>0:continue
                    t=s[:j]+(s[j]+i,)+s[j+1:]
                    b=states[t]
                    assert (b[p],b[r])==(a[p]-1,a[r]+1)
                    assert t[j] in (0,i) and b[r]>=0 and b[p]<=0
                    # Forward weight times rate equals backward weight times rate.
                    assert a.count(0)+(b[p]==0)+(b[r]==0)==b.count(0)+(a[p]==0)+(a[r]==0)
                    assert (a[p]==1)-a.count(1)==(b[r]==1)-b.count(1)
                    total+=1
                    if t not in seen:seen.add(t);todo.append(t)
    assert len(seen)==len(states)
    return dict(n=n,q=q,states=len(states),reachable=len(seen),directed_moves=total,
                closed=z,open_fixed=o,by_surplus=dict(sorted(hist.items())))
if __name__=='__main__':
    data=[check(n,q)for n,q in [(3,1),(3,2),(3,3),(4,1),(4,2),(4,3)]]
    print(data);save('validation.json',data)
