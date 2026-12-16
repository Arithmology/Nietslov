"""Enumerate every deterministic nearest-neighbor table on a binary ring.
The step function never consults any outcomes or the measurements below it."""
from lib import *

def table(n,k):
    mask=(1<<n)-1
    def step(x):
        l=((x<<1)|(x>>(n-1)))&mask
        r=((x>>1)|(x<<(n-1)))&mask
        y=0
        for i in range(8):
            if k>>i&1:y|=(l if i&4 else ~l)&(x if i&2 else ~x)&(r if i&1 else ~r)
        return y&mask
    return list(map(step,range(1<<n)))

def decomposition(F):
    # Project each transient onto the phase with which its future coalesces.
    P={};rev={};orbits=[];D={}
    for x in range(len(F)):
        a=x;trace=[];idx={}
        while a not in P and a not in idx:
            idx[a]=len(trace);trace.append(a);a=F[a]
        if a in idx:
            c=trace[idx[a]:]
            orbits.append(c)
            for z in c:P[z]=z;rev[F[z]]=z;D[z]=0
            trace=trace[:idx[a]]
        for z in reversed(trace):
            P[z]=rev[P[F[z]]];D[z]=D[F[z]]+1
    assert all(P[P[x]]==P[x] and F[P[x]]==P[F[x]] for x in P)
    return orbits,P,D

def outcomes(n,k):
    F=table(n,k);cycles,P,D=decomposition(F)
    rows=[]
    for c in cycles:
        tests=[D[x^(1<<i)] if P[x^(1<<i)]==x else None for x in c for i in range(n)]
        rows.append(dict(cycle=c,restored=sum(t is not None for t in tests),errors=len(tests),
            delay=max(tests) if None not in tests else None))
    protected=[r for r in rows if r['delay'] is not None]
    dynamic=[r for r in protected if len(r['cycle'])>1]
    varied=[r for r in dynamic if any(x not in (0,(1<<n)-1) for x in r['cycle'])]
    return dict(rule=k,cycles=rows,protected=len(protected),changing=len(dynamic),
        varied=len(varied),image=len(set(P.values())),transient=max(D.values()))

def survey():
    data={};summary={}
    for n in range(3,13):
        all_=[outcomes(n,k) for k in range(256)]
        summary[n]={key:[r['rule'] for r in all_ if r[key]] for key in ('protected','changing','varied')}
        if n==6:data={r['rule']:r for r in all_}
        print(n,len(summary[n]['changing']),summary[n]['varied'],flush=True)
    save('census.json',data);save('sizes.json',summary)
if __name__=='__main__':survey()
