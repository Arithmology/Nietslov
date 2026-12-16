"""Finite audit of the archived recognition clocks under ordinary autonomous feedback."""
import hashlib, json, pathlib, collections, itertools, subprocess
P=pathlib.Path
dump=lambda name,x:P(name+'.json').write_text(json.dumps(x,indent=2))
def read(n):
 p=raw[str(n)]['program'];ident={tuple(w):i for i,w in enumerate(p['settings'])};m=len(ident)
 rows=[tuple(ident[tuple(v)] for v in row) for row in p['external']]
 A=sorted(set(rows),key=lambda row:-len(set(row)))
 assert len(A)==2 and len(set(A[0]))==m and len(set(A[1]))<m
 b=tuple(A.index(r) for r in rows)
 def connect(mask):
  return [p['successors'][q]*m+A[r][j] for q,r in enumerate(mask) for j in range(m)]
 return m,b,connect
def analyze(f):
 seen=set();cycles=[]
 for k in range(len(f)):
  path={}
  while k not in seen:
   path[k]=len(path);seen.add(k);k=f[k]
  if k in path:cycles.append(list(path)[path[k]:])
 return {i for cycle in cycles for i in cycle},cycles
def cmp(d,op,k=0):return dict(coefficients=d,op=op,rhs=k)
def circulation(n,f,g):
 # A nonnegative invariant probability can charge exactly the union of directed cycles.
 # No recurrence calculation, cycle list, preferred phase, or supplied objective in this claim.
 v={i:f'p{i}' for i in range(len(f))}
 asm=[cmp({v[i]:1},'>=') for i in v]+[cmp(dict.fromkeys(v.values(),1),'==',1)]
 pred=collections.defaultdict(list)
 for i,j in enumerate(f):pred[j].append(i)
 for j in v:
  d=collections.Counter({v[j]:1})
  d.subtract(v[i] for i in pred[j])
  if any(d.values()): asm.append(cmp({k:x for k,x in d.items() if x},'=='))
 target=cmp({v[i]:1 for i in v if f[i]!=g[i]},'==')
 claim=dict(id='clock'+str(n),statement='Every stationary probability of the intact feedback loop places zero mass on transitions affected by pulse erasure.',parameters={'z3':dict(variables={x:'real' for x in v.values()},assumptions=asm,target=target)},stages=[dict(solvers=['z3'])])
 req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
 def run():
  x=json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
  if not x['ok']:raise ValueError(x)
  return x['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
 e=run();print(n,e['status'],e['details'],flush=True)
 assert run()==e
 dump('check-'+str(n),dict(request=req,evidence=e))
 return e
raw=json.loads(P('clock-programs.json').read_text())
main={}
for n in sorted(map(int,raw)):
 m,b,connect=read(n)
 f=connect(b);g=connect([0]*len(b))
 D={i for i,j in enumerate(f) if j!=g[i]}
 R,C=analyze(f);S,T=analyze(g)
 unchanged=[c for c in C if not set(c)&D]
 reached=set(D)
 while True:
  extra={i for i,j in enumerate(f) if j in reached}-reached
  if not extra:break
  reached.update(extra)
 row=dict(joint=len(f),changed=len(D),recurrent=len(R),recurrent_changed=len(R&D),cycles=len(C),periods=dict(collections.Counter(map(len,C))),old_cycles_retained=len(unchanged),erased_recurrent=len(S),erased_cycles=len(T),erased_periods=dict(collections.Counter(map(len,T))),starts_eventually_different=len(reached))
 if n in [3,5,7]:
  ev=circulation(n,f,g)
  assert ev['details']['assumptions']=='sat' and ev['status']==('counterexample' if R&D else 'supported')
  row['milfoil_no_stationary_pulse']=ev['status']
 if n==7:
  records=[]
  for d in itertools.product(range(2),repeat=len(b)):
   h=connect(d);U,L=analyze(h)
   records.append(dict(bitmask=''.join(map(str,d)),recurrent=len(U),cycles=len(L),clock_states_in_recurrence=len({i//m for i in U}),all_old_cycles_intact=all(h[i]==f[i] for i in R)))
  row['original_bitmask']=''.join(map(str,b))
  row['rewirings']=len(records)
  row['rewirings_all_old_cycles_intact']=sum(x['all_old_cycles_intact'] for x in records)
  row['rewirings_all_clock_states_recur']=sum(x['clock_states_in_recurrence']==len(b) for x in records)
  dump('rewirings',records)
  dump('edges',dict(intact=f,erased=g,difference=sorted(D),original_cycles=C,erased_cycles=T))
 main[n]=row
print(main[7])
dump('summary',main)
