"""Exact invariant probabilities. At every tick every bit flips independently with probability a/b.
Rotation classes are used only to accelerate the analysis, never to change the dynamics."""
from rings import *
from math import comb
from fractions import Fraction as R

def rotations(n):
    def rot(x):return ((x<<1)|(x>>(n-1)))&((1<<n)-1)
    group={}
    for u in range(1<<n):
        if u in group:continue
        v=u
        while v not in group:group[v]=u;v=rot(v)
    names=sorted(set(group.values()))
    return names,[names.index(group[x]) for x in range(1<<n)]

def transition(n,F,a,b):
    reps,L=rotations(n)
    M=[[0]*len(reps) for x in reps]
    weights=[a**k*(b-a)**(n-k) for k in range(n+1)]
    for i,x in enumerate(reps):
        for v,j in enumerate(L):
            M[i][j]+=weights[(F[x]^v).bit_count()]
        assert sum(M[i])==b**n
    return M,L

def setup(M,big,label):
    v=[f'p{i}' for i in range(len(M))]
    asm=[cmp({k:1},'>=') for k in v]+[cmp(dict.fromkeys(v,1),'==',1)]
    for j,k in enumerate(v):
        d={u:M[i][j] for i,u in enumerate(v)}
        d[k]-=big
        asm.append(cmp({k:x for k,x in d.items() if x},'=='))
    spec=dict(variables=dict.fromkeys(v,'real'),assumptions=asm,target=cmp({v[0]:1},'=='))
    return claim(label,spec,'The stationary probability of the first rotation class vanishes.')

def unpack(ev,M,L,big):
    assert ev['status']=='counterexample'
    sol=ev['counterexample']['assignments']
    p=[R(sol[f'p{i}']) for i in range(len(M))]
    assert sum(p)==1 and min(p)>0
    assert all(sum(x*row[j] for x,row in zip(p,M))==big*p[j] for j in range(len(p)))
    count=collections.Counter(L)
    return [p[j]/count[j] for j in L]

def full_check(F,p,n,a,b):
    # Independent scatter followed by one two-point mixing operation per bit.
    q=[R(0)]*len(F)
    for i,j in enumerate(F):q[j]+=p[i]
    for i in range(n):
        q=[((b-a)*q[j]+a*q[j^(1<<i)])/b for j in range(len(q))]
    assert q==p

def experiment(items):
    records=[];rows=[]
    for n,k,a,b in items:
        F=table(n,k);M,L=transition(n,F,a,b)
        c=setup(M,b**n,f'stationary{n}r{k}p{a}q{b}')
        ev=check([c],records)[0]
        p=unpack(ev,M,L,b**n)
        full_check(F,p,n,a,b)
        cycles=outcomes(n,k)['cycles']
        moving=[x for c in cycles if c['delay'] and len(c['cycle'])>1 for x in c['cycle']]
        recurring=[x for c in cycles for x in c['cycle']]
        alt=[x for x in range(1<<n) if (x^(((x<<1)|(x>>(n-1)))&((1<<n)-1)))==(1<<n)-1]
        rows.append(dict(n=n,k=k,a=a,b=b,moving=str(sum(p[x] for x in moving)),recurrent=str(sum(p[x] for x in recurring)),
                         alternating=str(sum(p[x] for x in alt)),distribution=list(map(str,p))))
    return rows,records

if __name__=='__main__':
    items=[(6,k,1,100) for k in range(256)]
    items.extend((6,k,1,b) for k in (50,178,179,48,32,170,23) for b in (2,4,10,20,50,200,500,1000,10000))
    rows,records=experiment(items)
    save('stationary.json',rows);save('stationary-checks.json',records)
    print(len(rows),[(r['k'],round(float(R(r['moving'])),6)) for r in rows[:256] if R(r['moving'])>0])
