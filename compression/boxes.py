"""Find the maximal Cartesian products first. Ask for a rank only afterwards."""
from itertools import product, permutations, combinations
from collections import Counter
import math
from lib import get,save,claim,cmp,audit
from infer import decode,join
def maximal(rows):
    # No graph, root or rank information. Accept only if every independent
    # choice of one symbol per field stays in the relation.
    n=len(next(iter(rows)))
    choices=[tuple(i for i in range(n) if b>>i&1) for b in range(1,1<<n)]
    sound={box for box in product(choices,repeat=n) if
        math.prod(map(len,box))<=len(rows) and all(t in rows for t in product(*box))}
    extendible=set()
    for box in sound:
        for i,col in enumerate(box):
            if len(col)>1:
                for v in col:
                    extendible.add(box[:i]+(tuple(u for u in col if u!=v),)+box[i+1:])
    assert extendible<=sound
    return len(sound),sorted(sound-extendible)
def ask_order(b,tag):
    n=len(b);v={f'd{i}':'int' for i in range(n)}
    asm=[cmp({x:1},op,k) for x in v for op,k in [('>=',0),('<=',n-1)]]
    for i,opts in enumerate(b):
        for j in opts:
            if i!=j:asm.append(cmp({f'd{i}':1,f'd{j}':-1},'>=',1))
    return claim('order'+tag,dict(variables=v,assumptions=asm,target=cmp(dict.fromkeys(v,1),'==')),
       'Every bounded integer labeling that decreases on all changes assigns zero everywhere.')
def policy(order):
    return tuple(tuple(sorted(order[:max(1,order.index(i))])) for i in range(len(order)))
def order_from(ev):
    sol=ev['counterexample']['assignments']
    p=tuple(sorted(range(4),key=lambda j:int(sol[f'd{j}'])))
    assert [int(sol[f'd{j}']) for j in p]==list(range(4))
    return p
def run():
    data=get('predicted.json');parts=get('inferred.json')['parts']
    rows=[{decode([t[i] for i in part['fields']],part['key']) for t in data} for part in parts]
    assert len(data)==math.prod(map(len,rows))
    rec=[];reports=[];covers=[]
    for i,L in enumerate(rows):
        total,boxes=maximal(L)
        ev=audit([ask_order(b,f'a{i}b{j}') for j,b in enumerate(boxes)],rec)
        orders=list(map(order_from,ev))
        assert all(policy(o)==b for o,b in zip(orders,boxes))
        covers.append([set(product(*b)) for b in boxes])
        assert set.union(*covers[-1])==L
        reports.append(dict(sound=total,maximal=boxes,orders=orders))
    counts=Counter(join(parts,t) for x,y in product(*covers) for t in product(x,y))
    assert set(counts)==set(map(tuple,data))
    unique=Counter()
    for i,(x,y) in enumerate(product(*covers)):
        unique[i]=sum(counts[join(parts,t)]==1 for t in product(x,y))
    assert set(unique.values())=={1}
    result=dict(factors=reports,total=len(unique),multiplicity=Counter(counts.values()),private_per_box=1)
    save('boxes.json',result);save('orders-checks.json',rec)
    print([(a['sound'],len(a['maximal'])) for a in reports],result['multiplicity'])
if __name__=='__main__':run()
