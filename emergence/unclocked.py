"""One randomly chosen site acts at a time. Examine every seven-link Boolean circuit."""
from lib import *
from fractions import Fraction as R
import itertools as it
import numpy as np
from nietslov import reachable

def transfer(rule,x,i):
    v=(x>>((i-1)%len(rule)))&1
    return (x & ~(1<<i))|(((rule[i]>>v)&1)<<i)

def graph(rule):
    return [[transfer(rule,x,i) for i in range(len(rule))] for x in range(1<<len(rule))]

def responsive(rule):
    # 01 (binary 1) inverts. 10 (binary 2) copies. No other function of a bit
    # responds to changes at its predecessor.
    F=graph(rule)
    active=[sum(y!=x for y in row) for x,row in enumerate(F)]
    assert len({a%2 for a in active})==1
    assert all(active[y]<=active[x] for x,row in enumerate(F) for y in row)
    least=min(active)
    core={x for x,v in enumerate(active) if v==least}
    if least==1:
        first=min(core);cycle=[];u=first
        while u not in cycle:
            cycle.append(u)
            u,={y for y in F[u] if y!=u}
        assert u==first and set(cycle)==core and len(core)==14
    else:
        assert len(core)==2
        cycle=sorted(core)
    # Backward reachability from the closed core, allowing any positive rates.
    reverse=[[] for row in F]
    for x,row in enumerate(F):
        for y in row:reverse[y].append(x)
    distances=reachable(reverse,core)['distances']
    assert len(distances)==len(F)
    layers=list(collections.Counter(distances).values())
    return dict(rule=rule,least=least,core=cycle,backwards=layers),F

def rest(rule):
    # Test fixed point without marking any site as good or bad.
    name=''.join(map(str,rule))
    n=len(rule);v={'live':'int',**{f'x{i}':'int' for i in range(n)}}
    asm=[cmp({'live':1},'>='),cmp({'live':1},'<=',1)]
    for i,f in enumerate(rule):
        x=f'x{i}';prev=f'x{(i-1)%n}'
        asm.extend([cmp({x:1},'>='),cmp({x:1,'live':-1},'<=')])
        asm.append(cmp({x:1,prev:1 if f==1 else -1,**({'live':-1} if f==1 else {})},'=='))
    return claim('rest'+name,dict(variables=v,assumptions=asm,target=cmp({'live':1},'==')),
                 'No simultaneous assignment can make every site stable.')

def closure(F,core,rec):
    # Each nonempty forward-closed support must include the complete persistent orbit.
    vs={f'z{x}':'int' for x in range(len(F))}
    asm=[cmp({v:1},op,k) for v in vs for op,k in [('>=',0),('<=',1)]]
    asm.append(cmp(dict.fromkeys(vs,1),'>=',1))
    for x,row in enumerate(F):
        for y in sorted(set(row)-{x}):asm.append(cmp({f'z{x}':1,f'z{y}':-1},'<='))
    z=dict(variables=vs,assumptions=asm,target=cmp({f'z{x}':1 for x in core},'==',len(core)))
    ev=check([claim('feedback',z,'Every nonempty closed set of states contains the full cycle.')],rec)[0]
    assert ev['status']=='supported'

def mean_time(F,core,rec):
    vs={f'h{x}':'real' for x in range(len(F))}
    asm=[]
    for x,row in enumerate(F):
        if x in core:
            asm.append(cmp({f'h{x}':1},'=='))
        else:
            d=collections.Counter({f'h{x}':len(row)})
            d.subtract(f'h{y}' for y in row)
            asm.append(cmp({k:v for k,v in d.items() if v},'==',len(row)))
    z=dict(variables=vs,assumptions=asm,target=cmp(dict.fromkeys(vs,1),'=='))
    ev=check([claim('wait',z,'The sum of expected times to return from all states under uniform site selection is zero.')],rec)[0]
    assert ev['status']=='counterexample'
    sol=ev['counterexample']['assignments']
    h=[R(sol[f'h{x}']) for x in range(len(F))]
    assert min(h)==0
    return dict(expected_attempts=list(map(str,h)),maximum=str(max(h)),mean=str(sum(h)/len(h)))

def main():
    all_rules=np.array(list(it.product(range(4),repeat=7)),dtype=np.uint8)
    states=np.arange(128,dtype=np.uint8)
    fixed=np.ones((len(all_rules),len(states)),dtype=bool)
    for i in range(7):
        fixed&=((states>>i)&1)==((all_rules[:,i,None]>>((states>>((i-1)%7))&1))&1)
    histogram=collections.Counter(map(int,fixed.sum(axis=1)))
    assert histogram=={0:64,1:16256,2:64}
    # With a constant anywhere the ring is cut, so all sites settle inductively.
    tests=[];summaries=[];rec=[]
    for rule in it.product([1,2],repeat=7):
        info,F=responsive(rule)
        summaries.append(info);tests.append(rest(rule))
        if rule==(1,)*7:
            closure(F,info['core'],rec)
            clock=info.copy()
            clock.update(mean_time(F,clock['core'],rec))
            clock['updates']=[[i for i,y in enumerate(row) if y!=x] for x,row in enumerate(F)]
    answers=audit(tests,rec)
    assert all(a['status']==('supported' if r['least'] else 'counterexample') for r,a in zip(summaries,answers))
    save('unclocked-checks.json',rec)
    save('unclocked.json',dict(histogram=histogram,clock=clock,responsive=summaries))
    print(histogram,clock['core'],clock['mean'],clock['maximum'])
if __name__=='__main__':main()
