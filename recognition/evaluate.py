from machine import *
import random,hashlib

def device(w):
    # Only the simulator and the independent checker see w.
    c=sp.Matrix(w['b']);L=sp.Matrix(w['L'])
    Q=[[(i,j,v) for i,row in enumerate(m) for j,v in enumerate(row) if v] for m in w['Q']]
    def query(x):
        return [c,L*x,sp.Matrix([sum(v*x[i]*x[j] for i,j,v in row) for row in Q])]
    return query

def net(a):
    n=len(a)
    return dict(b=[1]*n,L=(-sp.eye(n)).tolist(),Q=[[[(-a[i][k] if j==i else 0) for k in range(n)] for j in range(n)] for i in range(n)])

def test(w,key,receipts,nrnd=2):
    probe=device(w);n=len(w['b']);seed=sp.zeros(n,1)
    code,info=learn(probe,3,seed,key,receipts)
    assert verifier(code,probe,seed) is None
    r=len(code['ports'])
    rng=random.Random(93811)
    for case in range(nrnd):
        init=sp.Matrix([sp.Rational(rng.randrange(-4,5),5) for i in range(r)])
        u=[[sp.Rational(rng.randrange(-4,5),37) for i in range(3)] for j in range(5)]
        y=array(code['map'])*init
        for weights in u:
            y=y+sum((v*change for v,change in zip(weights,probe(y))),sp.zeros(n,1))
        assert execute(code,init,u)==y
    # Damage a live decoder row. Preserve all retained coordinates.
    if r<n:
        changed=json.loads(json.dumps(code))
        i=next(i for i in range(n) if i not in code['ports'])
        changed['map'][i][0]=str(sp.Rational(changed['map'][i][0])+1)
        failure=verifier(changed,probe,seed)
        # Some systems admit more than one invariant space. Log that outcome too.
        info['tamper']=failure
    return dict(id=key,n=n,r=r,code=code,evidence=info)

def suite(worlds,tag):
    records=[];out=[]
    for i,w in enumerate(worlds):out.append(test(w,tag+str(i),records))
    save(tag+'-machines.json',out);save(tag+'-checks.json',records)
    summary=dict(cases=len(out),sum_n=sum(o['n'] for o in out),sum_r=sum(o['r'] for o in out),
        reduced=sum(o['r']<o['n'] for o in out),tamper_caught=sum(bool(o['evidence'].get('tamper')) for o in out),
        queries=sum(o['evidence']['probes'] for o in out),solver_calls=len(records))
    save(tag+'-summary.json',summary)
    print(tag,summary,flush=True)
    return out

if __name__=='__main__':
    tested=suite([net(links(g)) for g in graphs],'connected')
    print(next(r for r,g in zip(tested,graphs) if g['id']==954))
