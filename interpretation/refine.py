"""Grow joint tests on local trials only. Test their expressive limit exactly."""
from lib import get,save,cmp,claim,audit
from space import binary
from itertools import combinations,product
from fractions import Fraction
from collections import Counter

def pieces(w,d):
    return {frozenset(s)for s in combinations(sorted(w),d)}
def grow(pos,candidates):
    remain=set(candidates);stages=[]
    for d in range(1,max(map(len,candidates))+1):
        possible=set().union(*(pieces(t,d) for t in pos))
        new=set().union(*(pieces(t,d) for t in remain-pos))-possible
        remain={t for t in remain if not any(w<=t for w in new)}
        stages.append((new,remain))
        if remain==pos:return stages
    raise AssertionError('no separating fragment')
def signed_span(pos,t,label):
    # Can any quadratic equality distinguish this failed local assignment?
    # Seek a signed interpolation by matching all constant, singleton and pair moments.
    terms=sorted(set().union(*(pieces(u,d) for u in set(pos)|{t} for d in range(3))),key=lambda f:(len(f),sorted(f)))
    names=[f'w{i}'for i in range(len(pos))]
    asm=[cmp({names[i]:1 for i,u in enumerate(pos) if s<=u},'==',int(s<=t)) for s in terms]
    return claim(label,dict(variables=dict.fromkeys(names,'real'),assumptions=asm,target=cmp(dict.fromkeys(names,1),'==')),
      'No signed combination of observed good parts reproduces all moments through order two of this rejected part.')
def main():
    observations=list(map(frozenset,get('observations.json')['loop']))
    L=get('learned.json')['loop']['laws']
    G=set(binary([(law['weights'],law['total']) for law in L],len(L[0]['weights'])))
    probes=get('probes.json')['behavior']
    U=frozenset().union(*observations)
    A=frozenset(probes['cuts'][probes['split']])
    tested=observations+[frozenset(q['bag'])for q in probes['trials']if q['accepted']]
    results=[];fragments=[];tests=[];targets=[];records=[]
    # No held-out record or physical codebook is available here.
    for j,side in enumerate((A,U-A)):
        candidates={s&side for s in G};pos={s&side for s in tested}
        assert candidates==pos|{frozenset(q['bag'])&side for q in probes['trials']if q['stage']=='complete'}
        stages=grow(pos,candidates)
        assert len(stages)==3
        targets.append(sorted(stages[1][1]-pos,key=sorted))
        ordered=sorted(pos,key=sorted)
        for i,t in enumerate(targets[j]):tests.append(signed_span(ordered,t,f'span{j}p{i}'))
        results.append(dict(total=len(candidates),positive=[sorted(s)for s in ordered],
            counts=[len(c)for _,c in stages],survivors_after_pairs=[sorted(s)for s in targets[j]]))
        fragments.extend(sorted(set.union(*(a for a,_ in stages)),key=lambda t:(len(t),sorted(t))))
    evidence=audit(tests,records)
    assert all(e['status']=='counterexample' for e in evidence)
    summary=[]
    for e in evidence:
        sol=e['counterexample']['assignments']
        summary.append({k:v for k,v in sol.items() if Fraction(v)})
    fragments=sorted(fragments,key=lambda t:(len(t),sorted(t)))
    trace=[];current=G
    for d in sorted({len(w) for w in fragments}):
        current={s for s in current if not any(w<=s for w in fragments if len(w)==d)}
        trace.append(dict(order=d,remaining=len(current)))
    private=Counter()
    for s in G-current:
        violated=[j for j,w in enumerate(fragments) if w<=s]
        if len(violated)==1:private[violated[0]]+=1
    assert len(private)==len(fragments)
    for w in fragments:
        assert all(any(v<=s for s in current)for v in pieces(w,len(w)-1))
    # Compare only after fitting the fragment rules.
    assert current==set(map(frozenset,get('predicted.json')['loop']))
    save('degree-checks.json',records)
    save('joint.json',dict(factors=results,fragments=[sorted(t)for t in fragments],trace=trace,
         exclusive_rejections=[private[j]for j in range(len(fragments))],signed_witnesses=summary))
    print(trace,[len(v)for v in summary],len(current))
if __name__=='__main__':main()
