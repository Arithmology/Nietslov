"""Refine the physical grid while keeping its extent, equation and target constant."""
from discover import build,orders,save
from pathlib import Path
import json
root=Path(__file__).parent
inp=json.loads((root/'resonance.json').read_text())[0]
def tick(t,k):
    if isinstance(t,list):return [tick(x,k) for x in t]
    return ('1/'+str(10**k)) if t=='0.000001' else t
rows=[]
(root/'scale').mkdir(exist_ok=True)
for k in (6,9,12,18):
    M=10**k
    obj=dict(bounds=[M,M],expr=tick(inp['expr'],k))
    order=orders(obj['bounds'])['high']
    graph,stats,log=build(obj,order,75000)
    assert graph
    # Compare only after building the graph.
    C=500*(10**(k-6));w=15*(10**(k-6))
    assert graph['count']==(M+1-C)*(2*w+1)
    report=dict(k=k,input=obj,grid=(M+1)**2,valid=graph['count'],bits=len(order),stats=stats)
    rows.append(report);print(report,flush=True)
    save(root/'scale'/f'graph-{k}.json',graph)
save(root/'scale'/'summary.json',rows)
