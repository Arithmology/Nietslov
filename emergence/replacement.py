"""Classify every possible four-state replacement by its actual joint graph.
The measurements of its isolated response come afterwards."""
from lib import *
import numpy as np
from itertools import product
V=range(4)
# Local state z exposes z//2. Column z gives the new state at the next visit.
# The other two cells each settle on the opposite signal in two or fewer visits
# from their opposite equilibrium. The control swaps one cell's input pins.
A=((1,2,2,0),(0,0,3,0))
B=A[::-1]
def path(m,x):
    seen=[]
    while x not in seen:
        seen.append(x)
        x=m[x]
    return seen if x==seen[-1] else None
def end(m):
    paths=[path(m,x) for x in V]
    if all(paths) and len({t[-1] for t in paths})==1:
        return paths[0][-1]
def response(rule):
    a,b=map(end,rule)
    if a is None or b is None:return '-'
    return str(a//2)+str(b//2)

def graph_batch(rules,other):
    x=np.arange(64,dtype=np.int32)
    a=x%4;b=x//4%4;c=x//16
    first=x-a+rules[:,c//2,a]
    rest=[x+4*(np.array(other[0])[a//2,b]-b), x+16*(np.array(other[1])[b//2,c]-c)]
    fixed=(first==x)&(rest[0]==x)&(rest[1]==x)
    hit=fixed
    for _ in range(64):
        more=hit|np.take_along_axis(hit,first,axis=1)|hit[:,rest[0]]|hit[:,rest[1]]
        if np.array_equal(more,hit):break
        hit=more
    # In a finite full-support asynchronous chain, every start almost surely
    # settles iff every vertex has some path to a fixed point.
    return np.where(hit.all(axis=1),'rest',np.where(fixed.any(axis=1),'both','motion'))

def graph(rule):
    edges=[]
    for x in range(64):
        states=[x//(4**i)%4 for i in range(3)]
        edges.append([x+(f[states[i-1]//2][states[i]]-states[i])*4**i for i,f in enumerate((rule,A,A))])
    return edges

def cycle(rule):
    e=graph(rule)
    # Collect closed components and a trajectory when only one site can move.
    def reach(x):
        S={x}
        while True:
            new=S|{z for i in S for z in e[i]}
            if new==S:return S
            S=new
    closure=[reach(x) for x in range(64)]
    cores=sorted({tuple(sorted(s)) for s in closure if all(closure[x]==s for x in s)})
    assert len(cores)==1
    core=cores[0]
    x=min(core); rows=[]
    while True:
        enabled=[i for i,y in enumerate(e[x]) if y!=x]
        assert len(enabled)==1
        i=enabled[0]
        view=[x//4**j%4 for j in range(3)]
        rows.append(dict(state=view,outputs=[v//2 for v in view],site=i))
        x=e[x][i]
        if x==min(core):break
    assert len(rows)==len(core)
    return rows

def analyze():
    allrules=np.array(list(product(V,repeat=8)),dtype=np.int32).reshape(-1,2,4)
    outcomes=[]
    for ctx in ((A,A),(B,A)):
        outcomes.append(np.concatenate([graph_batch(r,ctx) for r in np.array_split(allrules,64)]))
    # No response tests or comparisons entered the preceding dynamics or graph classification.
    rows=collections.Counter()
    variants=collections.Counter(); examples={}; masks=collections.Counter()
    settle=0
    for i,arr in enumerate(allrules):
        r=tuple(tuple(map(int,t)) for t in arr)
        code=response(r)
        a,b=(str(o[i]) for o in outcomes)
        rows[code,a,b]+=1
        if code=='-':continue
        settle+=1
        assert (a=='motion')==(code=='10') and (b=='motion')==(code=='01')
        assert 'both' not in (a,b)
        if a=='motion':
            u,v=map(end,r)
            paths=(path(r[0],v),path(r[1],u))
            traces=tuple(''.join(str(j//2) for j in w) for w in paths)
            key='/'.join(traces)
            variants[key]+=1;examples.setdefault(key,r)
            mask=sum(1<<j for j,(s,t) in enumerate(zip(sum(r,()),sum(A,()))) if s==t)
            masks[mask]+=1
    assert settle==4096 and sum(variants.values())==1024
    assert not any(all((m>>j)&1 for m in masks) for j in range(8))
    # Suppress exactly one changing write at the first site, leaving its displayed
    # value at that visit as it was before the write.
    erasures=[]
    for u,x in product(range(2),V):
        if A[u][x]==x:continue
        table=[list(m) for m in A];table[u][x]=x
        erasures.append(dict(input=u,before=x,after=A[u][x],immediate_output_change=A[u][x]//2!=x//2,
             outcome=str(graph_batch(np.array([table]),(A,A))[0])))
    # Shortcut the hidden writes. This changes delay while preserving the settled output.
    fast=((2,2,2,2),(0,0,0,0))
    summary=dict(tables=len(allrules),settling=settle,receivers=[A,A],control=[B,A],
        classes=[dict(response=k[0],original=k[1],rewired=k[2],count=c) for k,c in sorted(rows.items())],
        trace_counts=dict(variants),examples=examples,agreement_masks=dict(masks),erasures=erasures,
        original=cycle(A),shortcut=cycle(fast),fast=fast)
    save('replacement.json',summary)
    print(rows,len(variants),masks[0],erasures,len(summary['original']),len(summary['shortcut']),flush=True)
if __name__=='__main__':analyze()
