"""Common Milfoil bindings and independent witness checks."""
from pathlib import Path
import json,itertools,collections,math
from fractions import Fraction
from milfoil.agent import run
base=Path(__file__).parent
def get(path):return json.loads((base/path).read_text())
def save(path,data):(base/path).write_text(json.dumps(data,separators=(',',':'))+'\n')
def cmp(c,op,v=0):return dict(coefficients=c,op=op,rhs=v)
def claim(name,spec,text,solver='z3'):
    return {'id':name,'statement':text,'parameters':{solver:spec},'stages':[{'solvers':[solver]}]}
def check(cases,records):
    req={'version':'milfoil/v1','operation':'evaluate','claims':cases}
    resp=run(req)
    assert resp['ok'],str(resp)[:500]
    ev=[p['evidence'][0] for p in resp['result']['profiles']['mathematical_possibility']]
    assert len(ev)==len(cases)
    for c,e in zip(cases,ev):
        assert c['id']==e['claim_id'] and e['status'] in {'supported','counterexample'},e
        if e['status']=='counterexample' and e['solver']=='z3':
            v={k:Fraction(x) for k,x in e['counterexample']['assignments'].items()}
            b=c['parameters']['z3']
            def valid(t):
                lhs=sum(Fraction(k)*v.get(var,0) for var,k in t['coefficients'].items())
                r=Fraction(t['rhs'])
                return {'==':lhs==r,'<=':lhs<=r,'>=':lhs>=r,'>':lhs>r,'<':lhs<r}[t['op']]
            assert all(valid(t) for t in b['assumptions']) and not valid(b['target'])
    records.append(dict(request=req,evidence=ev))
    return ev
def audit(cases,records):
    return [e for i in range(0,len(cases),32) for e in check(cases[i:i+32],records)]
def links(g):
    a=[[0]*6 for i in range(6)]
    for i,j in g['edges']:a[i][j]=a[j][i]=1
    return a
def connected(a):
    s={0}
    for _ in range(5):s|={j for i in s for j in range(6) if a[i][j]}
    return len(s)==6
graphs=[g for g in get('bare/objects.json') if connected(links(g))]
