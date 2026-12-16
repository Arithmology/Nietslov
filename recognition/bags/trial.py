"""No coordinates or task labels in learner input. Everything is synthetic."""
import itertools as I,random,json,collections
from pathlib import Path
from functools import reduce
from operator import and_
write=lambda name,obj:Path(name+'.json').write_text(json.dumps(obj,indent=2))
# Environment only. Hold out two of three parity classes for subsequent interventions.
r=random.Random(137); V=range(6); L=range(3)
tag=[f'{i:05x}' for i in r.sample(range(2**20),54)]
code=[{pair:tag.pop() for pair in I.product(L,repeat=2)} for i in V]
def emit(q):return tuple(code[i][q[i],q[(i+1)%6]] for i in V)
train=[];test=[]
for q in I.product(L,repeat=6):
 if sum(q)%3: test.append(q)
 else: train.append(r.sample(emit(q),6))
r.shuffle(train); r.shuffle(test)
write('observations',train)
# Learner: no oracle, no port IDs, no equations, no target. Only unordered sets of symbols.
def fit(bags):
 neighbors=collections.defaultdict(set)
 for events in bags:
  for t in events:neighbors[t].update(set(events)-{t})
 return dict(neighbors)
def infer(net,live):
 if any(set(live)-{u}-net[u] for u in live):return set()
 return reduce(and_,(net[u] for u in live))
net=fit(json.loads(Path('observations.json').read_text()))
write('learned',{u:sorted(net[u]) for u in sorted(net)})
# Exhaustively check the empirical relation on all anonymous 6-cliques independently.
def cliques(left,depth):
 if not depth:
  yield ()
  return
 left=set(left)
 for u in sorted(left):
  left.remove(u)
  for c in cliques(left&net[u],depth-1):yield (u,)+c
allbags=set(cliques(net,len(train[0])))
assert allbags=={tuple(sorted(emit(q))) for q in I.product(L,repeat=6)}
# New unseen receiver. Each opaque message routes one packet. Truth never enters fitting or imputation.
route={u:k for k,u in enumerate(r.sample(sorted(net),len(net)))}
def destinations(live):return {route[u] for u in live}
C=collections.Counter(); examples={}; misses=[]
for q in test:
 full=emit(q); goal=destinations(full)
 for i,u in enumerate(full):
  live=set(full)-{u}; repaired=infer(net,live)
  C['one_loss']+=1
  C['correct_without']+=destinations(live)==goal
  C['correct_repaired']+=destinations(live|repaired)==goal
  misses.append((goal,live,u))
  # Intervene on a surviving neighboring report only, changing its shared endpoint.
  shifted=list(q); shifted[i]=(q[i]+1)%3
  changed=emit(shifted)
  spoof=(live-{full[(i-1)%6]})|{changed[(i-1)%6]}
  fake=infer(net,spoof)
  C['false_unique']+=len(fake)==1 and fake!={u}
  C['false_alias_is_valid_elsewhere']+=destinations(spoof|fake)==destinations(changed)
  if not examples:
   examples['alias']=dict(truth=sorted(full),erased=u,live=sorted(live),recovered=sorted(repaired),spoofed=sorted(spoof),false_unique=sorted(fake))
 for i,j in I.combinations(V,2):
  live=set(full)-{full[i],full[j]}
  cand=infer(net,live)
  completions=[(u,v) for u,v in I.combinations(sorted(cand),2) if v in net[u]]
  label='adjacent' if (j-i) in (1,5) else 'separate'
  C[f'{label}_{len(completions)}_completions']+=1
  if label not in examples:examples[label]=dict(live=sorted(live),possible=completions)
sham=[u for goal,live,u in misses];r.shuffle(sham)
C['correct_marginal_shuffle']=sum(destinations(live|{x})==goal for (goal,live,_),x in zip(misses,sham))
sameport=list()
for i in V:
 p=misses[i::6];sham=[v for _,_,v in p]; r.shuffle(sham)
 sameport.extend(destinations(live|{x})==goal for (goal,live,_),x in zip(p,sham))
C['correct_shuffle_within_lost_port']=sum(sameport)
# Negative control: all six occupants shuffled independently, preserving the marginal frequency of every symbol exactly.
columns=list(map(list,zip(*(emit(q) for q in I.product(L,repeat=6) if sum(q)%3==0))))
for col in columns:r.shuffle(col)
null=fit(list(zip(*columns)))
null_counts=collections.Counter(len(infer(null,live)) for _,live,_ in misses)
write('cases',examples)
summary=dict(observations=len(train),tokens=len(net),pairs=sum(map(len,net.values()))//2,heldout=len(test),cliques=len(allbags),interventions=dict(C),shuffled_control_candidate_counts=null_counts)
print(summary,examples)
write('summary',summary)
