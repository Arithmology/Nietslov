"""Outer rational boxes for the positive equilibrium of each connected network.
Rounding is outward. Milfoil checks the inward direction on each entire face."""
from lib import *
import sympy as sp
D=10**14
def enclose(a,p):
    lo,hi=[D]*6,[5*D]*6
    def step(v,upper):
        out=[]
        for row in a:
            rad=sum(x*y for x,y in zip(row,v))*D**(p-1)
            u,exact=sp.integer_nthroot(rad,p)
            out.append(int(u+int(upper and not exact)))
        return out
    for _ in range(90):
        l,h=step(lo,False),step(hi,True)
        assert all(x<=s<=t<=y for x,s,t,y in zip(lo,l,h,hi))
        if (l,h)==(lo,hi):break
        lo,hi=l,h
    assert max(y-x for x,y in zip(lo,hi))<8
    return lo,hi

def faces(a,p,lo,hi,tag):
    def val(i):return str(Fraction(i,D))
    for k,row in enumerate(a):
        names=[f'x{i}' for i,x in enumerate(row) if x]
        acc=0
        for n in names:acc=['+',acc,n]
        y=f'x{k}'
        term=y
        for _ in range(p-1):term=['*',term,y]
        for face,tgt,v in [('low',[0,30],lo[k]),('high',[-130,0],hi[k])]:
            box={f'x{i}':[val(lo[i]),val(hi[i])] for i in range(6)}
            box[y]=[val(v),val(v)]
            spec={'box':box,'expression':['-',acc,term],'target':tgt}
            yield claim(f'{tag}s{k}{face}',spec,'The vector field points inward or tangentially over this whole face.','interval')
def report():
    records=[];out={};cases=[];counts=collections.Counter()
    for g in graphs:
        a=links(g)
        tags={}
        for p in (2,3):
            lower,upper=enclose(a,p)
            cases.extend(faces(a,p,lower,upper,f"g{g['id']}p{p}"))
            # The unique positive fixed point respects every graph symmetry.
            # Strictly disjoint enclosures establish every other inequality.
            order=sorted(g['orbits'],key=lambda o:lower[o[0]])
            for o1,o2 in zip(order,order[1:]):
                assert max(upper[i] for i in o1)<min(lower[i] for i in o2)
            tags[p]=dict(low=lower,high=upper,order=order)
        counts['order_changes']+=int(tags[2]['order']!=tags[3]['order'])
        counts['strict_orders']+=int(len(tags[2]['order'])==6)
        counts['single_highest']+=int(len(tags[2]['order'][-1])==1)
        out[g['id']]=tags
    ev=audit(cases,records)
    assert all(e['status']=='supported' for e in ev)
    save('boxes.json',dict(denominator=D,types=out,counts=counts))
    save('boxes-checks.json',records)
    print(len(ev),counts,out[1781])
if __name__=='__main__':report()
