"""One physical wiring transposition at a time. The source remains untouched."""
exec(open('audit.py').read().split('main={}')[0])
m,b,F=read(7);f=F(b);g=F([0]*len(b))
W=[tuple(w) for w in raw['7']['program']['settings']];I={x:i for i,x in enumerate(W)}
counter=collections.Counter();coverage=collections.Counter(); rows=[]
for slot in [0,1]:
 alphabet=sorted({w[slot] for w in W})
 for a,v in itertools.combinations(alphabet,2):
  def wire(j):
   z=list(W[j%m]);z[slot]={a:v,v:a}.get(z[slot],z[slot]);return j//m*m+I[tuple(z)]
  h=list(map(wire,f));j=list(map(wire,g));D={k for k in range(len(h)) if h[k]!=j[k]}
  R,C=analyze(h);S,T=analyze(j)
  counter.update(R&D)
  coverage.update(R)
  rows.append(dict(slot=slot,swap=(a,v),recurrent=sorted(R),affected=sorted(R&D),cycles=len(C),changed_cycles=[c for c in C if set(c)&D]))
summary=dict(interventions=len(rows),with_recurrent_pulse=sum(bool(row['affected']) for row in rows),changed_covered=len(counter),joint_covered=len(coverage),frequency=dict(counter),min_joint_coverage=min(coverage.values()))
print(summary,flush=True)
dump('wire-summary',summary)
dump('wires',rows)
def probe_bound(k):
 names=[f'w{i}' for i in range(len(rows))]
 patterns={tuple(j for j,r in enumerate(rows) if q in r['recurrent']) for q in range(len(f))}
 asm=[cmp({v:1},'>=') for v in names]+[cmp({names[j]:1 for j in p},'>=',1) for p in sorted(patterns)]
 claim=dict(id='bound'+str(k),statement=f'At least {k} transpositions needed to put every state on a recurrent trajectory somewhere.',parameters={'z3':dict(variables={x:'int' for x in names},assumptions=asm,target=cmp(dict.fromkeys(names,1),'>=',k))},stages=[dict(solvers=['z3'])])
 req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
 def run():
  x=json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
  if not x['ok']:raise ValueError(x)
  return x['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
 e=run();print(k,e['status'],e['details'],flush=True)
 assert run()==e
 dump('wire-bound-'+str(k),dict(request=req,evidence=e))
 if e['status']=='supported':return []
 assert e['status']=='counterexample'
 sel=[j for j,z in enumerate(names) if int(e['counterexample']['assignments'].get(z,'0'))]
 assert len(sel)<k and set().union(*(set(rows[j]['recurrent']) for j in sel))==set(range(len(f)))
 return sel
for k in range(7,44):
 sel=probe_bound(k)
 if sel:
  assert len(sel)==k-1
  print(sel)
  summary.update(minimum=len(sel),witness=sel)
  dump('wire-summary',summary)
  break
