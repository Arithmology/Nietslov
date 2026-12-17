"""Bundle exact rank certificates and the network used by the continuous illustration."""
from lib import base,get,json
G=get('networks.json')
rank=get('switches.json')
rows=[]
for g in G:
    changes=[]
    for s in rank:
        if s['id']!=g['id']:continue
        i,j=s['edge']
        changes.append([i,j,int([i,j]in g['edges']),s['before'],*s['ranks'][:3]])
    assert len(changes)==15
    rows.append([g['id'],changes])
data=[next(g['edges']for g in G if g['id']==954),rows]
(base/'experiment.html').write_text((base/'viewer.html.in').read_text().replace('PAYLOAD',json.dumps(data,separators=(',',':'))))
