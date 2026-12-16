"""Reconstruct equivalent families by overlap. Rank gives the arrow between them."""
from blind import *
from erase import dataset
from field import dim,save
from itertools import product
def classes(events,blocks):
    R=relate(blocks)
    who={i:i for i in events}
    def find(i):
        while who[i]!=i:who[i]=who[who[i]];i=who[i]
        return i
    for b,(q,h,d) in R.items():
        aligned=b-q
        if not aligned:continue
        k=next(iter(aligned))
        for i in aligned:who[find(i)]=find(k)
    group=defaultdict(set)
    for i in events:group[find(i)].add(i)
    return list(group.values())

def implies(source,target):
    # All checks in the target follow from the source iff adding the
    # target's rows does not increase binary rank.
    return dim(source+target)==len(source)

def inspect(n,seed):
    events,truth,oracle=dataset(n,seed)
    blocks=local(events);raw=classes(events,blocks)
    # A missing partner at the border can leave checks in singleton components.
    groups=[g for g in raw if len(g)>1]
    shapes=[frozenset.union(*(events[i]for i in g))for g in groups]
    matrices=[[mask(events[i])for i in g]for g in groups]
    assert all(dim(W)==len(W)for W in matrices)
    relation={(i,j)for i,a in enumerate(shapes)for j,b in enumerate(shapes)if i!=j and b<=a and implies(matrices[i],matrices[j])}
    arrows={(i,j)for i,j in relation if not any((i,k)in relation and (k,j)in relation for k in range(len(groups)))}
    index={v:k for k,v in oracle.items()};rows=[]
    for i,g in enumerate(groups):
        label={(s,x%s,y%s)for s,x,y in (index[k]for k in g)}
        assert len(label)==1
        r,x,y=next(iter(label))
        children=sorted(v for u,v in arrows if u==i)
        parents=sorted(u for u,v in arrows if v==i)
        siblings=[shapes[j]for j in children]
        assert len(parents)<=1
        assert all(not a&b for a,b in combinations(siblings,2))
        rows.append(dict(group=i,rank=len(g),size=len(shapes[i]),spacing=r,offset=[x,y],parents=parents,
                         children=children,covered=sum(map(len,siblings))))
    for i,j in relation:
        assert rows[i]['spacing']<rows[j]['spacing']
    print(n,len(groups),len(relation),len(arrows),Counter((r['spacing'],r['size'],r['rank'],len(r['children']),r['covered'])for r in rows))
    return dict(width=n,singletons=sum(len(g)==1 for g in raw),nodes=rows,covers=sorted(arrows),
                all_strict=sorted(relation))
if __name__=='__main__':
    save('tree.json',[inspect(n,15426+n)for n in [13,16,24,32,33]])
