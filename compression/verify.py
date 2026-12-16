"""Reveal the keys only to the evaluator. Check original wiring and switched execution."""
import itertools,math
from collections import Counter
from source import family,codebook,hide,reveal,neighbor,read,write,next_states
from boxes import policy
from infer import join
from lib import audit,claim,cmp
def lower_bound(boxes):
    # Cover all admissible tables by the maximal products containing them.
    names={f'x{i}':'int' for i in range(len(boxes))}
    asm=[cmp({v:1},'>=') for v in names]
    patterns={tuple(i for i,s in enumerate(boxes) if t in s) for t in set.union(*boxes)}
    for sig in sorted(patterns):asm.append(cmp({f'x{i}':1 for i in sig},'>=',1))
    rec=[]
    ev=audit([claim('cover'+str(k),dict(variables=names,assumptions=asm,target=cmp(dict.fromkeys(names,1),'>=',k)),
       f'Covering every construction with products of independent choices requires at least {k} products.') for k in (144,145)],rec)
    assert [e['status'] for e in ev]==['supported','counterexample']
    assert all(e['details']['assumptions']=='sat' for e in ev)
    write('cover-checks.json',rec)
def main():
    key=codebook(1020261216)
    train=set(map(tuple,read('examples.json')))
    predicted=set(map(tuple,read('predicted.json')))
    truth=set(family())
    assert {reveal(m,key) for m in predicted}==truth
    parts=read('inferred.json')['parts']
    # Compare latent labels with the secret physical ones, up to a relabeling
    # within each half. No such comparisons occur in the inference routine.
    order,codes=key
    for p in parts:
        idx=[order[i] for i in p['fields']]
        assert len({i//4 for i in idx})==1
        for i,k in zip(p['fields'],p['key']):
            assert all(idx[k[codes[i][v]]]%4==v for v in range(4))
    # Every private witness forces its entire product in any minimum cover
    # by maximal products. Products can overlap.
    halves=[]
    for f in read('boxes.json')['factors']:
        rows=[]
        for o in f['orders']:
            rows.append(set(itertools.product(*policy(o))))
        halves.append(rows)
    boxes=[{join(parts,t)for t in itertools.product(x,y)} for x,y in itertools.product(*halves)]
    assert set.union(*boxes)==predicted
    lower_bound(boxes)
    # First factor of A switches between these two maps on alternate visits.
    u=(1,2,2,2);v=(2,0,2,2)
    m1=u+neighbor[1];m2=v+neighbor[1]
    assert m1 in truth and m2 in truth
    overlap=[i for i,b in enumerate(boxes) if {hide(m1,key),hide(m2,key)}<=b]
    assert not overlap
    examples={}
    for name,pair in [('first',(u,u)),('second',(v,v)),('switch',(u,v))]:
        s=(0,2,0);trace=[s]
        for t in range(12):
            j=t%3
            s=next_states((pair[(t//3)%2],neighbor[1]),s)[j]
            trace.append(s)
        outputs=[[i//2 for i in r] for r in trace]
        assert (len(set(map(tuple,outputs)))==1)==(name=='switch')
        examples[name]=dict(states=trace,signals=outputs)
    assert examples['switch']['states'][0]==examples['switch']['states'][6]
    joint_matches=0
    for row in truth:
        for s in itertools.product(range(4),repeat=3):
            assert next_states((row[:4],row[4:]),s)!=[s]*3
            joint_matches+=1
    # Same bytes and tables, opposite physical return path. Check a concrete
    # fixed point exists for every originally accepted machine in this wiring.
    new_wiring=[]
    for row in sorted(truth):
        env=(row[:4],row[4:]),neighbor[::-1],neighbor
        count=sum(all(f[s[i-1]//2][s[i]]==s[i] for i,f in enumerate(env))
                  for s in itertools.product(range(4),repeat=3))
        new_wiring.append(count)
    assert set(new_wiring)=={2}
    reps=Counter((s['n'],s['outcome']) for s in read('replicas.json'))
    write('verification.json',dict(training=len(train),new=len(predicted-train),extra=0,missed=0,
        verified_joint_states=joint_matches,rewired_fixed_points=Counter(new_wiring),physical_fields=order,per_field_symbols=codes,
        example=dict(input0=[u,v],input1=neighbor[1],traces=examples),
        study=[dict(n=n,status=q,runs=c) for (n,q),c in sorted(reps.items())]))
    print(len(predicted-train),len(boxes),joint_matches,reps)
if __name__=='__main__':main()
