"""Remove the exact teacher at transfer. Only input words and final bits before the audit."""
from kernel import learn,Fail,load,save,read,distinguish,itertools
from certificates import certificate
def fit(world,depth,rule):
    # Fixed observations through depth, plus any membership questions made when building a model.
    corpus={};trace=[]
    def lamp(w):
        if w not in corpus:corpus[w]=world['out'][read(world,w)]
        return corpus[w]
    for k in range(depth+1):
        for w in itertools.product('01',repeat=k):lamp(''.join(w))
    def compare(h):
        for w,bit in corpus.items():
            if h['out'][read(h,w)]!=bit:return w
        return None
    try:h=learn(lamp,compare,rule,trace)
    except Fail:h=None
    return dict(model=h,reads=len(corpus),depth=depth,trace=trace)
def audit(world,record):
    # Executed after the model is fixed. The resulting word is never returned to the learner.
    h=record['model']
    error=distinguish(world,h) if h else 'no model'
    return dict(record,correct=error is None,miss=error)
if __name__=='__main__':
    worlds=load('worlds.json')+[load(t+'.json')['world'] for t in 'AB']
    rule=load('transplant.json')
    outcomes={};proofs=[]
    for depth in (4,6,8,10,12,14):
        rows=[audit(world,fit(world,depth,rule)) for world in worlds]
        print(depth,sum(r['correct'] for r in rows[:18]),[i for i,r in enumerate(rows) if not r['correct']],
              [r['reads'] for r in rows[-2:]],flush=True)
        outcomes[depth]=rows
        if depth==6 or depth==14:
            for i,(w,r) in enumerate(zip(worlds,rows)):
                assert r['model']
                proof,status=certificate(w,r['model'],f'depth{depth}w{i}')
                assert (status=='counterexample')==r['correct'] and status in ['counterexample','supported']
                proofs.append(proof)
    save('finite.json',outcomes)
    save('finite-solver.json',proofs)
