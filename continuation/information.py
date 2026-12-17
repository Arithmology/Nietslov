"""How much of a hidden wire change is available in one display?"""
from lib import *
from fractions import Fraction as Q
def compare(cases,weights):
    tests={};expected={}
    weights={k:Q(v,sum(weights.values()))for k,v in weights.items()}
    for name,laws in cases.items():
        labels=list(laws);outputs=sorted(set().union(*laws.values()))
        likelihood={label:{v:Q(values.count(v),len(values))for v in outputs} for label,values in laws.items()}
        mass={z:sum(weights[s]*likelihood[s][z]for s in labels)for z in outputs}
        expected[name]=sum(float(weights[s]*v)*math.log2(v/mass[z])for s in labels for z,v in likelihood[s].items()if v)
        tests[name]=dict(cost=1,likelihoods={s:{z:float(v)for z,v in row.items()}for s,row in likelihood.items()})
    req=dict(version='milfoil/v1',operation='investigate',
             prior={k:float(v)for k,v in weights.items()},cost_unit='reading',tests=tests)
    out=run(req);assert out['ok'],str(out)[:400]
    ev=out['result']
    assert ev['conflict']is None
    bits={v['test']:v['bits_per_cost']for v in ev['ranking']}
    assert set(bits)==set(expected)
    assert all(math.isclose(v,expected[k],abs_tol=1e-10)for k,v in bits.items())
    return dict(request=req,evidence=ev),bits
from number import Field
from audit import flip
def design():
    graph=next(g for g in get('networks.json')if g['id']==954)
    F=Field(d=1,c=1,p=0)
    X=F.zero()
    for _ in range(4):X=F.step(graph['edges'],X)
    choices={'same':graph['edges']}
    for i,j in itertools.combinations(range(6),2):choices[f'e{i}{j}']=flip(graph['edges'],(i,j))
    runs={}
    for name,G in choices.items():
        w=X
        trace=[]
        for _ in range(3):
            w=F.step(G,w)
            trace.append(tuple(x[0]for x in w))
        runs[name]=trace
    readings={'oldAD':[0,3],'all':list(range(6)),'onlyA':[0],'omitted':[1,2,4,5]}
    records=[];history=[]
    for tick in range(3):
        tests={};groups={}
        for test,ids in readings.items():
            vals={name:tuple(path[tick][i]for i in ids)for name,path in runs.items()}
            key={x:'s'+str(j)for j,x in enumerate(sorted(set(vals.values())))}
            tests[test]={name:[key[v]]for name,v in vals.items()}
            groups[test]=len(key)
        for skew in [1,15]:
            weights={name:skew if name=='same'else 1 for name in runs}
            rec,bits=compare(tests,weights)
            history.append(dict(update=tick+1,weight=skew,classes=groups,bits=bits))
            records.append(rec)
        assert groups['all']==16
    save('information.json',history)
    save('rankings.json',records)
    print(history[::2])
if __name__=='__main__':design()
