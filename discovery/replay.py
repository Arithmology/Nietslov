"""Reissue the saved Milfoil requests and compare resulting enclosures and decisions."""
import json
from pathlib import Path
from collections import Counter
import milfoil
from milfoil.agent import run
root=Path(__file__).parent
read=lambda f:json.loads(f.read_text())
stats={'milfoil':milfoil.__version__,'plans':{},'interval_logs':{}}
for f in sorted(root.rglob('*.json')):
    if f.name=='intervals.json':
        expected=read(f); total=Counter()
        for start in range(0,len(expected),64):
            sample=expected[start:start+64]
            claims=[{'id':f'range{k}','statement':'Reconstruct the signed range.','parameters':{'interval':item[0]},'stages':[{'solvers':['interval']}]} for k,item in enumerate(sample)]
            answers=run({'version':'milfoil/v1','operation':'evaluate','claims':claims})
            assert answers['ok']
            rows=answers['result']['profiles']['mathematical_possibility']
            assert len(rows)==len(sample)
            for k,(row,(_,want)) in enumerate(zip(rows,sample)):
                ev=row['evidence'][0]
                assert ev['claim_id']==f'range{k}' and ev['details']['enclosure']==want
                total[ev['status']]+=1
        stats['interval_logs'][str(f.relative_to(root))]=dict(total)
        print(f.relative_to(root),total,flush=True)
    elif '-plan.json' in f.name or f.name.startswith('plan-') or f.name.endswith('milfoil.json'):
        result=f.with_name(f.name.replace('plan-','result-').replace('-plan.json','-result.json' if f.parent.name=='projection' else '-results.json').replace('milfoil.json','results.json'))
        resp=run(read(f));old=read(result)
        assert resp['ok'] and resp==old,(f,result)
        statuses=Counter(t['evidence'][0]['status'] for t in resp['result']['profiles']['mathematical_possibility'])
        stats['plans'][str(f.relative_to(root))]=dict(statuses)
        print(f.relative_to(root),statuses,flush=True)
(root/'verification.json').write_text(json.dumps(stats,indent=2)+'\n')
