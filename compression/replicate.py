"""New seeds and codebooks. Abstain on every ambiguity, with no tie breaking."""
from source import family,sample,write,codebook,hide
from infer import discover,splits,predict
from collections import Counter
universe=family();stats=[];sizes=(16,32,64,128)
for seed in range(32):
    data=sample(universe,seed,max(sizes))
    truth={hide(t,codebook(1000000000+seed)) for t in universe}
    for n,hits in discover(data,sizes).items():
        pairs=splits(hits)
        assert pairs
        status='ambiguous'
        if len(pairs)==1:status='exact' if truth==predict(pairs[0]) else 'wrong'
        stats.append(dict(seed=seed,n=n,hits=len(hits),partitions_and_keys=len(pairs),outcome=status))
    print(seed,stats[-2:],flush=True)
write('replicas.json',stats)
print(Counter((s['n'],s['outcome'])for s in stats))
