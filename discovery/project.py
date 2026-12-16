"""Look for lower-dimensional polynomial dependence, without assuming its dimension.
When one coordinate remains for a two-input box, enumerate its *valid levels* only.
Uses the same lowered relation as the general graph experiment."""
from __future__ import annotations
import json, math, sys
from pathlib import Path
from collections import Counter
import sympy as s
from milfoil.agent import run
from discover import lower,polynomial,primitive,save

path=Path(__file__).parent
out=path/'projection'
out.mkdir(exist_ok=True)
def var_eq(row,op='==',rhs=0):
    return {'coefficients':{f'd{i}':int(q) for i,q in enumerate(row) if q},'op':op,'rhs':int(rhs)}
def solve(instance,tag):
    B=instance['bounds']; n=len(B); x=s.symbols('x:'+str(n))
    p=primitive(polynomial(lower(instance['expr'],B),n))
    f=s.Poly.from_dict(dict(p),x).as_expr()
    cols=[s.Poly(f.diff(y),*x).as_dict() for y in x]
    rows=sorted({tuple(int(c.get(m,0)) for c in cols) for m in set().union(*cols)})
    assumptions=[var_eq(row) for row in rows]+[var_eq(row,op,sign*b) for row,b in zip(s.eye(n).tolist(),B) for sign,op in [(1,'<='),(-1,'>=')]]
    claims=[{'id':f'shift{i}','statement':f'All integer polynomial-preserving shifts that can fit in the box have component {i} zero.','parameters':{'z3':{'variables':{f'd{j}':'int' for j in range(n)},'assumptions':assumptions,'target':var_eq(row)}},'stages':[{'solvers':['z3']}]} for i,row in enumerate(s.eye(n).tolist())]
    req={'version':'milfoil/v1','operation':'evaluate','claims':claims}
    resp=run(req);assert resp['ok'] and resp==run(req)
    save(out/(tag+'-plan.json'),req);save(out/(tag+'-result.json'),resp)
    es=[c['evidence'][0] for c in resp['result']['profiles']['mathematical_possibility']]
    assert all(e['status'] in ['supported','counterexample'] for e in es)
    witnesses=[e['counterexample']['assignments'] for e in es if e['status']=='counterexample']
    M=s.Matrix(rows);r=M.rank()
    report={'source':instance,'expanded':str(f),'rank':r,'witnesses':witnesses}
    if not witnesses or n!=2 or r!=1:
        return report|{'route':'retain original search'}
    # Extract the surviving primitive linear form from the row space, with deterministic orientation.
    a,b=rows[0]; g=math.gcd(a,b); g*=1 if (b or a)>0 else -1
    a,b=a//g,b//g
    d=s.Symbol('d',real=True)
    F=f.subs({x[0]:0,x[1]:d/b}) if b else f.subs({x[0]:d/a,x[1]:0})
    assert s.expand(F.subs(d,a*x[0]+b*x[1])-f)==0
    lim=[a*B[0],b*B[1]]
    low=sum(min(0,k) for k in lim);high=sum(max(0,k) for k in lim)
    real=s.solve_univariate_inequality(F>=0,d,relational=False,domain=s.Interval(low,high))
    possible=s.Intersection(real,s.Range(low,high+1))
    report.update(form=[a,b],reduced=str(F),real_set=str(real),integer_levels=str(possible))
    # Parametrize each fibre with an integer unimodular change of basis.
    u,v,g=s.gcdex(s.Integer(a),s.Integer(b));u,v,g=map(int,(u,v,g))
    assert a*u+b*v==g==1
    rows=[]; levels=0
    for level in possible:
        levels+=1
        if levels>4096:return report|{'route':'retain original search'}
        q=int(level); bounds=[]
        for start,step,maxval in zip((u*q,v*q),(b,-a),B):
            if step==0:
                if not 0<=start<=maxval:bounds.append((1,0))
            else:
                z=sorted([s.Rational(-start,step),s.Rational(maxval-start,step)])
                bounds.append((int(s.ceiling(z[0])),int(s.floor(z[1]))))
        L=max(t[0] for t in bounds); U=min(t[1] for t in bounds)
        if L<=U:rows.append([q,L,U])
    rows.sort()
    report.update(route='indexed progressions',inverse=[[u,b],[v,-a]],levels_examined=levels,
                  rows=rows,count=sum(hi-lo+1 for _,lo,hi in rows))
    return report

if __name__=='__main__':
    base=json.loads((path/'resonance.json').read_text())[0]
    expanded=json.loads((path/'expanded.json').read_text())
    def change(e):
        if not isinstance(e,list):return e
        if e==['*','0.000001','x0']:return ['*','0.000002','x0']
        if e==['*','0.000001','x1']:return ['*','0.000003','x1']
        return [change(c) for c in e]
    third=dict(bounds=[530000,420000],expr=change(base['expr']))
    # Additional controls. One quartic and one residual without any nonzero shift.
    t=['+',['*',3,'x0'],['*',-2,'x1']]
    quad=['*',t,t]
    cases={'raw':base,'expanded':expanded,'unequal':third,
           'quartic':dict(bounds=[109,131],expr=['*',['-',quad,10],['-',100,quad]]),
           'perturb':dict(bounds=[103,130],expr=['+',['-',25,quad],'x0'])}
    summary={}
    for tag,obj in cases.items():
        report=solve(obj,tag)
        print(tag,{k:v for k,v in report.items() if k not in ['source','rows','expanded']},flush=True)
        summary[tag]=report
    save(out/'index.json',summary)
