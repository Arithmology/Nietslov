"""Find the smallest persistent exchange of roles, with no supplied outputs."""
from itertools import combinations_with_replacement,combinations,permutations,product
from lib import save

def candidates(edges):
    states=sorted(set(edges)|{(y,x)for x,y in edges})
    for outputs in product(*[[z for z,w in states if w==y]for x,y in states]):
        t=dict(zip(states,outputs))
        yield {(x,y):((t[x,y],y),(x,t[y,x]))for x,y in states}

def reach(g,h):
    seen={h}
    while True:
        new=seen.union(*(set(g[i])for i in seen))
        if new==seen:return seen
        seen=new

def fair(g,mask):
    # Does any strongly connected subset of these vertices contain
    # internal attempts by both participants? Self loops count as attempts.
    for h in sorted(mask):
        r={h}
        while True:
            t=r.union(*(set(g[i])for i in r))&mask
            if t==r:break
            r=t
        s={h}
        while True:
            t=s|{i for i in r if any(x in s for x in g[i])}
            if t==s:break
            s=t
        if all(any(g[i][a]in s for i in s)for a in (0,1)):return True
    return False

def forms():
    seen=set()
    for k in range(1,4):
        for edges in combinations(combinations_with_replacement(range(2*k),2),k):
            n=max(max(e)for e in edges)+1
            if set(range(n))!={x for p in edges for x in p}:continue
            key=min(tuple(sorted(tuple(sorted((p[x],p[y])))for x,y in edges)) for p in permutations(range(n)))
            if key not in seen:
                seen.add(key)
                yield key

def main():
    report=[];models=[]
    for edges in forms():
        total=connected=robust=0
        for g in candidates(edges):
            total+=1
            if len(g)==1 or any(reach(g,p)!=set(g)for p in g):continue
            connected+=1
            missing=[p for p in g if fair(g,set(g)-{p})]
            if not missing:
                robust+=1
                assert len(g)==6 and all(sum(p!=q for q in t)==1 for p,t in g.items())
            models.append(dict(states=list(g),moves=[[list(g).index(q)for q in row]for row in g.values()],
                               avoidable=[list(g).index(p)for p in missing]))
        report.append(dict(edges=edges,total=total,connected=connected,robust=robust))
    assert sum(r['robust']for r in report)==2
    print(len(report),sum(r['total']for r in report),len(models),[r for r in report if r['robust']])
    save('memory.json',dict(report=report,models=models))
if __name__=='__main__':main()
