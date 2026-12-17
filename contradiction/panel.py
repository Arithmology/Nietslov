"""Bundle the recorded finite results for offline inspection."""
from lib import get,base,json
views=[]
for side,(r,hist,obs)in enumerate(zip(get('records.json'),get('previous.json'),get('direct.json'))):
    options=[]
    for group,results in zip(get('families.json'),get('clauses.json')):
        m=group[side];d=results[side]
        options.append(dict(group=m['group'],hidden=m['hidden'],sizes={k:b['dim']for k,b in m['extra'].items()},
             clauses=d['clauses'],table=d['table'],pair=d['audit']['pairs'],mandatory=d['mandatory']))
    views.append(dict(r,history=hist,recovered=obs,options=options))
payload=json.dumps(views,separators=(',',':'))
(base/'experiment.html').write_text((base/'viewer.html.in').read_text().replace('PAYLOAD',payload))
