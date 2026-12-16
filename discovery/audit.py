"""Audit the main graph independently of the search and its cached counts."""
from pathlib import Path
from functools import lru_cache
from collections import Counter
import json
from milfoil.agent import run
from sympy import symbols, expand, Rational as R, Poly
root=Path(__file__).parent/'main'/'0'
g=json.loads((root/'graph.json').read_text())
raw=json.loads((root/'input.json').read_text())
M,M2=raw['bounds']; assert M==M2
nodes=g['nodes'];order=g['order']; n=len(order)
assert sorted(order)==[[j,1<<k] for j in (0,1) for k in range(M.bit_length())]
@lru_cache(None)
def verify(idx,level):
    if idx==0:return Counter(),(-1,-1)
    if level==n:
        assert idx==1
        return Counter({0:1}),(0,0)
    k,a,b,count=nodes[idx]
    assert k>=level
    j,bit=order[level]
    left,low=verify(a if k==level else idx,level+1)
    right,high=verify(b if k==level else idx,level+1)
    hist=left.copy()
    for gap,val in right.items():hist[gap+(bit if j==1 else -bit)]+=val
    maxima=tuple(max(low[q],high[q]+int(q==j)*bit if right else -1) for q in (0,1))
    assert hist.total()==count*2**(k-level)
    return hist,maxima
hist,maxima=verify(g['root'],0)
assert max(maxima)<=M
assert hist.total()==g['count']
# Independent algebra and Milfoil proof of the required support. No access to discovery code.
u,v,d=symbols('u v d')
def value(t):
    if isinstance(t,list):
        op,l,r=t; x=value(l);y=value(r)
        return {'*':x*y,'+':x+y,'-':x-y}[op]
    if t=='x0':return u
    if t=='x1':return v
    return R(t)
op,ratio,threshold=raw['expr']; div,force,rad=ratio
assert (op,div,rad[0])==('-','/','sqrt') and R(force)>0 and R(threshold)>0
den=expand(value(rad[1]).subs(v,u+d))
assert den.free_symbols=={d}
form=Poly(R(force)**2-R(threshold)**2*den,d)
a,b,c=form.all_coeffs()
assert a<0
h=-b/(2*a); t=form.eval(h)
assert h.is_Integer and t>=0
# Verify positivity of denominator by completing the square.
assert den.subs(d,h)>0 and expand(den-den.subs(d,h)+a*(d-h)**2/R(threshold)**2)==0
assert expand(a*(d-h)**2+t-form.as_expr())==0
h=int(h); lo,hi=min(hist),max(hist); assert lo<=h<=hi
claims=[]
for L,U,pos in [(-M,lo-1,False),(lo,h,True),(h,hi,True),(hi+1,M,False)]:
    dx=['-','d',h]
    expr=['+',str(t),['*',str(a),['*',dx,dx]]]
    target=[0,1] if pos else [-1,'-1/1000000000000000000000000000000000']
    claims.append({'id':f'block{len(claims)}','statement':f'Check exact signed squared margin (N squared) on differences [{L},{U}].','parameters':{'interval':{'box':{'d':[L,U]},'expression':expr,'target':target}},'stages':[{'solvers':['interval']}]})
req={'version':'milfoil/v1','operation':'evaluate','claims':claims}
ans=run(req);assert ans==run(req)
assert ans['ok'] and all(row['evidence'][0]['status']=='supported' for row in ans['result']['profiles']['mathematical_possibility'])
expected={i:M+1-abs(i) for i in range(lo,hi+1)}
assert hist==expected
for name,out in [('audit-plan',req),('audit-results',ans),('audit',{'reconstructed_valid':hist.total(),'input_maxima':maxima,'full_coverage_by_difference':dict(sorted(hist.items())),'polynomial':str(form.as_expr()),'axis':h,'exact_lower_guard':str(den.subs(d,h)),'milfoil_intervals':4})]:
    (root/(name+'.json')).write_text(json.dumps(out,indent=2)+'\n')
print(hist.total(),maxima,lo,hi)
