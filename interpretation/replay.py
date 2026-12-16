"""Reissue each saved Milfoil claim. Verify every witness against its constraints."""
from lib import *
import hashlib, milfoil
paths=sorted(base.glob('*-checks.json'))
results={}
for f in paths:
    many=get(f)
    counts=collections.Counter()
    for entry in many if isinstance(many,list) else [many]:
        rec=[]
        actual=check(entry['request']['claims'],rec)
        assert rec[0]['request']==entry['request']
        saved=entry['evidence']
        if not isinstance(saved,list):saved=[saved]
        for x,y in zip(actual,saved,strict=True):
            assert x['status']==y['status'] and x['claim_id']==y['claim_id'],(x['claim_id'],x['status'],y['status'])
            counts[x['status']]+=1
            counts['identical']+=int(x==y)
    print(f.name,counts,flush=True)
    results[str(f.relative_to(base))]=dict(counts,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
summary={'version':milfoil.__version__,'files':results,'totals':{k:sum(c.get(k,0) for c in results.values()) for k in ('supported','counterexample','identical')}}
for probe in get('probes.json')['assembly']:
    r=run(probe['request'])
    assert r['ok'] and r['result']==probe['evidence']
summary['investigations']=len(get('probes.json')['assembly'])
print(summary['totals'],summary['investigations'])
save('replay.json',summary)
