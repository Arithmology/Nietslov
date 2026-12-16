"""Finite audit of all anonymous six-place undirected incidence structures."""
from itertools import permutations, combinations
from collections import Counter
import json,subprocess
from pathlib import Path
save=lambda name,v:Path(name+'.json').write_text(json.dumps(v,indent=2))
V=range(6)
E=list(combinations(V,2))
W=list(permutations(V))
mask=[[1<<E.index(tuple(sorted((w[a],w[b])))) for a,b in E] for w in W]
seen=set(); structures=[]; claims=[]
def edge_indices(m):return [i for i in range(len(E)) if m>>i&1]
for m in range(1<<len(E)):
 if m in seen:continue
 edges=edge_indices(m)
 images=[sum(table[e] for e in edges) for table in mask]
 aut=[w for w,q in zip(W,images) if q==m]
 multiplicity=len(set(images))
 assert not (set(images)&seen)
 assert len(aut)*multiplicity==len(W)
 seen.update(images)
 orbits=sorted({tuple(sorted({w[i] for w in aut})) for i in V})
 fixed=[q[0] for q in orbits if len(q)==1]
 # All constraints below are questions asked OF the relation. There is no update rule or score in the object.
 for k in (1,2):
  var={f'x{i}_{a}':'int' for i in V for a in range(k)}
  def bound(co,op,rhs):return dict(coefficients=co,op=op,rhs=rhs)
  ass=[bound({x:1},'>=',0) for x in var]
  ass.extend(bound({f'x{i}_{a}':1 for a in range(k)},'<=',1) for i in V)
  ass.extend(bound({f'x{i}_{a}':1 for i in V},'<=',1) for a in range(k))
  moved=sorted({tuple(sorted((i,w[i]))) for w in aut for i in V if i!=w[i]})
  ass.extend(bound({f'x{i}_{a}':1,f'x{j}_{a}':-1},'==',0) for i,j in moved for a in range(k))
  claims.append(dict(id=f'g{m}_{k}',statement=f'No {k} distinct singleton choices each invariant under every incidence-preserving relabelling of graph {m}.',parameters={'z3':dict(variables=var,assumptions=ass,target=bound({x:1 for x in var},'<=',k-1))},stages=[dict(solvers=['z3'])]))
 structures.append(dict(id=m,edges=[E[i] for i in edges],orbits=orbits,fixed=fixed,automorphisms=len(aut),labelings=multiplicity))
assert len(seen)==1<<len(E)
save('objects',structures)
H=Counter(len(G['fixed']) for G in structures)
print(len(structures),H,flush=True)
for category in [0,1,6]:
 print(next(G for G in structures if len(G['fixed'])==category))
r=[];reads=[]
for i in range(0,len(claims),40):
 req=dict(version='milfoil/v1',operation='evaluate',claims=claims[i:i+40])
 def run():
  x=json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
  if not x['ok']:raise ValueError(x)
  return [row['evidence'][0] for row in x['result']['profiles']['mathematical_possibility']]
 a=run()
 assert a==run()
 reads.extend(a)
 r.append(dict(request=req,evidence=a))
save('milfoil',r)
assert len(reads)==2*len(structures)
for i,G in enumerate(structures):
 for k in [1,2]:
  ev=reads[2*i+k-1]
  assert ev['details']['assumptions']=='sat'
  assert ev['claim_id']==f"g{G['id']}_{k}"
  assert ev['status']==('supported' if len(G['fixed'])<k else 'counterexample')
D=Counter()
for G in structures:D[len(G['fixed'])]+=G['labelings']
report=dict(labeled_total=len(seen),unlabeled_total=len(structures),unlabeled_histogram=H,labeled_histogram=D,claims=len(reads),statuses=Counter(e['status'] for e in reads),repeated_identically=True)
print(report)
save('summary',report)
