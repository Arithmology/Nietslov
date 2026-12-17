"""Distinguish two signed batches with one named reading under specified sampling conventions."""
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
def compare_bags(k,w,R,projections):
    assert set(w)=={-1,0,1} and sum(w)==0
    plus=[i for i,x in enumerate(w)if x==1]
    minus=[i for i,x in enumerate(w)if x==-1]
    def law(v):
        return {name:['v'+str(v[i])for i in ids] for name,ids in [('left',plus),('right',minus)]}
    cases={'balance':law(w)}
    for j,c in projections.items():cases['projection'+j]=law(c)
    for x in sorted(set().union(*R)):cases['token'+str(x)]=law([int(x in r)for r in R])
    for x,y in sorted({p for r in R for p in itertools.combinations(sorted(r),2)}):
        if not any(x in R[i]and y in R[i]for i in plus+minus):continue
        cases['pair'+str(x)+'x'+str(y)]=law([int(x in r and y in r)for r in R])
    for weight in [1,3]:
        row,bits=compare(cases,{'left':weight,'right':1})
        assert all(abs(v)<1e-10 for n,v in bits.items()if n.startswith('token')or (k=='A'and n.startswith('pair')))
        expected=math.log2(1+weight)-weight*math.log2(weight)/(weight+1)
        assert abs(bits['balance']-expected)<1e-10
        yield row,dict(prior=weight,tests=len(bits),single=max(v for n,v in bits.items()if n.startswith('token')),
          pair=max(v for n,v in bits.items()if n.startswith('pair')),identity=bits['balance'],
          projections={n:v for n,v in bits.items()if n.startswith('projection')})
if __name__=='__main__':
    rec=[];report=[]
    for j,(d,c,r)in enumerate(zip(get('transport.json'),get('clauses.json')[0],get('records.json'))):
        for k,b in d['details'].items():
            w=c['witnesses'][str(b['target'])][k]
            for row,info in compare_bags(k,w,r['records'],b['projections']):
                rec.append(row);report.append(dict(side=j,clause=k,**info))
                if j==0:print(k,info)
    save('information.json',report)
    save('rankings.json',rec)
