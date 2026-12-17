"""Extract only the unlabelled graphs and the old decoders for offline comparison."""
import json,sys
from pathlib import Path
src=Path(sys.argv[1])if len(sys.argv)>1 else Path(__file__).parent.parent/'recognition'
def connected(g):
    S={0}
    for _ in range(5):S.update(x for edge in g['edges']if set(edge)&S for x in edge)
    return len(S)==6
G=[g for g in json.loads((src/'graphs.json').read_text())if connected(g)]
P=json.loads((src/'connected-machines.json').read_text())
rows=[dict(id=g['id'],edges=g['edges'],ports=p['code']['ports'],decoder=p['code']['map'])for g,p in zip(G,P,strict=True)]
(Path(__file__).parent/'networks.json').write_text(json.dumps(rows,separators=(',',':'))+'\n')
