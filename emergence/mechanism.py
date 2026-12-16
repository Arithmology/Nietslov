"""Interventions, single-fault recovery, and a bound for the weak-noise limit."""
from distribution import *

def symbol(t,n=6):return format(t,f'0{n}b')
def clock(k):
    F=table(6,k);cycles,P,D=decomposition(F);C={21,42}
    assert F[21]==42 and F[42]==21
    R=set(P.values()); B={x for x in P if P[x] in C}
    paths=[]
    for x in sorted(C):
        for j in range(6):
            w=x^(1<<j)
            paths.append(dict(clean=symbol(x),site=5-j,after=[symbol(w),symbol(F[w]),symbol(F[F[w]])],
                restored=P[w]==x,ticks=D[w] if P[w]==x else None))
    transitions={symbol(x):sum((x^(1<<j)) in B for j in range(6)) for x in sorted(R)}
    return dict(rule=k,clean_cycles=len(cycles),basin=sorted(B),max_transient=max(D.values()),
         recurrent_to_basin=transitions,corrected=sum(p['restored'] for p in paths),faults=paths)

def hazard():
    # Bound mass spent off the designated cycle using only stationarity and edit counts.
    c=clock(50);assert len(c['basin'])==32 and c['max_transient']==3
    assert min(c['recurrent_to_basin'].values())==2
    assert c['corrected']==12
    records=[];cs=[]
    # Uniform symbolic inequality for all 0 < p <= 1/100. Divide the balance
    # inequality by p. 2(1-p)^5 exceeds 1.9 in this range, checked by intervals.
    exp=2
    for _ in range(5):exp=['*',exp,['-',1,'p']]
    case=dict(box={'p':[0,'1/100']},expression=exp,target=['19/10',2])
    cs.append(claim('inflow',case,'The lower bound for single-error entrance into the basin is at least 1.9 times the per-bit noise rate.','interval'))
    # t <= 18p since 3 clean transitions put every state on a cycle.
    # From the target cycle exit needs >= 2 faults, prob <= 15p².
    # Basin transients can exit only on a fault, prob <= 6p per state.
    # r covers recurrent states outside. o is the total probability outside the clock.
    z=dict(variables=dict.fromkeys(('p','t','r','o'),'real'),assumptions=[
        cmp({'p':1},'>'),cmp({'p':100},'<=' ,1),
        cmp({'t':1,'p':-18},'<='),cmp({'r':19,'p':-150,'t':-60},'<='),
        cmp({'o':1,'r':-1,'t':-1},'=='),*[cmp({v:1},'>=') for v in ('t','r','o')]],
        target=cmp({'o':1,'p':-83},'<='))
    cs.append(claim('concentration',z,'Under these stationary flux bounds, mass outside the alternating pair is at most 83 times p.'))
    assert all(e['status']=='supported' for e in check(cs,records))
    return records

def response(k,pnum,den):
    # Independently triggered asynchronous sites. Only the chosen site updates.
    F=table(6,k);N=6
    reps,L=rotations(N)
    M=[[0]*len(reps) for i in reps]
    def edges(x):
        for j in range(N):
            mark=1<<j
            y=(x&~mark)|(F[x]&mark)
            yield y,den-pnum
            yield y^mark,pnum
    for i,x in enumerate(reps):
        for y,w in edges(x):M[i][L[y]]+=w
    records=[]
    ev=check([setup(M,N*den,f'async{k}q{den}')],records)[0]
    p=unpack(ev,M,L,N*den)
    q=[R(0)]*64
    for x,v in enumerate(p):
        for y,w in edges(x):q[y]+=v*w/(N*den)
    assert p==q
    return dict(k=k,p=str(R(pnum,den)),mass=str(p[21]+p[42]),uniform=str(p[0]+p[-1])),records

def main():
    clean=[];protect=[];data={}
    for k in range(256):
        F=table(6,k)
        if (F[21],F[42])!=(42,21):continue
        clean.append(k)
        stats=clock(k)
        if stats['corrected']==12:protect.append(k)
        if k in (50,51,48,178,179,170,32):data[k]=stats
    assert len(clean)==64 and protect==[50,178,179]
    # Conditional table characterization. Derive which bits are forced,
    # then check the remaining full assignments by exhaustive enumeration.
    bits={f'{i:03b}':sorted(set((k>>i)&1 for k in protect)) for i in range(8)}
    print('clean,robust,entries',len(clean),protect,bits)
    records=hazard()
    extra,recs=experiment([(6,51,1,b) for b in (2,4,10,20,50,200,500,1000,10000)])
    assert all(R(row['alternating'])==R(1,32) for row in extra)
    records.extend(recs)
    async_rows=[]
    for k in (50,51,178,179):
        for den in (10,100,1000):
            row,recs=response(k,1,den);records.extend(recs);async_rows.append(row)
    save('controls-checks.json',records)
    save('controls.json',dict(clean=clean,protected=protect,entries=bits,detail=data,
        rule51extra=extra,asynchronous=async_rows))
    print([(a['k'],a['p'],float(R(a['mass']))) for a in async_rows])
if __name__=='__main__':main()
