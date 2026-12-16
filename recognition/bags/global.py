"""Global single-erasure at-most-one theorem on an anonymous co-occurrence graph.
Run trial.py, then this. Optional regeneration of graph isomorphisms via orbits.py (NetworkX).
The first attempt on an unsplit integer problem timed out in Z3.
"""
import json,itertools,subprocess
from pathlib import Path
load=lambda f:json.loads(Path(f+'.json').read_text())
net=load('learned')
orbits=load('orbits')
types={}
for a,b in itertools.combinations(sorted(net),2):
 i,mapping=orbits[a+' '+b]
 S=set(net[a])&set(net[b])
 U=types.setdefault(i,set(mapping.values()))
 assert set(mapping)==S and len(U)==len(S) and set(mapping.values())==U
 assert all((v in net[u])==(mapping[v] in net[mapping[u]]) for u,v in itertools.combinations(S,2))
def total(x,op,k):return dict(coefficients={'x'+u:1 for u in x},op=op,rhs=k)
C=[]
for i,U in types.items():
 A=sorted(U)
 ass=[total([u],op,k) for u in A for op,k in [('>=',0),('<=',1)]]
 ass+=[total([u,v],'<=',1) for u,v in itertools.combinations(A,2) if v not in net[u]]
 # The first-pair formulation is slow on the two largest cases. Add redundant
 # at-most-one inequalities for verified independent subsets to tighten the relaxation.
 colors={}
 while len(colors)<len(A):
  near=lambda v:{colors[w] for w in net[v] if w in colors}
  v=max((x for x in A if x not in colors),key=lambda x:(len(near(x)),len(set(net[x]) & U)))
  colors[v]=min(set(range(len(A)))-near(v))
 for c in set(colors.values()):
  B=[v for v in A if colors[v]==c]
  assert all(b not in net[a] for a,b in itertools.combinations(B,2))
  ass.append(total(B,'<=',1))
 print(i,len(set(colors.values())))
 z={'x'+u:'int' for u in A}
 for k in (4,3):
  C.append(dict(id=f'class-{i}-at-most-{k}',statement=f'Common neighbors, type {i}. At most {k} compatible tokens could accompany both alternatives.',parameters={'z3':dict(variables=z,assumptions=ass,target=total(A,'<=',k))},stages=[dict(solvers=['z3'])]))
req=dict(version='milfoil/v1',operation='evaluate',claims=C)
run=lambda:json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
r=run()
if not r['ok']: print(str(r)[:500]);raise RuntimeError('failed')
ev=[it['evidence'][0] for it in r['result']['profiles']['mathematical_possibility']]
print([(x['claim_id'],x['status'],x['details']) for x in ev])
assert all(e['status']=='supported' for e in ev[::2]) and any(e['status']=='counterexample' for e in ev[1::2])
assert r==run()
Path('global-input.json').write_text(json.dumps(req))
Path('global-result.json').write_text(json.dumps(r,indent=2))
