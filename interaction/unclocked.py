"""One randomly chosen participant responds at a time. No shared update tick."""
from itertools import permutations, product, combinations
from collections import Counter
from lib import get,save,claim,cmp,check
def graph(F):
    return [(F[y][x]*len(F)+y,x*len(F)+F[x][y])for x in range(len(F))for y in range(len(F))]
def reach(g,h):
    s={h}
    while True:
        t=s.union(*(g[i]for i in s))
        if t==s:return s
        s=t
def strong(g):
    if len(reach(g,0))!=len(g):return False
    r=[set()for i in g]
    for i,row in enumerate(g):
        for j in row:r[j].add(i)
    return len(reach(r,0))==len(g)
def witness(F):
    N=range(len(F))
    def trace(x,y,word):
        seq=[(x,y)]
        for s in word:
            if s=='X':x=F[y][x]
            else:y=F[x][y]
            seq.append((x,y))
        return seq
    for a,b in combinations(N,2):
        if F[a]!=F[b]:continue
        for p in N:
            yes=[trace(p,y,'XYX')for y in (a,b)]
            no=[trace(p,y,'YXX')for y in (a,b)]
            if no[0][-1][0]!=no[1][-1][0]:continue
            u,v=[r[-1][0]for r in yes]
            if u!=v and F[u]!=F[v]:return dict(probe=yes,control=no)
def op(a,b):return tuple(a[i]for i in b)
def algebra(F):
    n=len(F);S=range(n);e=tuple(S);G={e}
    while True:
        H=G|{op(f,a)for a in G for f in F}
        if H==G:break
        G=H
    assert len(G)==n and len({g[0]for g in G})==n
    acts=sorted(G,key=lambda f:f[0])
    table=[[op(a,b)[0]for b in acts]for a in acts]
    assert all(acts[table[i][j]]==op(acts[i],acts[j])for i,j in product(S,repeat=2))
    cyclic=any(len(reach([(f[i],) for i in S],0))==n for f in G)
    return dict(cyclic=cyclic,actions=acts,table=table,signal=[f[0]for f in F])
def survey(n):
    S=range(n);maps=list(permutations(S))
    commute={(u,v):op(u,v)==op(v,u)for u,v in product(maps,repeat=2)}
    counts=Counter();examples={}
    for F in product(maps,repeat=n):
        if not all(commute[u,v]for u,v in combinations(F,2)):continue
        counts['commuting']+=1
        g=graph(F)
        if not strong(g):continue
        counts['strong']+=1
        if not 1<len(set(F))<n:continue
        counts['aliases']+=1
        sub=algebra(F);kind='cyclic' if sub['cyclic']else 'noncyclic'
        counts[kind]+=1
        pair=witness(F)
        if not pair:continue
        counts['probe']+=1;counts['probe_'+kind]+=1
        examples.setdefault(kind+str(len(set(F))),dict(F=F,algebra=sub,test=pair))
    return dict(n=n,all_tables=n**(n*n),permutation_tables=len(maps)**n,counts=counts,examples=examples)
def closed(g,core,label):
    v=[f'x{i}'for i in range(len(g))]
    asm=[cmp({x:1},op,k)for x in v for op,k in [('>=',0),('<=',1)]]
    asm.append(cmp(dict.fromkeys(v,1),'>=',1))
    for i,row in enumerate(g):
        for j in sorted(set(row)-{i}):asm.append(cmp({v[i]:1,v[j]:-1},'<='))
    z=dict(variables=dict.fromkeys(v,'int'),assumptions=asm,target=cmp({v[i]:1 for i in core},'==',len(core)))
    return claim(label,z,'Every nonempty forward-closed set contains the entire reported recurrent set.')
def main():
    report=[survey(n)for n in (2,3,4)]
    print([x['counts']for x in report],flush=True)
    F=get('device.json');names=sorted(F)
    table=[[names.index(F[x][y])for x in names]for y in names]
    g=graph(table);allsets=[reach(g,i)for i in range(len(g))]
    core=set.intersection(*allsets)
    assert core and all(allsets[i]==core for i in core)
    rec=[];tests=[closed(g,core,'seven')]
    for label,entry in report[-1]['examples'].items():
        tests.append(closed(graph(entry['F']),range(16),label))
    assert all(e['status']=='supported'for e in check(tests,rec))
    data=get('readout.json');h=data['h'];w={i:data['value'][v]for i,v in data['labels'].items()}
    violations=[]
    for i in sorted(core):
        x,y=names[i//7],names[i%7]
        if h[F[x][y]]!=h[x]+w[y]:violations.append(x+y)
    assert violations
    save('unclocked.json',dict(survey=report,seven=dict(core=sorted(core),violations=violations)))
    save('unclocked-checks.json',rec)
    print(len(core),violations)
if __name__=='__main__':main()
