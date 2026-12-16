"""Measure distinguishability under explicit uniform priors and equal costs."""
from lib import *
from fractions import Fraction as Q
def compare(cases,expected):
    tests={}
    for name,laws in cases.items():
        labels=list(laws)
        outputs=sorted(set().union(*laws.values()))
        tests[name]=dict(cost=1,likelihoods={
            label:{v:float(Q(values.count(v),len(values)))for v in outputs}
            for label,values in laws.items()})
    req=dict(version='milfoil/v1',operation='investigate',
             prior={label:1/len(labels)for label in labels},cost_unit='trial',tests=tests)
    out=run(req);assert out['ok'],str(out)[:400]
    ev=out['result']
    assert ev['conflict']is None
    bits={v['test']:v['bits_per_cost']for v in ev['ranking']}
    assert set(bits)==set(expected)
    assert all(math.isclose(v,expected[k],abs_tol=1e-10)for k,v in bits.items())
    print(bits)
    return dict(request=req,evidence=ev)
def main():
    records=[]
    for row in get('pulses.json'):
        if not row['first_match']:continue
        groups=collections.defaultdict(list)
        for p in row['first_match']['paths']:
            if len(p)==14 and all(c==p[j%3]for j,c in enumerate(p)):
                groups[''.join(sorted(p[:3]))].append(p[:3])
        assert len(groups)==4 and all(len(v)==3 for v in groups.values())
        cases={'site':{g:[p[0]for p in paths]for g,paths in groups.items()},
               'change':{g:[''.join(sorted([p[0],p[2]]))for p in paths]for g,paths in groups.items()}}
        records.append(compare(cases,{'site':1,'change':2}))
        for label,paths in groups.items():
            direct=[p[:2]for p in paths]
            cases={'undirected':{s:[''.join(sorted(p))for p in direct]for s in ('cw','ccw')},
                   'directed':{'cw':direct,'ccw':[p[::-1]for p in direct]}}
            records.append(compare(cases,{'undirected':0,'directed':1}))
    save('rankings.json',records)
if __name__=='__main__':main()
