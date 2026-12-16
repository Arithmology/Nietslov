"""Train by interventions. Deploy in a fresh interpreter, with no law or correspondence table.
The evaluator alone enumerates starts and computes the counterfactual reference outputs."""
from clocks import *
import subprocess,sys,tempfile

def detached(job):
    with tempfile.TemporaryDirectory() as d:
        return json.loads(subprocess.check_output([sys.executable,'-I','-S','-c',(base/'receiver.py').read_text()],
                          cwd=d,env={},text=True,input=json.dumps(job)))

def main():
    report=[];records=[]
    # Size two has no reduction at the predicted cut. Audit this after the fact.
    raw,p=make(2)
    cut=tuple(i for i,j in enumerate(p) if j in (1,3))
    row,part=split(raw,cut)
    small=compile_cut(raw,cut,part)
    assert sorted(map(len,small['cycles']))==[1,1,2] and row['classes']==row['states']==4
    save('size-two.json',dict(post_hoc=row,cycles=small['cycles'],automatically_selected=False))
    choices=get('clock-programs.json')
    for record in get('clock-results.json'):
        n=record['n']
        if not record['matched']:continue
        fixture,perm=make(n)
        assert len(record['actual'])==1
        test=record['actual'][0]['probe']
        artifact=choices[str(n)]
        S=artifact['site_ids'];R=[i for i in range(4) if i not in S]
        def parts(x):return tuple(x[i] for i in S),tuple(x[i] for i in R)
        def step(u,v):
            x=[None]*4
            for i,k in zip(S,u):x[i]=k
            for i,k in zip(R,v):x[i]=k
            return parts(fixture[tuple(x)])
        starts=sorted({parts(x)[0] for x in fixture})
        contexts=sorted({parts(x)[1] for x in fixture})
        rng=random.Random(2750+n)
        m=artifact['program'];cbook={tuple(k):v for k,v in artifact['codebook']}
        # Check the literal deployed artifact on every one-step counterfactual.
        for u,v in itertools.product(starts,contexts):
            w,y=step(u,v)
            assert m['successors'][cbook[u]]==cbook[w]
            assert m['external'][cbook[u]][m['settings'].index(list(v))]==list(y)
        trials=[];reference=[]
        for x in starts:
            # The externally observable behavior is the only initialization signal.
            hist=[]
            for _ in range(test['horizon']):
                x,y=step(x,test['setting']);hist.append(y)
            future=contexts.copy()
            rng.shuffle(future)
            future+=rng.choices(contexts,k=128)
            goal=[]
            for v in future:
                x,y=step(x,v);goal.append(list(y))
            trials.append(dict(observed=hist,future_inputs=future));reference.append(goal)
        # Freeze the lookup and remove all access to the previous machine.
        task=dict(machine=m,test=dict(horizon=test['horizon'],setting=test['setting']),trials=trials)
        pred=detached(task)
        assert pred==reference
        # A corruption need not be detectable. Replay one tick of a different phase.
        altered=json.loads(json.dumps(task))
        for x in altered['trials']:
            history=x['observed']
            x['observed']=history[1:]+history[:1]
        bad=detached(altered)
        mismatches=sum(x!=y for x,y in zip(bad,reference))
        invalid=sum(x is None for x in bad)
        report.append(dict(n=n,starts=len(starts),states=len(m['successors']),readings=test['horizon'],
             rows=len(fixture),compressed_rows=len(m['settings'])*len(m['successors']),
             verified_next_outputs=sum(map(len,pred)),mismatches=0,
             altered_failed_cases=mismatches,altered_flagged=invalid,
             altered_unflagged=mismatches-invalid))
    save('handover.json',report)
    print(report[0],sum(o['verified_next_outputs'] for o in report),sum(o['starts'] for o in report))
if __name__=='__main__':main()
