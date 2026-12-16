"""Audit example repairs directly on the empirical pair graph without supplying the six hidden ports."""
import json,subprocess,itertools
from pathlib import Path
load=lambda f:json.loads(Path(f+'.json').read_text())
net=load('learned')
cases=load('cases')
A=sorted(net)
key={u:'x'+u for u in A}
def cmp(d,op,k):return dict(coefficients=d,op=op,rhs=k)
def total(x,op,k):return cmp({key[u]:1 for u in x},op,k)
base=[total([u],op,k) for u in A for op,k in [('>=',0),('<=',1)]]
base+=[total([u,v],'<=',1) for u,v in itertools.combinations(A,2) if v not in net[u]]
base+=[total(A,'==',6)]
C=[]
def check(name,live,include,action='=='):
 constraints=base+[total(live,'==',len(live))]
 C.append(dict(id=name,statement=f'Across all compatible sets of six containing the live tokens, selected count {action} {len(include)}.',parameters={'z3':dict(variables={key[u]:'int' for u in A},assumptions=constraints,target=total(include,action,len(include)))},stages=[dict(solvers=['z3'])]))
a=cases['alias']
check('intact-erasure',a['live'],a['recovered'])
check('spoof-unique',a['spoofed'],a['false_unique'])
check('spoof-true-repair',a['spoofed'],a['recovered'])
for label in ['separate','adjacent']:
 item=cases[label]
 for i,pair in enumerate(item['possible']):
  check(label+'-forced-'+str(i),item['live'],pair)
  check(label+'-excluded-'+str(i),item['live'],pair,'!=')
req=dict(version='milfoil/v1',operation='evaluate',claims=C)
run=lambda:json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
r=run()
if not r['ok']: print(str(r)[:500]);raise RuntimeError('failed')
ev=[it['evidence'][0] for it in r['result']['profiles']['mathematical_possibility']]
print([(x['claim_id'],x['status'],x['details']) for x in ev])
assert all(e['details']['assumptions']=='sat' for e in ev)
assert [e['status'] for e in ev]==['supported','supported','counterexample','supported']+7*['counterexample']
assert r==run()
Path('checks.json').write_text(json.dumps(req))
Path('results.json').write_text(json.dumps(r,indent=2))
