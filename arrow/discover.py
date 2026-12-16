"""Find the smallest forced relations without prescribing geometry or spacing."""
from closed import step,translate,save,math
from itertools import product,combinations
def scan(w):
    # A finite square in the infinite system. The padding prevents wrap.
    n=4*w
    H=[(1,0)]
    for i in range(w-1):H.append(step(H[-1],n))
    labels={(i,j):translate(H[i],n,j)for i,j in product(range(w),repeat=2)}
    singles={v:k for k,v in labels.items()}
    assert 0 not in singles and len(singles)==len(labels)
    pairs={labels[a]^labels[b]:(a,b)for a,b in combinations(labels,2)}
    assert len(pairs)==math.comb(len(labels),2) and not set(singles)&set(pairs)
    # A five-term dependence consists of one cell and two pairs.
    # Translate each candidate to touch the first row and first column.
    shapes=set()
    for j in range(w):
        a=0,j
        for p,(b,c) in pairs.items():
            d=labels[a]^p
            if d in pairs:
                s=tuple(sorted([a,b,c,*pairs[d]]))
                assert len(set(s))==5
                if min(t[1] for t in s)==0:shapes.add(s)
    locations=sum((w-max(x for x,y in s))*(w-max(y for x,y in s))for s in shapes)
    return dict(width=w,cells=len(labels),subsets5=math.comb(len(labels),5),
                pairs=len(pairs),pair_queries=w*len(pairs),smaller_dependencies=0,
                dependencies5=locations,shapes=sorted(shapes))
if __name__=='__main__':
    data=scan(33)
    print(data)
    save('discovery.json',data)
