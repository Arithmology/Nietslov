exec(open('audit.py').read().split('main={}')[0])
m,b,F=read(7);f=F(b);g=F([0]*len(b))
W=[tuple(w) for w in raw['7']['program']['settings']];I={x:i for i,x in enumerate(W)}
rows=json.loads(P('wires.json').read_text())
def wiring(row):
 slot=row['slot'];a,v=row['swap']
 def wire(j):
  z=list(W[j%m]);z[slot]={a:v,v:a}.get(z[slot],z[slot]);return j//m*m+I[tuple(z)]
 return list(map(wire,f))
Fs=list(map(wiring,rows))
classes=[{q*m+j for q in c for j in range(m)} for c in raw['7']['program']['cycles']]
def full(ids):
 for desired in reversed(classes):
  s={min(desired)}
  while 1:
   d=s|{Fs[i][x] for i in ids for x in s}
   if d==s:break
   s=d
  if s!=desired:return False
  s={min(desired)}
  while 1:
   d=s|{x for x in desired if any(Fs[i][x] in s for i in ids)}
   if d==s:break
   s=d
  if s!=desired:return False
 return True
assert full(range(42))
for n in [1,2,3,4,5]:
 witness=next((group for group in itertools.combinations(range(42),n) if full(group)),None)
 print(n,witness,flush=True)
 if witness:break
# Observation of one-step consequences under all independent, equally likely switches.
keys=[]
for v in range(m):
 received=[]
 for i in witness:
  row=rows[i];slot=row['slot'];a,c=row['swap'];w=list(W[v])
  w[slot]={a:c,c:a}.get(w[slot],w[slot])
  received.append(I[tuple(w)])
 keys.append(sorted(received))
print('distributions',len(set(map(tuple,keys))))
# Test that no clock orbit containing pulses can avoid pulse events at stationarity.
out=[]
for k,group in enumerate(classes):
 names={i:f'p{i}' for i in sorted(group)}
 assumptions=[cmp({v:1},op,k0) for v in names.values() for op,k0 in [('>=',0),('<=',1)]]+[cmp(dict.fromkeys(names.values(),1),'>=',1)]
 for i in names:
  for j in sorted({Fs[a][i] for a in witness}-{i}):
   assumptions.append(cmp({names[i]:1,names[j]:-1},'<='))
 claim=dict(id='orbit'+str(k),statement='Every nonempty forward-closed subset of this orbit contains all its joint states.',parameters={'z3':dict(variables={x:'int' for x in names.values()},assumptions=assumptions,target=cmp(dict.fromkeys(names.values(),1),'==',len(names)))},stages=[dict(solvers=['z3'])])
 req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
 def run():
  x=json.loads(subprocess.check_output(['milfoil','agent'],input=json.dumps(req),text=True))
  if not x['ok']:raise ValueError(x)
  return x['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
 e=run();print(k,e['status'],e['details'],flush=True)
 assert run()==e
 dump('support-'+str(k),dict(request=req,evidence=e));out.append(e['status'])
dump('switch-summary',dict(component_sizes=list(map(len,classes)),minimum=len(witness),controls=witness,distribution_count=len(set(map(tuple,keys))),milfoil=out))
