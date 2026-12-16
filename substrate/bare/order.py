from itertools import permutations,combinations
import json,subprocess
from pathlib import Path
V=range(6)
G={g['id']:g for g in json.loads(Path('objects.json').read_text())}
C=[];counts={}
def b(co,op,n):return dict(coefficients=co,op=op,rhs=n)
def add(name,txt,z,a,t):C.append(dict(id=name,statement=txt,parameters={'z3':dict(variables=z,assumptions=a,target=t)},stages=[dict(solvers=['z3'])]))
for m in (0,692,694):
 g=G[m]
 pairs=[(i,j) for o in g['orbits'] for i,j in combinations(o,2)]
 counts[m]=sum(all(r[i]==r[j] for i,j in pairs) for r in permutations(V))
 # k is a requested separation of distinct ranks. The k=0 case keeps constraints satisfiable.
 z={f'r{i}':'int' for i in V};z['k']='int'
 a=[b({r:1},op,n) for r in z for op,n in [('>=',0),('<=',1 if r=='k' else 5)]]
 a+=[b({f'r{i}':1,f'r{j}':-1},'==',0) for i,j in pairs]
 for i,j in combinations(V,2):
  d=f't{i}{j}';z[d]='int';a.extend([b({d:1},'>=',0),b({d:1},'<=',1)])
  a.extend([b({f'r{i}':1,f'r{j}':-1,d:6,'k':-1},'>=',0),b({f'r{i}':-1,f'r{j}':1,d:-6,'k':-1},'>=',-6)])
 add(f'order-{m}',f'Graph {m} has no invariant strict order.',z,a,b({'k':1},'==',0))
 if m==0:
  z={f'p{i}':'real' for i in V}
  a=[b({r:1},'>=',0) for r in z]+[b({r:1 for r in z},'==',1)]
  a+=[b({f'p{i}':1,f'p{j}':-1},'==',0) for i,j in pairs]
  for r in z:add(f'weight-{r}',f'The only normalized invariant probability on vertex {r} is one sixth.',z,a,b({r:6},'==',1))
req=dict(version='milfoil/v1',operation='evaluate',claims=C)
run=lambda: json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
r=run()
assert r==run()
assert r['ok']
ev=[x['evidence'][0] for x in r['result']['profiles']['mathematical_possibility']]
assert all(e['details']['assumptions']=='sat' for e in ev)
assert all((e['status']=='counterexample')==(e['claim_id']=='order-694') for e in ev)
print(counts,[(e['claim_id'],e['status']) for e in ev])
Path('order.json').write_text(json.dumps(dict(counts=counts,request=req,evidence=ev),indent=2))
