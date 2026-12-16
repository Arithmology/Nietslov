"""Test the complete system, from the four original input choices through reuse."""
from lib import *
from circulation import step
from memory import reach,fair
from certify import Implications,avoid

def model(t,source):
    g={p:tuple(step(t,p,i)for i in (0,1))for p in itertools.product(t,repeat=2)}
    start=('H',source)
    active=sorted(reach(g,start))
    return {p:g[p]for p in active}

def events(t,s):
    data=get('entry.json')['entry'][s];r=data['record'];a,b=data['arrival']
    g=model(t,s);result={}
    for p,row in g.items():
        changes=[]
        for i,q in enumerate(row):
            if p==q:continue
            u,v=p[i],q[i];other=p[1-i]
            if v in 'KLMN':
                assert (u,v,other)==(a,r,b)
                kind='write'
            elif u in 'CD':
                assert (u,v,other)==(b,a,r)
                kind='use'
            elif u in 'KLMN':
                assert (u,v,other)==(r,b,a)
                kind='release'
            else:
                assert not set('KLMN').intersection(p)
                kind='enter'
            changes.append((i,kind))
        assert changes
        result[p]=changes
        if r in p:assert len(changes)==1
    # Inspect the actual succession of all changes. Idle attempts leave both
    # the physical states and the analytical phase unchanged.
    stack=[(('H',s),'before')];seen=set()
    while stack:
        p,phase=stack.pop()
        if (p,phase)in seen:continue
        seen.add((p,phase))
        for i,kind in result[p]:
            if kind=='enter':assert phase=='before';nxt=phase
            if kind=='write':assert phase in ('before','released');nxt='held'
            if kind=='use':assert phase=='held';nxt='used'
            if kind=='release':assert phase=='used';nxt='released'
            stack.append((g[p][i],nxt))
    assert {q for q,w in seen}==set(g)
    return g,result

def trial(t,s,receiver):
    # Exclude the only vertex immediately after this participant's use.
    g,e=events(t,s)
    v,=[g[p][i]for p in g for i,kind in e[p]if i==receiver and kind=='use']
    assert not fair(g,set(g)-{v})
    nodes=list(g)
    return avoid([[nodes.index(q)for q in row]for row in g.values()],nodes.index(v),'live'+s+str(receiver))

def proof(t,s):
    # A closed-set separator over the whole 81-pair graph. Starting at H,s,
    # can a code for another input ever appear (or a conflicting use occur)?
    h=Implications();h.start(('H',s))
    row=get('entry.json')['entry'][s];r=row['record'];a,b=row['arrival']
    for p in itertools.product(t,repeat=2):
        for i in range(2):
            q=step(t,p,i)
            h.add(p,q)
            if p[i]in 'KLMN' and (p[i]!=r or p[1-i]not in (a,b)):h.add(p,'hit')
            if p!=q and p[i]in 'CD' and (p[i],q[i],p[1-i])!=(b,a,r):h.add(p,'hit')
    return h.query('wrong'+s,'Every closed set containing this start also contains a conflicting record or use.')

def controls(t):
    # Give the producer permission to retract early, or disable only the use.
    tests=[];report=[]
    for s,row in get('entry.json')['entry'].items():
        a,b=row['arrival'];r=row['record']
        for defect,u,v,z in [('retract',r,b,a),('ignore',b,r,b)]:
            f={k:w.copy()for k,w in t.items()};f[u][v]=z
            g=model(f,s);nodes=list(g)
            # Restrict to states reached before either of the two spent states.
            allowed=set(g)-{(r,a),(a,r)}
            assert fair(g,allowed)
            start=('H',s)
            before={start}
            while True:
                more=before.union(*(set(g[p])for p in before))&allowed
                if before==more:break
                before=more
            assert fair(g,before)
            nodes=sorted(before)
            def index(q):return nodes.index(q) if q in before else len(nodes)
            M=[[index(q)for q in g[p]]for p in nodes]
            tests.append(avoid(M+[[len(M),len(M)]],len(M),defect+s))
            report.append(dict(source=s,change=[u,v,z],fault=defect,states=[''.join(p)for p in nodes]))
    return tests,report

def main():
    t=get('extended.json')
    ev={};live=[];bad=[]
    for s in 'ABCD':
        g,e=events(t,s)
        ev[s]={''.join(p):changes for p,changes in e.items()}
        live.extend(trial(t,s,i) for i in (0,1))
        bad.append(proof(t,s))
    faults,by_case=controls(t)
    saved=[]
    for group,status in [(bad+live,'counterexample'),(faults,'supported')]:
        evidence=audit(group,saved)
        assert all(e['status']==status and e['details']['assumptions']=='sat'for e in evidence)
        print(len(group),status)
    save('delivery.json',dict(events=ev,controls=by_case))
    save('delivery-checks.json',saved)
if __name__=='__main__':main()
