"""Ask Milfoil for all possible held responses, with no reference component."""
from lib import *
from itertools import product
from replacement import A,B,graph,graph_batch
import numpy as np

def candidates():
    # r[i,b] is site i's eventual output at held input b. All sites locally settle.
    # live=1 rules out a simultaneous rest. live=0 keeps every premise satisfiable.
    variables={f'r{i}{b}':'int' for i in range(3) for b in (0,1)}
    variables['live']='int'
    asm=[cmp({v:1},op,k) for v in variables for op,k in [('>=',0),('<=',1)]]
    for x in product((0,1),repeat=3):
        # At least one output must differ from its own held response.
        expr={f'r{i}{x[i-1]}':1-2*x[i] for i in range(3)}
        asm.append(cmp(dict(expr,live=-1),'>=',-sum(x)))
    claims=[];tags=[]
    for left,right in product(('00','01','10','11'),repeat=2):
        env=[cmp({f'r{i}{b}':1},'==',int(v)) for i,r in enumerate((left,right),1) for b,v in enumerate(r)]
        # Existence queries, all targets are impossibility statements.
        for hypothesis in ('00','01','10','11'):
            hyp=[cmp({f'r0{b}':1},'==',int(v)) for b,v in enumerate(hypothesis)]
            z=dict(variables=variables,assumptions=asm+env+hyp,target=cmp({'live':1},'=='))
            claims.append(claim('rest'+left+right+hypothesis,z,
                f'With held responses {hypothesis}, {left}, {right}, a simultaneous rest exists.'))
            tags.append((left,right,hypothesis))
    return claims,tags

def trap(name,rule,quiet):
    # A finite terminal component can be found by seeking a nonempty support
    # closed under *all* updates which contains no fixed point.
    F=graph(rule);N=len(F)
    names={f'x{i}':'int' for i in range(N)}
    asm=[cmp({v:1},op,k) for v in names for op,k in [('>=',0),('<=',1)]]
    fixed=[i for i,row in enumerate(F) if set(row)=={i}]
    for i,row in enumerate(F):
        for j in sorted(set(row)-{i}):
            asm.append(cmp({f'x{i}':1,f'x{j}':-1},'<='))
    for i in fixed:asm.append(cmp({f'x{i}':1},'=='))
    z=dict(variables=names,assumptions=asm,target=cmp(dict.fromkeys(names,1),'=='))
    assert bool(fixed)==quiet
    return claim(name,z,'Every nonempty forward-closed set contains a fixed point.')

def main():
    rec=[];cases,tags=candidates()
    answers=audit(cases,rec)
    allowed=collections.defaultdict(list)
    for (a,b,r),e in zip(tags,answers):
        assert e['details']['assumptions']=='sat'
        if e['status']=='counterexample':allowed[a+' '+b].append(r)
    assert dict(allowed)=={'01 01':['10'],'10 10':['10'],'10 01':['01'],'01 10':['01']}
    data=get('replacement.json')
    changes=[('original',A,False),('fast',data['fast'],False)]
    for e in data['erasures']:
        r=[list(x) for x in A];a=e['input'];v=e['before'];r[a][v]=v
        changes.append((f'block{a}{v}',r,e['outcome']=='rest'))
    ev=audit([trap(*items) for items in changes],rec)
    assert all((e['status']=='supported')==q for (k,r,q),e in zip(changes,ev))
    save('necessity-checks.json',rec)
    save('necessity.json',dict(allowed=allowed,all_other_pairs=[],halts={k:q for k,r,q in changes}))
    print(dict(allowed),len(answers)+len(ev))
if __name__=='__main__':main()
