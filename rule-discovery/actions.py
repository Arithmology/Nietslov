"""No numerical operation names, target tables or arithmetic examples are given to the learner."""
from kernel import load,save,run,itertools
from certificates import cmp,certificate,mf
from collections import Counter

def then(x,y):
    return tuple(y[v] for v in x)

def table(actions):
    rank={a:i for i,a in enumerate(actions)}
    return [[rank[then(a,b)] for b in actions] for a in actions]

def actions(model):
    buttons=list(zip(*model['next']))
    found=[tuple(range(len(model['out'])))]
    for p in found:
        for b in buttons:
            c=then(p,b)
            if c not in found:found.append(c)
    return found,sorted(set(found.index(b) for b in buttons)-{0})

def enumerate_maps(t,gens,tag):
    """Ask Milfoil for a map, exclude it, repeat until no further witness exists.
    Constraints on right extension by each generator imply preservation for all words."""
    n=len(t)
    R=range(n)
    def f(i,j):return f'c{i}_{j}'
    vars={f(i,j):'int' for i in R for j in R}
    asm=[cmp({v:1},'>=') for v in vars]
    vars['live']='int'
    asm.extend([cmp({'live':1},'>='),cmp({'live':1},'<=',1),cmp({f(0,0):1,'live':-1},'==')])
    for i in R:asm.append(cmp({**{f(i,j):1 for j in R},'live':-1},'=='))
    for i,g,x,y in itertools.product(R,gens,R,R):
        d=Counter([f(i,x),f(g,y)])
        d[f(t[i][g],t[x][y])]-=1
        asm.append(cmp({k:v for k,v in d.items() if v},'<=',1))
    records=[];found=[]
    while True:
        binding=dict(variables=vars,assumptions=asm[:],target=cmp({'live':1},'=='))
        claim=dict(id=tag+'map'+str(len(found)),statement='No further identity-preserving map respects right extension by every button.',parameters={'z3':binding},stages=[dict(solvers=['z3'])])
        req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
        response=mf(req)
        assert response['ok'],str(response)[:500]
        ev=response['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
        records.append(dict(request=req,response=response))
        if ev['status']=='supported':break
        assert ev['status']=='counterexample',str(ev)[:500]
        vals=ev['counterexample']['assignments']
        h=tuple(next(j for j in R if int(vals[f(i,j)])) for i in R)
        assert h not in found and h[0]==0 and all(h[t[i][j]]==t[h[i]][h[j]] for i in R for j in R)
        found.append(h)
        # Every action is a word in the buttons. Right extension and the
        # fixed identity determine the entire map from its generator images.
        key=gens or [0]
        asm.append(cmp({f(i,h[i]):1 for i in key},'<=',len(key)-1))
    # Order by the images of the buttons, only as a deterministic naming convention.
    found.sort(key=lambda h:tuple(h[g] for g in gens))
    return found,records

def device(last):
    # The unobserved mechanism. Only one wire differs. Start at the node labelled 4.
    return {'start':4,'out':[0,0,1,0,0,0,0],
            'next':[[5,0],[6,1],[last,2],[0,3],[1,4],[2,5],[3,6]]}

def discover(world,tag):
    learned=run(world,load('transplant.json'),True)
    assert learned['ok']
    proof,status=certificate(world,learned['model'],tag)
    assert status=='counterexample'
    a,g=actions(learned['model'])
    first=table(a)
    maps,proofs=enumerate_maps(first,g,tag)
    second=table(maps)
    save(tag+'-solver.json',[proof]+proofs)
    return dict(world=world,learned=learned,generators=g,actions=a,first=first,
                maps=maps,second=second,checks=1+len(proofs))

if __name__=='__main__':
    for tag,last in [('A',4),('B',2)]:
        result=discover(device(last),tag)
        print(tag,result['generators'],result['checks'],result['first'],result['second'],flush=True)
        save(tag+'.json',result)
