"""Learner-side replacement. Neither the old module nor a codebook for internal states
is present. Signals are inert strings. Start from the history at the other side."""
import json,sys

def restore(machine,test):
    q=machine['successors'];port=machine['settings'].index(test['setting'])
    lookup={}
    for start in range(len(q)):
        z=start
        history=[]
        for _ in range(test['horizon']):
            history.append(tuple(machine['external'][z][port]))
            z=q[z]
        key=tuple(history)
        assert key not in lookup
        lookup[key]=z
    return lookup

def run(job):
    m=job['machine'];nexts=m['successors'];lookup=restore(m,job['test'])
    ids={tuple(y):i for i,y in enumerate(m['settings'])}
    results=[]
    for case in job['trials']:
        key=tuple(map(tuple,case['observed']))
        if key not in lookup:
            results.append(None)
            continue
        z=lookup[key]
        seq=[]
        for requested in case['future_inputs']:
            y=m['external'][z][ids[tuple(requested)]]
            seq.append(y)
            z=nexts[z]
        results.append(seq)
    return results

if __name__=='__main__':print(json.dumps(run(json.load(sys.stdin))))
