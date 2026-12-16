"""Compare returns only when both sequences are physically reachable."""
from lib import *
from unclocked import graph,strong,algebra,witness,op
from itertools import product,permutations,combinations


def repeated(t):
    power=t
    for _ in t:
        fixed=sum(i==j for i,j in enumerate(power))
        if fixed:return fixed==len(t)
        power=op(power,t)
    return False

def conflict(T):
    # Memoize all pairs of local histories with the same received word.
    # Updates to the two partners are independent. First-part updates
    # consume a common signal, so they occur together in the comparison.
    S=range(len(T))
    for a,b in combinations(S,2):
        paths={(a,y,b,y):''for y in S}
        stack=list(paths)
        while stack:
            key=stack.pop()
            x,y,u,v=key;seq=paths[key]
            if (x==a)!=(u==b):return [a,b,seq,x,u]
            moves=[((x,T[x][y],u,v),''),((x,y,u,T[u][v]),'')]
            if y==v:moves.append(((T[y][x],y,T[v][u],v),str(y)))
            for nextkey,step in moves:
                if nextkey in paths:continue
                paths[nextkey]=seq+step
                stack.append(nextkey)

def runall(n):
    S=range(n);maps=[m for m in permutations(S) if repeated(m)]
    stats=collections.Counter();samples={}
    for T in product(maps,repeat=n):
        if not strong(graph(T)):continue
        stats['strong']+=1
        alias=1<len(set(T))<n
        if alias:stats['aliases']+=1
        test=witness(T);bad=conflict(T)
        if test:stats['probe']+=1
        if bad:
            samples.setdefault('failure',dict(T=T,conflict=bad))
            continue
        stats['consistent']+=1
        commute=all(op(u,v)==op(v,u)for u,v in combinations(T,2))
        if commute:stats['commuting']+=1
        if alias:stats['consistent_alias']+=1
        if commute and algebra(T)['cyclic']:stats['all_cyclic']+=1
        if not test:continue
        stats['consistent_probe']+=1
        if commute:
            kind='cyclic' if algebra(T)['cyclic']else 'noncyclic'
        else:kind='noncommuting'
        stats[kind]+=1
        samples.setdefault(kind,dict(T=T,test=test))
    return dict(n=n,uniform=len(maps),counts=stats,examples=samples)
def larger():
    # A boundary example using permutations of three objects. Enumerate
    # their left actions on the six possible orderings.
    G=list(permutations(range(3)))
    reg=[tuple(G.index(op(g,h))for h in G)for g in G]
    T=tuple(reg[i]for i in [1,2,1,1,3,3])
    assert strong(graph(T)) and witness(T) and conflict(T)is None
    assert op(T[0],T[1])!=op(T[1],T[0])
    return dict(T=T,test=witness(T),first=op(T[0],T[1]),second=op(T[1],T[0]))

if __name__=='__main__':
    from unclocked import closed
    data=[runall(n)for n in (2,3,4)]
    for row,other in zip(data,get('unclocked.json')['survey'],strict=True):
        c=row['counts']
        assert c['consistent']==c['commuting']==c['all_cyclic']==other['counts']['strong']
        assert c['consistent_probe']==c['cyclic']==other['counts'].get('probe',0)
    ex=larger();records=[]
    assert check([closed(graph(ex['T']),range(36),'six')],records)[0]['status']=='supported'
    save('access-checks.json',records)
    print([x['counts']for x in data])
    save('access.json',dict(survey=data,six=ex))
