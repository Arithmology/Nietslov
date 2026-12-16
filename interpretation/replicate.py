"""Replication on fresh samples. The learner sees anonymous bags plus two probe functions."""
from worlds import apparatus
from learn import derive,distinguish,separate
from lib import save
from collections import Counter
def run():
    results=[]
    for seed in range(32):
        S,co,trial,audit,keys=apparatus(seed)
        if len(keys)<28:
            # Evaluator reports incomplete symbol coverage separately.
            print(seed,len(keys),'missing symbol',flush=True)
            results.append(dict(seed=seed,count=len(keys),outcome='incomplete alphabet'))
            continue
        info,goal=derive(S)
        truth=audit()
        shape=tuple(map(len,(info['laws'],info['questions'],info['systems'],goal)))
        system,log=distinguish(info,co)
        parts=[info['questions'][j]for j in info['systems'][system]]
        correct=all(len({keys[i][0]for i in g})==1 for g in parts)
        guess,rec=separate(S,info,goal,trial)
        status='ambiguous' if guess is None else 'exact' if guess==truth else 'wrong'
        print(seed,shape,correct,status,len(rec['trials']),flush=True)
        results.append(dict(seed=seed,shape=shape,slots_correct=correct,outcome=status,
             coexistence=len(log),behavior=len(rec['trials']),trials=rec['trials']))
    print(Counter(r['outcome']for r in results))
    save('replicas.json',results)
if __name__=='__main__':run()
