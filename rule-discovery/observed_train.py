"""A second training run, using fixed and requested readings. No equivalence oracle."""
from kernel import load,save,read,programs,itertools
from finite import fit
from train import choose

def bits(w,k):
    return {s:w['out'][read(w,s)] for d in range(k+1) for t in itertools.product('01',repeat=d) for s in [''.join(t)]}

def grade(w,cases,p):
    r=fit(w,6,p)
    h=r['model']
    ok=bool(h) and all(h['out'][read(h,s)]==v for s,v in cases.items())
    return dict(ok=ok,probes=r['reads'],judgments=len(r['trace']))
if __name__=='__main__':
    tasks=[(w,bits(w,10)) for w in load('train-worlds.json')]
    rows=[dict(program=p,results=[grade(w,c,p) for w,c in tasks]) for p in programs()]
    save('observed-train-results.json',rows)
    passed=max(sum(x['ok'] for x in r['results']) for r in rows)
    print('Best coverage',passed,flush=True)
    # First maximize the count of machines passing the finite examination.
    for r in rows:
        qualifies=sum(x['ok'] for x in r['results'])==passed
        for x in r['results']:x['ok']=qualifies
    win=choose(rows,'observed-train')
    print(win,flush=True)
    save('observed-training.json',dict(win,best_coverage=passed))
