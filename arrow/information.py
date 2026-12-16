"""Milfoil comparison of a single cross readout at fixed cost on uniform histories."""
from closed import *
from itertools import combinations
def law(forms,n):
    # Image on the selected sites by adding the independent two-row columns.
    words={0}
    for j in range(2*n):
        column=sum(((t>>j)&1)<<i for i,t in enumerate(forms))
        words.update([w^column for w in words])
    def symbol(v):return 'b'+format(v>>1,'04b')
    return {f'c{x}':{symbol(z):1/sum(v%2==x for v in words) if z in words else 0
                     for z in range(x,32,2)}for x in (0,1)}
def main():
    n=256;H=period(n,1);records=[];results=[]
    for r in (1,2,3,4,5,6,7,8,9,12,16,24,32,48,64,96):
        forms=[translate(H[t%len(H)],n,i)for t,i in [(0,0),(0,r),(0,-r),(r,0),(-r,0)]]
        assert all(dim(c)==4 for c in combinations(forms,4))
        tests={'all':law(forms,n)}
        for i in range(1,5):tests['omit'+str(i)]=law(forms[:i]+forms[i+1:],n)
        for p in (0.5,0.875):
            req=dict(version='milfoil/v1',operation='investigate',prior={'c0':p,'c1':1-p},
                     cost_unit='cross',tests={k:dict(cost=1,likelihoods=v)for k,v in tests.items()})
            result=run(req);assert result['ok'],str(result)[:440]
            ev=result['result'];assert ev['conflict']is None
            bits={v['test']:v['bits_per_cost']for v in ev['ranking']}
            entropy=-sum(a*math.log2(a)for a in (p,1-p))
            expected=entropy if r&(r-1)==0 else 0
            assert math.isclose(bits['all'],expected,abs_tol=1e-10)
            assert all(abs(v)<1e-10 for k,v in bits.items() if k!='all')
            results.append(dict(spacing=r,prior0=p,bits=bits))
            records.append(dict(request=req,evidence=ev))
    print(len(results),'information comparisons')
    save('information.json',results);save('rankings.json',records)
if __name__=='__main__':main()
