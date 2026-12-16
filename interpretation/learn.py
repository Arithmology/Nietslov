"""Search by recombining observed pieces. No map, cycle or fixed arity model."""
from itertools import product,combinations
from collections import Counter,defaultdict
from math import prod
from milfoil.agent import run
from space import derive

def distinguish(info,compatible):
    parts=[tuple(frozenset(info['questions'][j])for j in sys)for sys in info['systems']]
    items=sorted(set().union(*parts[0]))
    def yes(k,a,b):return not any({a,b}<=g for g in parts[k])
    ids=list(range(len(parts)));log=[]
    while len(ids)>1:
        tests={};queries={}
        for a,b in combinations(items,2):
            if len({yes(k,a,b) for k in ids})==1:continue
            label=f'p{a:02d}q{b:02d}'
            tests[label]=dict(cost=1,likelihoods={f's{k}':{'yes':int(yes(k,a,b)),'no':int(not yes(k,a,b))}for k in ids})
            queries[label]=(a,b)
        assert tests
        req=dict(version='milfoil/v1',operation='investigate',
                 prior={f's{k}':1/len(ids)for k in ids},cost_unit='probe',tests=tests)
        result=run(req);assert result['ok'],str(result)[:300]
        best=result['result']['ranking'][0]
        a,b=queries[best['test']]
        ans=compatible(a,b)
        ids=[k for k in ids if yes(k,a,b)==ans]
        log.append(dict(request=req,evidence=result['result'],query=[a,b],answer=ans,remaining=ids))
    assert ids
    return ids[0],log

def separate(S,info,goal,trial):
    # A true product split cannot cut an irreducible positive conservation law.
    U=frozenset().union(*S)
    comp={frozenset([a])for a in U}
    for law in info['laws']:
        y={i for i,w in enumerate(law['weights'])if w}
        H={r for r in comp if y&r}
        comp=(comp-H)|{frozenset().union(*H)}
    B=sorted(comp,key=min)
    byquery=defaultdict(set);pool=set();Sset=set(S)
    for bits in product(range(2),repeat=len(B)-1):
        a=B[0].union(*(t for b,t in zip(bits,B[1:]) if b))
        if a==U:continue
        X={x&a for x in S};V={x-a for x in S}
        pool.add(a)
        for x,y in product(X,V):
            if x|y not in Sset:byquery[x|y].add(a)
    cuts=sorted(pool,key=lambda g:sorted(g))
    hits=Counter(t for r in S for k in (2,3)for t in combinations(sorted(r),k))
    singles=Counter(a for r in S for a in r)
    def score(w):
        return tuple(sum(prod(singles[a]for a in t)for t in combinations(sorted(w),k)if not hits[t]) for k in (2,3))
    ranks={w:score(w)for w in byquery}
    log=[];answers={}
    def ask(w,stage,exclude=()):
        if w in Sset:return True
        if w not in answers:
            answers[w]=trial(w)
            log.append(dict(stage=stage,bag=sorted(w),accepted=answers[w],
                 separates=sorted(cuts.index(t) for t in exclude)))
        return answers[w]
    while len(pool)>1:
        opts=[]
        for w,groups in byquery.items():
            n=len(groups&pool)
            if n:opts.append((tuple(q*n for q in ranks[w]),n,tuple(sorted(w))))
        if not opts:break
        w=frozenset(max(opts)[2])
        group=byquery.pop(w)
        if not ask(w,'swap',group):pool-=group
    if len(pool)!=1:return None,dict(blocks=len(B),remaining=len(pool),trials=log)
    m,=pool
    guess=[]
    for a in [m,U-m]:
        base=S[0]-a
        X={x&a for x in S}
        pos=X.copy()
        for z in sorted({w&a for w in goal}-X,key=sorted):
            if ask(z|base,'complete'):pos.add(z)
        guess.append(pos)
    predicted={x|y for x,y in product(*guess)}
    if any((w in predicted)!=v for w,v in answers.items()):predicted=None
    return predicted,dict(components=[sorted(t)for t in B],cuts=[sorted(t)for t in cuts],split=cuts.index(m),
        trials=log,dimensions=[len(p)for p in guess])
