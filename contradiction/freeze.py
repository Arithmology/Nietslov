"""Optional extraction from the earlier study, with no fragment rules or answers imported."""
from pathlib import Path
import json,sys
def extract(src):
    def read(name):return json.loads((src/(name+'.json')).read_bytes())
    seeds=[frozenset(s)for s in read('observations')['loop']]
    q=read('probes')['behavior']
    observations=seeds+[frozenset(v['bag'])for v in q['trials']if v['accepted']]
    trials=[frozenset(v['bag'])for v in q['trials']if v['stage']=='complete']
    A=frozenset(q['cuts'][q['split']])
    out=[]
    for side in (A,frozenset().union(*seeds)-A):
        rows=sorted({s&side for s in seeds+trials},key=sorted)
        good={s&side for s in observations}
        assert good<=set(rows)
        out.append(dict(records=[sorted(s)for s in rows],working=[i for i,r in enumerate(rows)if r in good]))
    prior=read('joint')
    it=iter(prior['signed_witnesses'])
    history=[]
    for d,part in zip(out,prior['factors'],strict=True):
        balances=[]
        for failure in part['survivors_after_pairs']:
            t=d['records'].index(failure)
            w=[0]*len(d['records'])
            w[t]=1
            for key,amount in next(it).items():
                row=part['positive'][int(key[1:])]
                w[d['records'].index(row)]=-int(amount)
            balances.append(dict(target=t,weights=w))
        history.append(balances)
    assert next(it,None) is None
    return {'records':out,'key':read('evaluation')['labels_for_audit'],'previous':history}
if __name__=='__main__':
    here=Path(__file__).parent
    for name,value in extract(Path(sys.argv[1])if len(sys.argv)>1 else here.parent/'interpretation').items():
        (here/(name+'.json')).write_text(json.dumps(value,separators=(',',':'))+'\n')
