"""Erases the source factorization, then retries the first fixed bit ordering."""
import json,sys,time
from pathlib import Path
from discover import lower,polynomial,primitive,save,orders,build
root=Path(__file__).parent
inp=json.loads((root/'resonance.json').read_text())[0]
def combine(op,items):
    first,*rest=items
    for q in rest:first=[op,first,q]
    return first
def as_term(m,c):return combine('*',[c]+[f'x{i}' for i,p in enumerate(m) for _ in range(p)])
expanded=combine('+',[as_term(m,c) for m,c in primitive(polynomial(lower(inp['expr'],inp['bounds']),2))])
obj=dict(bounds=inp['bounds'],expr=expanded)
save(root/'expanded.json',obj)
t=time.perf_counter()
g,s,l=build(obj,orders(inp['bounds'])['high'],75000)
s.update(elapsed=time.perf_counter()-t,identical=json.loads(json.dumps(g))==json.loads((root/'main'/'0'/'graph.json').read_text()))
print(s)
save(root/'expanded-result.json',s)
