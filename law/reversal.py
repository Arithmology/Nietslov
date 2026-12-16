"""Stationary two-time observation laws on the cycles of the recovered tables."""
from certify import eqset,cmp,terms,audit,get,save,collections

def cycles(T):
    successor={}
    for x in range(6):
        for y in range(6):
            a,b=T[x][y],T[y][x]
            if (a,b)!=(x,y):
                assert (a==x)!=(b==y)
                successor[x,y]=(a,b)
    assert len(successor)==24
    seen=set()
    for p in successor:
        if p in seen:continue
        row=[]
        while p not in seen:
            row.append(p);seen.add(p);p=successor[p]
        assert p==row[0] and len(row)==6
        yield row
def cases(row):
    for i,cycle in enumerate(cycles(row['table'])):
        labels=[''.join(map(str,p))for p in cycle]
        name='lag'+str(row['m'])+'c'+str(i)
        def pair(x,y):return 'j'+x+'to'+y
        J=[[pair(x,y)for y in labels]for x in labels]
        v=sum(J,[])
        nonnegative=[cmp({k:1},'>=')for k in v]
        # Joint masses in arbitrary common units. A balanced directed
        # six-cycle and a symmetric walk are both possible at total 12.
        A=nonnegative+[cmp(terms(v),'==',12)]
        for x in labels:
            A.append(cmp({pair(x,y):1 for y in labels if y!=x}|
                         {pair(y,x):-1 for y in labels if y!=x},'=='))
        R=A+[cmp({pair(x,y):1,pair(y,x):-1},'==')for x in labels for y in labels if x<y]
        F=terms([pair(x,y)for x,y in zip(labels,labels[1:]+labels[:1])])
        yield eqset(name+'bound',v,R,cmp(F,'<=',6),
                  'Reversal symmetry bounds forward mass by one half on this observed cycle.'),True
        yield eqset(name+'tight',v,R,cmp(F,'<',6),
                  'All symmetric joint distributions put strictly less than half their mass on forward steps.'),False
        yield eqset(name+'balance',v,A,cmp(F,'<',12),
                  'Equal marginals alone rule out perfect forward motion.'),False
if __name__=='__main__':
    data=[x for r in get('direct.json')for x in cases(r)]
    rec=[];out=audit([c for c,w in data],rec)
    assert all((e['status']=='supported')==w and e['details']['assumptions']=='sat' for e,(_,w) in zip(out,data,strict=True))
    print(collections.Counter(e['status'] for e in out))
    save('reversal-checks.json',rec)
