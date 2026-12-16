"""Work with endpoint pairs and observed paths only."""
from lib import *
from itertools import product
def partitions(word,groups=()):
    if not word:yield groups;return
    for i in range(len(groups)+1):
        more=list(groups)
        if i==len(more):more.append('')
        more[i]+=word[0]
        yield from partitions(word[1:],tuple(more))

def observations(cycle):
    return [(x,y,cycle[(i+1)%len(cycle)][0])for i,(x,y) in enumerate(cycle)]

def loops(cycle):
    double=cycle*2
    for length in range(1,len(cycle)+1):
        for i,(x,_) in enumerate(cycle):
            if double[i+length][0]==x:
                yield ''.join(y for _,y in double[i:i+length])

def apply(word,acts,start):
    for s in word:start=acts[s][start]
    return start

def infer(cycle):
    # A finite self-map in a product equal to the identity is bijective.
    # Enumerate just those columns. Unused columns remain arbitrary functions.
    S=sorted(set(''.join(cycle)))
    obs=observations(cycle)
    cycle_set={tuple(p)for p in cycle}
    poss=[g for g in partitions(''.join(S))
          if all(len({z for a,s,z in obs if a==x and s in group})<=1 for group in g for x in S)]
    histogram=collections.Counter(map(len,poss))
    assert len(poss)==57
    models=[{}];steps=[];known=set()
    for word in dict.fromkeys(loops(cycle)):
        new=sorted(set(word)-known)
        choices=[]
        for s in new:
            fixed={x:z for x,y,z in obs if y==s}
            X=sorted(set(S)-fixed.keys())
            choices.append([fixed|dict(zip(X,values))for values in itertools.permutations(sorted(set(S)-set(fixed.values())))])
        nxt=[]
        for m in models:
            for extra in product(*choices):
                acts=m|dict(zip(new,extra))
                if all(apply(word,acts,x)==x for x in S):nxt.append(acts)
        models=nxt;known.update(word)
        unknown=sum((x,y) not in cycle_set and y not in known for x,y in product(S,repeat=2))
        steps.append(dict(word=word,active=len(models),free=unknown,completions=len(models)*len(S)**unknown))
        if known==set(S) and len(models)==1:break
    M,=models
    assert all(M[y][x]==z for x,y,z in obs)
    assert all(apply(w,M,x)==x for w in set(loops(cycle)) for x in S)
    assert steps[-1]['word']=='CADFD' and steps[-2]['completions']==2401
    table={x:{y:M[y][x]for y in S}for x in S}
    # Recover the action of each state after the table is complete.
    paths={}
    for s in S:
        p=[S[0]]
        while M[s][p[-1]]not in p:p.append(M[s][p[-1]])
        if len(p)==len(S):paths[s]=p
    order=paths['B']
    shifts={}
    for s in S:
        k,={(order.index(M[s][x])-order.index(x))%len(S)for x in S}
        shifts[s]=k
    assert len(set(shifts.values()))==4
    return table,dict(groupings=histogram,steps=steps,order=order,shifts=shifts,
                      all_return_words=len(set(loops(cycle))))

def certify(cycle,table):
    # Independently solve the B and D permutation constraints over binary
    # incidence matrices. A square sending x to z means P(x)=y iff P(y)=z.
    S=sorted(table);obs=observations(cycle);records=[];tests=[]
    p={x:table[x]['B']for x in S}
    inv={y:x for x,y in p.items()}
    square_inverse={x:inv[inv[x]]for x in S}
    for letter,single,squared in [
        ('B',[(x,z)for x,y,z in obs if y=='B']+[(z,x)for x,y,z in obs if y in 'EG'],
           [(x,z)for x,y,z in obs if y=='C']),
        ('D',[(x,z)for x,y,z in obs if y=='D'],list(square_inverse.items()))]:
        variables={x+y:'int'for x,y in product(S,repeat=2)}
        a=[cmp({v:1},'>=')for v in variables]
        for x in S:
            a.extend([cmp({x+y:1 for y in S},'==',1),cmp({y+x:1 for y in S},'==',1)])
        a.extend(cmp({x+z:1},'==',1)for x,z in single)
        for x,z in squared:
            for y in S:
                if x+y!=y+z:a.append(cmp({x+y:1,y+z:-1},'=='))
        target=cmp({x+table[x][letter]:1 for x in S},'==',len(S))
        tests.append(claim('forced'+letter,dict(variables=variables,assumptions=a,target=target),
            'All seven entries of this permutation are forced under the return constraints.'))
    results=check(tests,records)
    assert all(e['status']=='supported'and e['details']['assumptions']=='sat'for e in results)
    save('return-checks.json',records)

if __name__=='__main__':
    from readout import orbit,control
    cycle=get('readout.json')['cycle']
    table,report=infer(cycle)
    report['starts']=sum(set(orbit(table,x+y)[1])==set(cycle)for x,y in product(table,repeat=2))
    report['trials']={mode:[control(table,p,mode) for p in ('AE','AG')] for mode in ('normal','delay','cut')}
    other=get('device.json')
    actions={y:{x:r[y]for x,r in other.items()}for y in table}
    report['other_matches']=[w for w in dict.fromkeys(loops(cycle))if len(w)<=5 and
       all(apply(w,actions,x)==x for x in table)]
    print(report)
    certify(cycle,table)
    save('returns.json',report);save('stable.json',table)
