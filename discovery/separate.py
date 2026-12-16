"""One distinguishing suffix for every possible merger within a layer."""
import json,itertools
from functools import lru_cache
from pathlib import Path
from collections import Counter
p=Path(__file__).parent/'main'/'0'
g=json.loads((p/'graph.json').read_text())
N=len(g['order']);ns=g['nodes']
def step(i,j,b):
    level,l,r,_=ns[i]
    assert level>=j
    return i if j<level else [l,r][b]
@lru_cache(None)
def distinguish(i,k,j):
    assert i!=k
    if j==N:
        assert {i,k}=={0,1}
        return ''
    for b in (0,1):
        a,c=step(i,j,b),step(k,j,b)
        if a!=c:return str(b)+distinguish(a,c,j+1)
    raise RuntimeError('Unverified equivalence')
def point(bits):
    v=[0,0]
    for b,(axis,w) in zip(bits,g['order'],strict=True):v[axis]+=int(b)*w
    return v
def spec(pt):
    # Direct substitution in the squared physical equation, scaled to micro units.
    x,y=pt
    return 0<=x<=1000000 and 0<=y<=1000000 and 25**2>=((1500500+x-y)-1500000)**2+20**2
states=Counter({g['root']:1});prefix={g['root']:''}
trace=[];witnesses=[]
for j in range(N+1):
    assert states.total()==2**j
    trace.append({'bits_read':j,'width':len(states),'prefix_counts':dict(states),'representative_prefix':prefix})
    for i,k in itertools.combinations(states,2):
        suffix=distinguish(i,k,j)
        a,b=[point(prefix[x]+suffix) for x in (i,k)]
        assert spec(a)!=spec(b)
        for node,pt in zip([i,k],[a,b]):
            for h,ch in enumerate(suffix,j):node=step(node,h,int(ch))
            assert node==int(spec(pt))
        witnesses.append([j,i,k,suffix,a,b,int(spec(a)),int(spec(b))])
    if j==N:break
    new=Counter();r={}
    for i,num in states.items():
        for b in (0,1):
            t=step(i,j,b)
            r.setdefault(t,prefix[i]+str(b))
            new[t]+=num
    prefix=r;states=new
print(len(witnesses),max((t['width'],t['bits_read']) for t in trace),trace[20])
(p/'layers.json').write_text(json.dumps(trace,indent=2)+'\n')
(p/'separators.json').write_text(json.dumps(witnesses,separators=(',',':'))+'\n')
