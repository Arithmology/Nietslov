"""Prove concentration for arbitrary changes and mixtures of the next transition."""
from lib import get,save,claim,cmp,audit
from itertools import product,combinations
from collections import Counter

def flow(b,root,horizon,label):
    # A nonnegative unit flow through the layered relation allows splitting,
    # arbitrary dependence on the past, and nondeterministic path choices.
    n=len(b)
    edges={(t,i,j):f'x{t}a{i}b{j}' for t in range(horizon) for i,col in enumerate(b) for j in col}
    asm=[cmp({v:1},'>=') for v in edges.values()]
    asm.append(cmp({v:1 for (t,i,j),v in edges.items() if t==0},'==',1))
    for k in range(1,horizon):
        for a in range(n):
            d={v:1 for (t,i,j),v in edges.items() if t==k-1 and j==a}
            d.update({v:-1 for (t,i,j),v in edges.items() if t==k and i==a})
            asm.append(cmp(d,'=='))
    target=cmp({v:1 for (t,i,j),v in edges.items() if t==horizon-1 and j==root},'==',1)
    return claim(label,dict(variables=dict.fromkeys(edges.values(),'real'),assumptions=asm,target=target),
           f'All mass reaches state {root} after {horizon} visits for every allocation along these edges.')

def bad_static(b):
    def stable(t):
        endpoints={t[t[t[i]]] for i in range(len(t))}
        return len(endpoints)==1 and {t[e] for e in endpoints}==endpoints and next(iter(endpoints)) in (0,2)
    return next(t for t in product(*b) if not stable(t))
def switched(b):
    reach=set(range(len(b)))
    for k in range(len(b)-1):reach={j for i in reach for j in b[i]}
    return len(reach)==1
def run():
    data=get('boxes.json')
    # Both inferred factors have exactly the same numerical alphabet after decoding.
    a,c=data['factors']
    assert a==c
    tests=[];expect=[];damages=[]
    for j,(b,o) in enumerate(zip(a['maximal'],a['orders'])):
        for t in [3,2]:
            tests.append(flow(b,o[0],t,f'box{j}h{t}'));expect.append(t==3)
        for i,k in product(range(4),repeat=2):
            if k in b[i]:continue
            y=[list(t) for t in b];y[i].append(k)
            bad=bad_static(y);assert bad[i]==k
            damages.append(dict(order=o,source=i,addition=k,static_failure=bad))
            tests.append(flow(y,o[0],3,f'expand{j}row{i}to{k}'));expect.append(False)
    rec=[];ev=audit(tests,rec)
    assert all(e['details']['assumptions']=='sat' and (e['status']=='supported')==q for e,q in zip(ev,expect))
    # Compare every unordered pair to the result of unrestricted switching.
    covers=[set(product(*b)) for b in a['maximal']]
    rows=sorted(set.union(*covers));pairs=Counter()
    for x,y in combinations(rows,2):
        b=[set(z) for z in zip(x,y)]
        shared=any({x,y}<=s for s in covers)
        assert shared==switched(b)
        common=x[x[x[0]]]==y[y[y[0]]]
        pairs['safe' if shared else 'same_root_unsafe' if common else 'other_root']+=1
    save('flow-checks.json',rec)
    save('flow.json',dict(pairs=pairs,edits=damages,counts=Counter(e['status'] for e in ev)))
    print(len(ev),pairs,len(damages))
if __name__=='__main__':run()
