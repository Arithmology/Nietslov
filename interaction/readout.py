"""The only input here is device.json. Separate the ordinary update from diagnostics."""
from lib import get,save
from itertools import product,combinations
from collections import Counter

def update(F,pair):
    a,b=pair
    return F[a][b]+F[b][a]

def orbit(F,s):
    t=[]
    while s not in t:t.append(s);s=update(F,s)
    j=t.index(s)
    return t[:j],t[j:]

def control(F,pair,mode):
    # Hold the outbound effect of the first participant at its initial value
    # either just for step 2 or for the remainder of this diagnostic.
    x,y=pair;out=[pair]
    for i in range(8):
        wire=pair[0] if mode=='cut' or (mode=='delay' and i==1) else x
        x,y=F[x][y],F[y][wire]
        out.append(x+y)
    return out

def find_order(arrows,states):
    result=[]
    for label,edges in arrows.items():
        for start in states:
            path=[start]
            while path[-1] in edges and edges[path[-1]]not in path:
                path.append(edges[path[-1]])
            if len(path)==len(states) and path[-1]not in edges:
                result.append((label,path[::-1]))
    return result

def analyze(F):
    # Equivalence here is of immediate effects in every receiving state.
    # A participant need not store or compare these vectors.
    classes={}
    for s in F:
        signature=tuple(F[t][s] for t in F)
        classes.setdefault(signature,[]).append(s)
    labels={x:''.join(v)for v in classes.values()for x in v}
    signals=sorted(set(labels.values()))
    assert all((F[z][x]==F[z][y])==(labels[x]==labels[y])
               for z,x,y in product(F,repeat=3))
    starts={};longest=[]
    for x,y in product(F,repeat=2):
        transient,c=orbit(F,x+y)
        starts[x+y]=[len(transient),len(c)]
        if len(c)>len(longest):longest=c
    C=longest
    assert len(C)==18 and all((v[1]==18)==(p[0]!=p[1]) for p,v in starts.items())
    assert max(v[0]for p,v in starts.items()if p[0]!=p[1])==2
    partial={label:{}for label in signals}
    for x,y in C:partial[labels[y]][x]=F[x][y]
    (unit,order),=find_order(partial,F)
    h={s:i for i,s in enumerate(order)}
    value={}
    for e,edges in partial.items():
        k,={h[b]-h[a]for a,b in edges.items()}
        value[e]=k
    assert value[unit]==-1
    # Find repeated circumstances with a silent first response, a changed
    # return condition and a usable difference on the third reception.
    trials=[]
    for i,j in combinations(range(len(C)),2):
        a,b=C[i],C[j]
        if a[0]!=b[0] or labels[a[1]]!=labels[b[1]]:continue
        L,R=control(F,a,'normal'),control(F,b,'normal')
        if not (a[1]==L[1][1] and b[1]==R[1][1]):continue
        if any(L[t][0]!=R[t][0]for t in range(3)):continue
        if labels[L[3][0]]==labels[R[3][0]]:continue
        if labels[L[2][1]]==labels[R[2][1]]:continue
        trials.append({name:[control(F,p,name)for p in (a,b)]for name in ['normal','delay','cut']})
    assert len(trials)==1
    trial=trials[0]
    for mode in ('delay','cut'):
        a,b=trial[mode];assert a[3][0]==b[3][0]
    a,b=trial['cut'];assert all(x[0]==y[0]for x,y in zip(a,b))
    # The outgoing branch is physically discriminable at the next receiver.
    a,b=trial['normal']
    assert all(F[y][a[3][0]]!=F[y][b[3][0]]for y in F)
    # Distinct consecutive effects that reach the same local state as one contact.
    examples=[]
    for i,(x,y) in enumerate(C):
        u,v=C[(i+1)%18];z=C[(i+2)%18][0]
        if y!=v or len({x,u,z})!=3:continue
        for t,w in C:
            if x==t and F[t][w]==z:examples.append(dict(twice=[x+y,u+v],once=t+w,end=z))
    assert examples
    return dict(classes=signals,labels=labels,starts=starts,cycle=C,partial=partial,
                h=h,value=value,unit=unit,experiment=trial,composition=examples)
if __name__=='__main__':
    out=analyze(get('device.json'))
    save('readout.json',out)
    print(out['classes'],out['h'],out['value'],out['experiment'],out['composition'])
