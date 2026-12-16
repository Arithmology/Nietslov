"""Interactive view of exact compatibility classes, with the missing bits as outputs."""
from empty import geometry,get,base,json
p,h,f=geometry()
groups=get('empty.json')['groups']
assert all(len(u['p'])==16 and len(u['f'])==256 for u in groups)
data=dict(p=p,h=h,f=f,groups=groups,transitions=get('field.json')['assignments'])
text=(base/'viewer.html.in').read_text().replace('PAYLOAD',json.dumps(data,separators=(',',':')))
(base/'experiment.html').write_text(text)
