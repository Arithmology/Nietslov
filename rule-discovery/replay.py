"""Reissue all standalone Milfoil requests and independently audit the key comparisons."""
import hashlib,sys,collections,milfoil,importlib.metadata
from kernel import load,save,base,distinguish
from milfoil.agent import run as mf

for entry in (base/'frozen.sha256').read_text().splitlines():
    sha,name=entry.split()
    assert hashlib.sha256((base/name).read_bytes()).hexdigest()==sha
counts=collections.Counter();details={}
def evidence(r):
    assert r['ok']
    return r['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
for path in sorted([*base.glob('*-solver.json'),base/'certificates.json']):
    checks=load(path.name);exact=0;outcomes=collections.Counter()
    for rec in checks:
        result=mf(rec['request'])
        raw=rec['response']
        e=evidence(result);old=evidence(raw)
        assert e['status']==old['status'] and e['status'] in ['supported','counterexample']
        exact+=int(result==raw)
        if e['status']=='counterexample':
            spec=rec['request']['claims'][0]['parameters']['z3']
            for ev in (e,old):
                vals={k:int(v) for k,v in ev['counterexample']['assignments'].items()}
                def holds(c):
                    val=sum(vals.get(k,0)*v for k,v in c['coefficients'].items())
                    k=c['rhs']
                    return {'==':val==k,'>=':val>=k,'<=':val<=k}[c['op']]
                assert all(holds(a) for a in spec['assumptions']) and not holds(spec['target'])
        outcomes[e['status']]+=1
    counts.update(outcomes)
    details[path.name]=dict(total=len(checks),identical=exact,**outcomes)
    print(path.name,len(checks),exact,flush=True)
free=load('free.json')
assert free==load('observed-free.json')
for tag in 'AB':
    direct=load(tag+'.json')
    assert free[tag][0]['ordered']==direct['first']
    expected=direct['second']+([[6]*7] if tag=='B' else [])
    assert free[tag][1]['ordered']==expected
    for level in free[tag]:
        assert len({tuple(row[i] for i in level['key']) for row in level['new']})==len(level['new'])
assert free['B'][1]['keys']==[[0,1]]
for i,world in enumerate(load('worlds.json')):
    for r in (load('blind-learned.json')[i],load('observed-transfer.json')['14'][i]):
        assert distinguish(world,r['model']) is None
report=dict(milfoil=milfoil.__version__,solver=importlib.metadata.version('z3-solver'),
            python=sys.version.split()[0],status=dict(counts),files=details,total=sum(counts.values()),
            same_response=sum(d['identical'] for d in details.values()))
save('replay.json',report)
print(report['total'],report['same_response'],counts,flush=True)
