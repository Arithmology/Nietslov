"""When does the surrounding circuit force a particular response?"""
from lib import *
from itertools import product

def test(h,mode):
    n=len(h);R=range(n)
    v={'live':'int'}
    asm=[cmp({'live':1},'>='),cmp({'live':1},'<=',1)]
    for k in range(2):
        for a in R:
            row={f'x{k}{a}{b}':1 for b in R}
            v.update(dict.fromkeys(row,'int'))
            asm.append(cmp(dict(row,live=-1),'=='))
            for b,key in enumerate(row):
                asm.append(cmp({key:1},'>='))
                if h[b]==a:asm.append(cmp({key:1},'=='))
    if mode=='apart':
        for a,b in product(R,repeat=2):
            asm.append(cmp({f'x0{a}{b}':1,f'x1{a}{b}':1},'<=',1))
    spec=dict(variables=v,assumptions=asm,target=cmp({'live':1},'=='))
    what='two responses differing on every input' if mode=='apart' else 'any response'
    return claim(mode+''.join(map(str,h)),spec,f'This return path does not admit {what} without a simultaneous rest.')

def main():
    tags=[(h,m) for n in (2,3) for h in product(range(n),repeat=n) for m in ['single','apart']]
    rec=[];ev=audit([test(*t) for t in tags],rec)
    rows=[]
    for i,(h,m) in enumerate(tags):
        if m=='apart':continue
        n=len(h);R=range(n)
        # Recompute directly with no MILP encoding.
        eligible=[g for g in product(R,repeat=n) if all(h[g[a]]!=a for a in R)]
        pairs=[(g,f) for g,f in product(eligible,repeat=2) if all(x!=y for x,y in zip(g,f))]
        assert bool(eligible)==(ev[i]['status']=='counterexample')
        assert bool(pairs)==(ev[i+1]['status']=='counterexample')
        assert len(eligible)==math.prod(n-h.count(a) for a in R)
        rows.append(dict(return_path=h,number=len(eligible),allowed=eligible,disjoint=pairs[:1]))
    # A physical change persists in each ternary construction from every start.
    for g in ([1,2,0],[2,0,1]):
        assert all(g[i]!=i and g[g[g[i]]]==i for i in range(3))
    save('return-checks.json',rec)
    save('return.json',rows)
    print(collections.Counter((len(r['return_path']),r['number'],bool(r['disjoint'])) for r in rows))
if __name__=='__main__':main()
