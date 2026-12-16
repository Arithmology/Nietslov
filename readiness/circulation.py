"""Generate all orientations, then infer which changes use a complete record from a bare table."""
from lib import *
from memory import reach,fair
from itertools import product,combinations

def build(tris,orientation):
    # All unoccupied contacts leave the receiver unchanged.
    states=sorted(set().union(*tris))
    t={x:{y:x for y in states}for x in states}
    for v,bit in zip(tris,orientation,strict=True):
        a,b,c=v if not bit else v[::-1]
        for x,y,z in [(a,b,c),(b,c,a),(c,a,b)]:
            assert t[x][y]==x
            t[x][y]=z
    return t

def step(t,p,who):
    x,y=p
    return (t[x][y],y) if who==0 else (x,t[y][x])

def infer(t):
    # No initial state, class labels, readout, input partition or timing passed here.
    g={p:tuple(step(t,p,i)for i in (0,1))for p in product(t,repeat=2)}
    R={p:reach(g,p)for p in g}
    cycles=sorted({tuple(sorted(r))for r in R.values()if len(r)>1 and all(R[p]==r for p in r)})
    inactive=[p for p in g if len(R[p])==1]
    assert len(cycles)==4 and len(inactive)+sum(map(len,cycles))==len(g)
    supports={x:[i for i,c in enumerate(cycles)if any(x in p for p in c)]for x in t}
    single={x for x in t if len(supports[x])==1}
    distributed=[p for c in cycles for p in c if not set(p)&single]
    rows=[]
    for i,c in enumerate(cycles):
        assert len(c)==6 and not any(fair(g,set(c)-{p})for p in c)
        entry=[p for p in c if p in distributed and step(t,p,0)!=p]
        if len(entry)!=1:continue
        p=entry[0];trace=[p];moves=[]
        for _ in range(6):
            a,=[j for j in (0,1)if g[p][j]!=p]
            moves.append(a);p=g[p][a];trace.append(p)
        assert trace[-1]==trace[0]
        if any(set(p)&single for p in c):
            assert moves==[0,1,0,1,0,1]
            a,b=trace[0];r=trace[1][0]
            assert supports[r]==[i]
            assert trace[:4]==[(a,b),(r,b),(r,a),(b,a)]
            assert trace[3:]==[(y,x)for x,y in trace[:4]]
            assert step(t,(r,b),0)==(r,b) and step(t,(r,a),1)==(r,a)
            rows.append(dict(start=a,peer=b,record=r,trace=trace,moves=moves))
    # A peer of this kind can only respond to a locally unique state.
    waiting=[x for x in t if x not in single and all(t[x][y]==x for y in t if y not in single)]
    return dict(cycles=cycles,labels=supports,unmoving=len(inactive),handoffs=rows,waiting=waiting)

def select():
    raw=next(r['example']for r in get('packing.json') if r['n']==8 and r['mixed'])
    counts=collections.Counter();chosen=None
    for bits in product(range(2),repeat=4):
        t=build(raw,bits);obs=infer(t)
        assert len(obs['handoffs'])==4
        counts[len(obs['waiting'])]+=1
        if chosen is None and len(obs['waiting'])==2:
            chosen=t,obs
    # Name the two parts of the square and then the four remaining states.
    t,obs=chosen
    labels=obs['labels']
    left=sorted(x for x in t if len(labels[x])==2 and x not in obs['waiting'])
    right=obs['waiting']
    r={(v['start'],v['peer']):v['record'] for v in obs['handoffs']}
    order=left+right+[r[x,y]for x in left for y in right]
    names=dict(zip(order,'ABCDKLMN',strict=True))
    T={names[x]:{names[y]:names[t[x][y]]for y in order}for x in order}
    return T,counts

def watch(t,order):
    # A third, one-way receiver uses the exact same table. It listens to X.
    x,y,z='ACC';trace=[x+y+z]
    for s in order:
        if s=='X':x=t[x][y]
        elif s=='Y':y=t[y][x]
        elif s=='Z':z=t[z][x]
        trace.append(x+y+z)
    return trace

def controls(t):
    def edit(x,y,z):
        f={k:v.copy()for k,v in t.items()};f[x][y]=z
        return f
    def run(f,w):
        p=('A','C');path=['AC']
        for who in w:
            p=step(f,p,'XY'.index(who));path.append(''.join(p))
        return path
    frozen=run(edit('C','K','C'),'XYXYXY')
    bypass=run(edit('K','C','A'),'YXXYXX')
    assert set(frozen[1:])=={'KC'} and bypass[:4]==['AC','AC','KC','AC']
    miss=watch(t,'ZXYXYXY')
    take=watch(t,'XZYXYXY')
    assert miss[0]==miss[-1] and all(s[2]=='C'for s in miss)
    assert take[-1]=='ACA'
    for k in (0,1,9,10000):
        assert run(t,'X'+'X'*k+'Y'+'Y'*k+'X')[-1]=='CA'
    return dict(frozen=frozen,bypass=bypass,miss=miss,take=take)

def main():
    T,counts=select();save('device.json',T)
    data=infer(get('device.json'));data.update(orientations=counts,controls=controls(T))
    save('circulation.json',data)
    print(counts,data['waiting'],data['unmoving'],data['handoffs'],data['controls'])
if __name__=='__main__':main()
