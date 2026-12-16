"""Enumerate every table with the recorded transitions and transferable returns."""
from lib import *
from itertools import product
from census import expand
from returns import observations,loops,apply

S=range(7)
def classes(C):
    d={(x,y):7*x+y for x,y in product(S,repeat=2)}
    def merge(a,b):
        i,j=sorted([d[a],d[b]])
        if i==j:return
        for p in d:
            if d[p]==j:d[p]=i
    sources={}
    for x,s,y in observations(C):merge((x,y),sources.setdefault(s,(x,y)))
    while True:
        before=d.copy();seen={}
        for (x,y),(u,v) in product(d,repeat=2):
            if before[x,y]==before[u,v]:merge((y,x),(v,u))
        for x,y,z in product(S,repeat=3):
            key=d[x,y],d[y,z]
            merge((x,z),seen.setdefault(key,(x,z)))
        if before==d:break
    return d,{s:d[p]for s,p in sources.items()}

def solve(C,n):
    d,signals=classes(C);K=sorted(set(d.values()))
    assert len(K)==n
    rev={k:d[y,x]for (x,y),k in d.items()}
    equations=sorted({(d[x,y],d[y,z],d[x,z])for x,y,z in product(S,repeat=3)})
    trigger={k:[]for k in K}
    for a,b,c in equations:trigger[a].append((b,c))
    def fill(t,more):
        # t[a,x] is the output for starting state x under the change a.
        while more:
            a,x,y=more.pop()
            if (a,x)in t:
                if t[a,x]!=y:return
                continue
            t[a,x]=y
            more.append((rev[a],y,x))
            for b,c in trigger[a]:
                if (b,y)in t:more.append((c,x,t[b,y]))
                if (c,x)in t:more.append((b,y,t[c,x]))
        # Branch on the permutation with fewest missing entries.
        if len(t)==len(K)*7:
            assert all(t[b,t[a,x]]==t[c,x]for a,b,c in equations for x in S)
            yield tuple(tuple(t[signals[s],x] for x in S)for s in S)
            return
        _,k=min((sum((a,x)not in t for x in S),a) for a in K if any((a,x)not in t for x in S))
        x=next(x for x in S if (k,x)not in t)
        for y in S:
            if (rev[k],y)not in t:yield from fill(t.copy(),[(k,x,y)])
    yield from fill({},[(k,x,y)for (x,y),k in d.items()])

def generated(T):
    reach={tuple(S)}
    while True:
        nxt=reach|{tuple(g[v] for v in m)for m in reach for g in T}
        if reach==nxt:return len(reach)
        reach=nxt

def main():
    report=[]
    for r in get('transport.json')['survivors']:
        c=expand(r['half'])
        tables=list(solve(c,r['changes']))
        assert len(tables)==len(set(tables))
        words={tuple(int(a)for a in w)for w in loops([''.join(map(str,p))for p in c])}
        data=[]
        for t in tables:
            assert all(t[s][x]==z for x,s,z in observations(c))
            assert all(apply(w,t,x)==x for x in S for w in words)
            count=generated(t)
            assert count%7==0
            data.append(dict(actions=t,size=count,signals=len(set(t)),alias=t[3]==t[4],
                             usable=t[c[3][0]]!=t[next(c[(i+3)%18][0]for i,p in enumerate(c)if tuple(p)==(0,4))]))
        print(r['word'],len(tables),collections.Counter((d['size'],d['signals'],d['alias'],d['usable']) for d in data),flush=True)
        report.append(dict(word=r['word'],half=r['half'],results=data))
    grouped=collections.defaultdict(list)
    for r in report:
        for t in r['results']:grouped[r['word']].append(t)
    assert sorted(map(len,grouped.values()))==[2,2]
    assert all(t['size']==7 and t['alias'] for g in grouped.values()for t in g)
    assert sorted((g[0]['signals'],g[0]['usable']) for g in grouped.values())==[(3,False),(4,True)]
    save('complete.json',report)
if __name__=='__main__':main()
