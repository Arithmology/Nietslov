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
print(summary['totals'])
n=0
for rows in get('information.json').values():
    for r in rows:
        result=run(r['request'])
        assert result['ok'] and result['result']==r['evidence']
        n+=1
summary['information']=dict(identical=n,sha256=hashlib.sha256((base/'information.json').read_bytes()).hexdigest())
record=get('record.json')
answer=run(record['request'])
assert answer['ok'] and answer['result']==record['evidence']
summary['record']=dict(identical=1,sha256=hashlib.sha256((base/'record.json').read_bytes()).hexdigest())
print('Matching information rankings',n+1)
save('replay.json',summary)
