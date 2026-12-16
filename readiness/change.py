"""Find a handoff with no dedicated record states, including during input."""
from lib import *
from circulation import build,step,infer
from memory import reach,fair
from certify import Implications,avoid
from itertools import product,combinations

def discover():
    triangles=get('packing.json')[0]['example']
    cases=[];checked=0
    for bits in product(range(2),repeat=4):
        t=build(triangles,bits)
        # One initial ordered, enabled pair in each cycle. X has just
        # changed from the common H. Y still holds its original state.
        for positions in product(range(3),repeat=4):
            checked+=1
            X=[];Y=[];Q=[]
            for tri,k in zip(triangles,positions):
                x=tri[k];y,=[j for j in tri if t[x][j]!=x]
                X.append(x);Y.append(y);Q.append(t[x][y])
            if len(set(Y))!=4 or sorted(collections.Counter(X).values())!=[2,2]:continue
            cases.append(dict(orientation=bits,x=X,y=Y,next=Q))
    assert checked==1296 and len(cases)==6
    m=cases[0]
    t=build(triangles,m['orientation'])
    labels=dict(zip(m['y']+sorted(set(m['x'])),'ABCDUV',strict=True))
    T={labels[x]:{labels[y]:t2 for y,t2 in ((s,labels[t[x][s]])for s in t)}for x in t}
    T={x:{y:T[x][y]for y in sorted(T)} for x in sorted(T)}
    for x in T:T[x]['H']=x
    T['H']={x:'H'for x in T};T['H']['H']='H'
    for x,y in zip(m['x'],m['y']):T['H'][labels[y]]=labels[x]
    save('compact.json',T)
    return dict(checked=checked,solutions=cases)

def walk(t,s):
    p='H'+s;trace=[p];moves=[]
    while True:
        candidates=[''.join(step(t,p,j))for j in range(2)]
        both=t[p[0]][p[1]]+t[p[1]][p[0]]
        assert p in candidates and both in candidates and p!=both
        moves.append('XY'[candidates.index(both)])
        trace.append(both)
        if both in trace[:-1]:break
        p=both
    assert trace[1]==trace[-1] and len(trace)==8 and ''.join(moves)=='XXYXYXY'
    return trace

def universal(T):
    # Each productive change in any triangle recovers the third state.
    # Check all orientations on every retained packing shape.
    total=changes=0
    for d in get('packing.json'):
        for bits in product((0,1),repeat=4):
            t=build(d['example'],bits)
            seen={};total+=1
            for i,tri in enumerate(d['example']):
                for x,y in itertools.permutations(tri,2):
                    z=t[x][y]
                    if z==x:continue
                    p=tuple(sorted((x,z)))
                    assert p not in seen;seen[p]=(i,y);changes+=1
                    assert t[z][y]==z and t[y][z]==x
            assert len(seen)==12
    return dict(forms=total,productive_changes=changes)

def check_graph(t,rows):
    tests=[];expect=[]
    for s,path in rows.items():
        w=path[:-1]
        g=[[''.join(step(t,p,i)) for i in range(2)] for p in w]
        m=[[w.index(z)for z in row] for row in g]
        for j in range(1,len(w)):
            tests.append(avoid(m,j,'compact'+s+str(j)))
            expect.append('counterexample')
    # A local transition may occur anywhere in the recurring system.
    # Ask whether the same observation could come from a different input.
    for s,path in rows.items():
        for j,(a,b) in enumerate(zip(path[1:],path[2:])):
            observed=sorted(set(a)^set(b))
            h=Implications()
            for u in rows:
                if u==s:continue
                h.start('H'+u)
            for x,y in product(t,repeat=2):
                p=x+y
                for i in (0,1):
                    q=''.join(step(t,p,i));h.add(p,q)
                    if sorted(set(p)^set(q))==observed:h.add(p,'hit')
            if j<3:
                tests.append(h.query('alias'+s+str(j),'Some other input can produce the same two endpoint letters in either direction.'))
                expect.append('counterexample')
    rec=[];out=audit(tests,rec)
    assert all(v['status']==s and v['details']['assumptions']=='sat'for v,s in zip(out,expect))
    save('compact-checks.json',rec)
    return len(rec),len(out)

def rankings(classes):
    variants={};records=[]
    # Uniform phase over the six ordered pairs of each recurrent loop.
    for n,prior in [('equal',dict.fromkeys('ABCD',.25)),('skew',dict(zip('ABCD',[.7,.1,.1,.1])))]:
        tests={}
        for name,rows in classes.items():
            letters=sorted(set(itertools.chain(*rows.values())))
            tests[name]=dict(cost=1,likelihoods={s:{z:L.count(z)/len(L)for z in letters}for s,L in rows.items()})
        request=dict(version='milfoil/v1',operation='investigate',prior=prior,cost_unit='observation',tests=tests)
        answer=run(request);assert answer['ok'],str(answer)[:400]
        ev=answer['result'];assert ev['conflict']is None
        bits={d['test']:d['bits_per_cost']for d in ev['ranking']}
        if n=='equal':assert all(math.isclose(v,1 if k in ('first','snapshot','receipt_end')else 2)for k,v in bits.items())
        records.append(dict(request=request,evidence=ev));variants[n]=bits
    save('compact-rankings.json',records)
    return variants

def main():
    report=discover();t=get('compact.json')
    report['universal']=universal(t)
    rows={s:walk(t,s)for s in 'ABCD'}
    report['paths']=rows
    label={};observations=collections.defaultdict(dict)
    for s,path in rows.items():
        observations['first'][s]=[path[1][0]]
        observations['receipt'][s]=[path[2][1]+path[3][1]]
        observations['receipt_end'][s]=[path[3][1]]
        observations['snapshot'][s]=[q[0]for q in path[1:-1]]
        changes=[]
        for a,b in zip(path[1:],path[2:]):
            j=0 if a[0]!=b[0]else 1
            key=''.join(sorted((a[j],b[j])))
            assert label.setdefault(key,(s,a[1-j]))==(s,a[1-j])
            changes.append(key)
        observations['change'][s]=changes
    assert len(label)==12
    report['decoding']=label
    report['snapshot']={x:sorted(s for s,w in observations['snapshot'].items()if x in w)for x in 'ABCDUV'}
    assert all(len(u)==2 for u in report['snapshot'].values())
    report['bits']=rankings(observations)
    print(rows,report['snapshot'],report['bits'],check_graph(t,rows))
    save('change.json',report)
if __name__=='__main__':main()
