"""Law changes, a false polynomial bound, and an indistinguishable hidden edit."""
from evaluate import *

def footprint():
    a=links(next(g for g in graphs if g['id']==954))
    original=device(net(a))
    seed=sp.zeros(6,1)
    records=[];seen=set()
    def raw(x):
        seen.add(tuple(x))
        return original(x)
    code,_=learn(raw,3,seed,'original',records)
    assert verifier(code,raw,seed) is None
    roots=sorted(set(x[0] for x in seen))
    def outside(x):
        fields=original(x)
        fields[-1][1]+=math.prod(x[0]-k for k in roots)
        return fields
    assert all(original(sp.Matrix(x))==outside(sp.Matrix(x)) for x in seen)
    # This adversary was constructed after seeing the probe set and lies outside
    # the declared degree bound. It defeats the shifted verification grid too.
    fake,_=learn(outside,3,seed,'excess',records)
    assert code==fake and verifier(fake,outside,seed) is None
    value=max(roots)+1
    x=sp.ones(6,1)*value
    err=outside(x)[2]-original(x)[2]
    assert any(err)
    # Revalidate a known interface revision before the next update.
    cases=[]
    src=array(code['map'])*sp.Matrix([2,3])
    for name,pair in [('same',None),('edgeAE',(0,4)),('edgeCD',(2,3))]:
        M=[r[:] for r in a]
        if pair:
            i,j=pair;M[i][j]=M[j][i]=0
        changed=device(net(M))
        bad=verifier(code,changed,seed)
        if bad:
            new,info=learn(changed,3,src,name,records)
            assert verifier(new,changed,src) is None
        else:new=code
        cases.append(dict(name=name,violation=bad,before=len(code['ports']),after=len(new['ports'])))
    # An unobserved mechanism switches. The retained x' is the same in both worlds.
    # x'=y, y'=x or x+y. A live shadow of the dropped coordinate would resolve it.
    v={'a':'int','b':'int','x':'int','hidden':'int'}
    asm=[cmp({'a':1},'==',2),cmp({'b':1},'==',3),cmp({'x':1,'b':-1},'=='),
         cmp({'hidden':1},'>=',0),cmp({'hidden':1},'<=',1)]
    queries=[claim('hidden'+str(i),dict(variables=v,assumptions=asm,target=cmp({'a':1,'hidden':3},'==',i)),
       'The retained observation forces this proposed value of the omitted coordinate.') for i in [2,5]]
    ev=check(queries,records)
    assert all(e['status']=='counterexample' for e in ev)
    save('limits-checks.json',records)
    return dict(changes=cases,off_domain=dict(roots=numbers(roots),observations=len(seen),test=str(value),error=numbers(err)),
                hidden_change=dict(visible=3,possible_hidden=[2,5]))
if __name__=='__main__':
    data=footprint()
    print(data)
    save('limits.json',data)
