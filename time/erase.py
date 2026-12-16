"""Build the test outside the decoder, retain the truth only for scoring."""
from lib import *
from blind import *
import random
def dataset(n,seed):
    source=get('prior.json')['shapes']
    ground=[]
    for shape in source:
        r=max(i for i,j in shape)//2
        if 2*r>=n:break
        for a,b in itertools.product(range(n-2*r),repeat=2):
            ground.append(((r,a+r,b+r),[(a+i,b+j)for i,j in shape]))
    rng=random.Random(seed)
    P=list(itertools.product(range(n),repeat=2));rng.shuffle(P)
    pos={q:i for i,q in enumerate(P)}
    rng.shuffle(ground)
    events={i:frozenset(pos[q]for q in row)for i,(_,row) in enumerate(ground)}
    oracle={key:i for i,(key,row) in enumerate(ground)}
    truth={}
    for (s,x,y),k in oracle.items():
        if s==1:continue
        r=s//2
        h=oracle[r,x,y]
        b=frozenset([k,h,oracle[r,x+r,y],oracle[r,x-r,y],oracle[r,x,y-r],oracle[r,x,y+r]])
        truth[b]=(k,h,pos[x,y])
    return events,truth,oracle
def execute(n,seed,brute=False):
    events,truth,oracle=dataset(n,seed)
    blocks=smallest(events)if brute else local(events)
    if brute:assert blocks==local(events)
    pred,unknown=decode(events,blocks)
    assert blocks==set(truth)
    assert len(pred)+len(unknown)==len(blocks)
    correct=0;direction=0
    for b,(k,h,p)in truth.items():
        if k not in pred:continue
        q,h1,p1=pred[k]
        assert q==b-{k} and p==p1
        direction+=1
        if h1 is not None:
            assert h1==h
            correct+=1
    dist=Counter(tuple(sorted(v[2].values()))for v in relate(blocks).values())
    return dict(width=n,seed=seed,all_triples=brute,events=len(events),triple_count=math.comb(len(events),3)if brute else None,
                blocks=len(blocks),directed=direction,continuations=correct,ambiguous=len(unknown),
                profiles=[dict(degrees=p,count=c)for p,c in sorted(dist.items())])
if __name__=='__main__':
    data=[execute(n,219619+n,n<=11)for n in (5,7,8,9,10,11,12,16,17,21,24,32,33)]
    for row in data:print(row['width'],row['events'],row['blocks'],row['directed'],row['continuations'],row['profiles'],flush=True)
    save('erasure.json',data)
