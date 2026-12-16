"""End-to-end replication. No training examples or counterexample teacher enter fit."""
from finite import fit,audit,load,save,certificate
from unhinted import discover
from actions import device
if __name__=='__main__':
    experiments=load('worlds.json')+[device(4),device(2)]
    rule=load('observed-training.json')['chosen']
    out={};proofs=[]
    for depth in (6,14):
        models=[fit(w,depth,rule) for w in experiments]
        if depth==6:
            # Infer both families before the audit. No equivalence test or known algebra.
            found={tag:discover(r['model'],'observed'+tag) for tag,r in zip('AB',models[-2:])}
            save('observed-free.json',found)
        results=[audit(world,model) for world,model in zip(experiments,models)]
        for i,(w,r) in enumerate(zip(experiments,results)):
            assert r['model']
            proof,status=certificate(w,r['model'],f'fixed{depth}w{i}')
            assert status in ('counterexample','supported') and (status=='counterexample')==r['correct']
            proofs.append(proof)
        print(depth,sum(r['correct'] for r in results[:18]),[i for i,r in enumerate(results) if not r['correct']],
              [r['reads'] for r in results[-2:]],flush=True)
        out[depth]=results
    save('observed-transfer.json',out)
    save('observed-transfer-solver.json',proofs)
