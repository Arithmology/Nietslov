"""Recheck every distinct full word serving as a separation witness through the Milfoil interval solver."""
import json
from pathlib import Path
from milfoil.agent import run
from discover import lower,save
p=Path(__file__).parent/'main'/'0'
inp=json.loads((p/'input.json').read_text())
model=lower(inp['expr'],inp['bounds'])
points={}
for j,i,k,end,a,b,va,vb in json.loads((p/'separators.json').read_text()):
    assert va!=vb
    for vals,val in [(a,va),(b,vb)]:
        assert points.setdefault(tuple(vals),val)==val
claims=[]
for z,(pt,v) in enumerate(points.items()):
    var={f'x{i}':[q,q] for i,q in enumerate(pt)}
    outside=[i for i,b in enumerate(inp['bounds']) if pt[i]>b]
    if outside:
        assert not v
        i=outside[0];expr=f'x{i}';target=[inp['bounds'][i]+1,2**21]
    else:
        expr=model;target=[0,1] if v else [-1,'-1/1000000000000000000000000000000']
    claims.append({'id':f'w{z}','statement':f'Exact point {pt} has membership {bool(v)}. Check '+('domain exclusion.' if outside else 'signed squared margin (N squared).'),'parameters':{'interval':{'box':var,'expression':expr,'target':target}},'stages':[{'solvers':['interval']}]})
req={'version':'milfoil/v1','operation':'evaluate','claims':claims}
ans=run(req);assert ans==run(req)
rows=ans['result']['profiles']['mathematical_possibility']
assert len(rows)==len(points) and all(t['evidence'][0]['status']=='supported' for t in rows)
save(p/'witness-plan.json',req);save(p/'witness-results.json',ans)
print('Distinct points',len(points),'all supported and repeated')
