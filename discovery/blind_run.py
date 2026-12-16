"""Reproduce the original search and the separately reported repair on the withheld set."""
from pathlib import Path
import time, json
from discover import discover,save,orders
from enclosure import build
p=Path(__file__).parent
for j,obj in enumerate(json.loads((p/'blind.json').read_text())):
    try:
        discover(obj,p/'blind'/str(j))
    except AssertionError as exc:
        if j!=6 or 'counterexample' not in str(exc):raise
        print('Reproduced original guard failure',j)
        g,s,l=build(obj,orders(obj['bounds'])['high'],75000)
        assert g
        base=p/'repaired';base.mkdir(exist_ok=True)
        for name,value in [('graph',g),('intervals',l),('summary',s)]:save(base/(name+'.json'),value)
