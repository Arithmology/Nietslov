"""Use an inferred order to eliminate a whole family of matrix products."""
from fractions import Fraction as Q
import random,itertools
import sympy as sp
from lib import get,save
from boxes import policy
def symbolic(order):
    n=len(order)
    P=sp.eye(n);rows=policy(order);r=order[0]
    target=sp.zeros(n);target[:,r]=sp.ones(n,1)
    count=0
    for t in range(n-1):
        m=sp.zeros(n)
        for i,col in enumerate(rows):
            free=sp.symbols('w%d_%d_0:%d'%(t,i,len(col)-1))
            for j,w in zip(col,(*free,1-sum(free))):m[i,j]=w
            count+=len(free)
        P=m*P
        if t==n-3:assert P.applyfunc(sp.expand)!=target
    assert P.applyfunc(sp.expand)==target
    return count
def step(x,b,rng):
    y=[]
    for opts in b:
        ws=[Q(rng.randrange(-100,101),rng.randrange(1,21)) for _ in opts[1:]]
        ws.append(1-sum(ws))
        y.append(sum(w*x[j] for j,w in zip(opts,ws)))
    return y
def shortcut(order,x):
    return [x[order[0]]]*len(x)
def main():
    orders=get('boxes.json')['factors'][0]['orders']
    rng=random.Random(301)
    examples=[];checks=0
    for p in orders:
        assert symbolic(p)==9
        b=policy(p)
        for j in range(100):
            x=[Q(rng.randrange(-10,11)) for _ in p]
            y=x;trail=[list(map(str,x))]
            for k in range(3):
                y=step(y,b,rng)
                trail.append(list(map(str,y)))
            assert y==shortcut(p,x);checks+=1
            if j==0:examples.append(dict(order=p,steps=trail))
    # Order 0,1,2,3. First three entries have already coalesced by step 3.
    # This row sums to 1 exactly. Left-associated binary64 can still lose the 1.
    scale=2**54
    w=(scale,1,-scale)
    exact=sum(map(Q,w))
    a,b,c=map(float,w)
    approx=(a+b)+c
    assert exact==1 and approx==0
    # Deliberately admit an edge in the opposite direction. With input 0 as
    # root, keep 1 -> 2 and 2 -> 1. This preserves neither convergence nor the shortcut.
    z=[0,5,7,9];bad=[z]
    for _ in range(3):z=[z[0],z[2],z[1],z[0]];bad.append(z)
    assert z!=shortcut([0,1,2,3],bad[0])
    larger={n:symbolic(list(range(n))) for n in (5,6,7,8)}
    save('numeric.json',dict(orders=len(orders),symbolic_variables_per_four_state_product=9,
        symbolic_larger=larger,rational_trials=checks,examples=examples,
        rounding=dict(weights=w,signal=[1]*3,exact=str(exact),binary64_left_to_right=approx),back_edge=bad))
    print(checks,larger,exact,approx)
if __name__=='__main__':main()
