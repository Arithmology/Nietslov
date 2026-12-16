"""Recompute the entire rate vector after every transfer in a full sample."""
from laws import *
V=range(6)
edges=list(choose(V,2))
def rates(links,m):
    bins=collections.defaultdict(lambda:1)
    for (x,y),k in zip(edges,links):
        if k:
            if k<0:x,y=y,x
            bins[x,abs(k)]-=1;bins[y,abs(k)]+=1
    assert all(0<=v<=2 for v in bins.values())
    out={}
    for i,((x,y),k)in enumerate(zip(edges,links)):
        for t in ([-k]if k else [*range(-256,0),*range(1,257)]):
            u,v=(x,y)if t>0 else(y,x)
            a,b=bins[u,abs(t)],bins[v,abs(t)]
            if a and b<2:out[i,u,v,t]=m**((a==2)+(b==0))
    return out

def inspect(row):
    m=row['m'];example=row['first_match']
    links=example['links'];assert all(links)
    rates0=rates(links,m);assert len(rates0)==example['channels']==15
    events=[];matrix=[];T=[[i]*6 for i in V]
    for event,r in rates0.items():
        i,y,x,t=event
        modified=links.copy();modified[i]+=t
        new=rates(modified,m)
        changes=[(v,w,k,new.get(e,0)-rates0.get(e,0))for e in sorted(set(rates0)|set(new))
                 for j,v,w,k in [e]if j!=i and new.get(e)!=rates0.get(e)]
        back=new[i,x,y,-t]
        inputs=[v for v,w,k,d in changes if w==y and d>0]
        if inputs:T[x][y],=inputs
        events.append(dict(src=y,dst=x,kind=abs(t),rate=r,reverse=back,changes=changes))
        matrix.append([new.get(e,0)-rates0[e] if e[0]!=i else 0 for e in rates0])
    assert T==example['table']
    assert tuple(map(tuple,T))==renamed(reference(),tuple(example['relabel']))
    assert all(matrix[i][j]==matrix[j][i] for i,j in product(range(15),repeat=2))
    blocks=sorted({tuple(sorted([i]+[j for j,k in enumerate(r)if k]))for i,r in enumerate(matrix)})
    assert sorted(map(len,blocks))==[1,1,1,3,3,3,3]
    assert sum(len(t)for t in blocks)==len(set().union(*blocks))==15
    circuits=[]
    for group in blocks:
        if len(group)==1:continue
        vs=sorted({events[i][k]for i in group for k in ('src','dst')})
        assert len(vs)==3
        assert all(matrix[i][j]==m-1 for i,j in permutations(group,2))
        circuits.append(vs)
    h,_=parity(6,circuits)
    return dict(m=m,trial=example['trial'],epoch=example['epoch'],events=events,matrix=matrix,
                components=blocks,triples=circuits,addresses=h,table=T,relabel=example['relabel'])
if __name__=='__main__':
    data=[inspect(t)for t in get('response.json')if t['first_match']]
    print([(d['m'],d['trial'],d['epoch'])for d in data])
    save('direct.json',data)
