"""Find the shortest update order that retains the partner's entire initial state."""
from lib import *
from itertools import product

T=get('access.json')['survey'][2]['examples']['cyclic']['T']
S=range(len(T))

def trace(x,y,order):
    pairs=[(x,y)];heard=[]
    for step in order:
        if step=='X':
            heard.append(T.index(T[y]))
            x=T[y][x]
        else:y=T[x][y]
        pairs.append((x,y))
    return dict(pairs=pairs,effects=heard,end=x)

def orders(n):return [''.join(w)for w in product('XY',repeat=n)]

def main():
    report=[];found=[]
    for n in range(1,5):
        histogram=collections.Counter()
        for x,w in product(S,orders(n)):
            trials=[trace(x,y,w)for y in S]
            count=len({r['end']for r in trials})
            histogram[count]+=1
            if count==len(S):found.append((x,w,trials))
        report.append(histogram)
    (x,order,rows),=found
    assert (x,order)==(2,'XYXX')
    assert all(r['effects'][1]==r['effects'][2]for r in rows)
    assert len({tuple(r['effects'][:2])for r in rows})==4
    # Compare one bounded observation window per test. With fair scheduling,
    # average over all 16 orders when timing is hidden. No access to X's history.
    tests={}
    for name in ('X','XYX',order,'unobserved'):
        words=orders(len(order))if name=='unobserved'else [name]
        likelihoods={}
        for y in S:
            counts=collections.Counter(trace(x,y,w)['end']for w in words)
            likelihoods[str(y)]={str(i):counts[i]/len(words)for i in S}
        tests[name]=dict(cost=1,likelihoods=likelihoods)
    prior={str(y):1/4 for y in S}
    req=dict(version='milfoil/v1',operation='investigate',prior=prior,cost_unit='window',tests=tests)
    out=run(req);assert out['ok'],str(out)[:400]
    ev=out['result'];assert ev['conflict']is None
    bits={r['test']:r['expected_bits']for r in ev['ranking']}
    for name,entry in tests.items():
        p=entry['likelihoods']
        total=0.
        for u in prior:
            avg=sum(prior[y]*p[y][u]for y in prior)
            for y in prior:
                if p[y][u]:total+=prior[y]*p[y][u]*math.log2(p[y][u]/avg)
        assert math.isclose(total,bits[name],abs_tol=1e-10)
    assert bits['X']==1 and bits['XYX']==1.5 and bits['XYXX']==2
    print(report,rows,bits)
    save('record.json',dict(endpoints=report,start=x,order=order,trials=rows,bits=bits,request=req,evidence=ev))
if __name__=='__main__':main()
