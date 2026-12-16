"""Measure which of two successive contexts or their change the intermediate bits identify."""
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
def main():
    report=[];records=[]
    X=get('field.json')['assignments']
    for c in (0,1,None):
        rows=[r for r in X if c is None or r['c']==c]
        for target in ('a','b','change'):
            cases={}
            for name in ('a','b','d'):
                laws=collections.defaultdict(list)
                for r in rows:laws['h'+r[target]].append('p'+r[name])
                cases[name]=laws
            for skew in (1,7):
                weights={k:(skew if k==min(laws)else 1)for k in sorted(laws)}
                rec,bits=compare(cases,weights)
                if skew==1:print(c,target,bits)
                report.append(dict(center=c,target=target,skew=skew,bits=bits))
                records.append(rec)
    # One trial presents a pair in unknown order. Check raw exchangeability
    # before compressing to a likelihood-ratio statistic.
    order=list(itertools.product(range(8),repeat=3))
    def mark(L,R):
        ok=L[1]==R[0];rev=R[1]==L[0]
        assert ok or rev
        return 'both' if ok and rev else ('onlyForward' if ok else 'onlyBackward')
    cases=[((a,b),(b,c))for a,b,c in order]
    assert collections.Counter((a,b)for a,b,c in order)==collections.Counter((b,a)for a,b,c in order)
    assert collections.Counter((tuple(sorted(L)),tuple(sorted(R)))for L,R in cases)==collections.Counter((tuple(sorted(R)),tuple(sorted(L)))for L,R in cases)
    laws={'joined':{'go':[mark(L,R)for L,R in cases],'back':[mark(R,L)for L,R in cases]},
          'values':{'go':['same']*512,'back':['same']*512}}
    rec,bits=compare(laws,{'go':1,'back':1})
    assert bits=={'joined':0.875,'values':0.0}
    records.append(rec);report.append(dict(order=bits))
    save('information.json',report);save('rankings.json',records)
if __name__=='__main__':main()
