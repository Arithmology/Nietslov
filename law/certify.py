"""Independent Milfoil constraints on capacity, local routing and completion."""
from lib import *
from itertools import combinations as choose,permutations
from count import counts
def eqset(name,variables,conditions,target,description):
    return claim(name,dict(variables={v:'int'for v in variables},assumptions=conditions,target=target),description)
def terms(S,coeff=1):return {x:coeff for x in S}
def var(t):return 't'+''.join(map(str,t))
def bounds(n):
    V=range(n);edges=list(choose(V,2))
    E={(x,y):f'a{x}{y}'for x,y in permutations(V,2)}
    A=[cmp({v:1},'>=')for v in E.values()]
    A.extend(cmp({E[x,y]:1,E[y,x]:1},'<=',1)for x,y in edges)
    for x in V:
        A.append(cmp({v:(1 if i==x else -1)for (i,j),v in E.items() if x in (i,j)},'=='))
    count=terms(E.values());nonempty=A+[cmp(count,'>=',1)];three=A+[cmp(count,'==',3)]
    def test(name,a,t,txt):return eqset(name+str(n),E.values(),a,t,txt)
    yield test('minimum',nonempty,cmp(count,'>=',3),'Any nonempty balanced type uses at least three links.'),True
    # By site symmetry this bound applies at every vertex. Adding those
    # outgoing bounds counts every directed link exactly once.
    degree=[cmp({E[x,y]:1 for y in V if y!=x},'<=',(n-1)//2)for x in V]
    yield test('vertex',A,degree[0],'The chosen site has at most half its links outgoing.'),True
    yield test('maximum',A+degree,cmp(count,'<=',n*((n-1)//2)),'Adding the proved degree bounds gives the total capacity.'),True
    yield test('turn',three+[cmp({E[0,1]:1,E[1,2]:1},'==',2)],cmp({E[2,0]:1},'==',1),'A balanced three-link type containing a two-step path must close that path.'),True
    yield test('reverse',nonempty,cmp({E[1,0]:1},'=='),'No current can go from site 1 to 0.'),False
    yield test('branch',three,cmp({E[0,x]:1 for x in V if x},'<=',1),'At most one link of a three-link balanced type exits any given site.'),True
    if n>=5:
        yield test('larger',nonempty,cmp({E[0,x]:1 for x in V if x},'<=',1),'Any admissible flow has at most one continuation for each type.'),False
    if n>5:
        k=4 if n==6 else 7
        # The local edge encodings above show all summands have size at
        # least three. Here a variable is the size of one nonempty type.
        z=['m'+str(i)for i in range(k)]
        B=[cmp({v:1},'>=',3) for v in z]+[cmp(terms(z),'<=',n*((n-1)//2))]
        yield eqset('saturated'+str(n),z,B,cmp({z[0]:1},'==',3),'At maximal diversity, a chosen type has precisely three links.'),True

def constraints(n):
    V=range(n);names=list(choose(V,3))
    T=[var(t)for t in names]
    A=[cmp({v:1},'>=')for v in T]
    for e in choose(V,2):
        A.append(cmp({var(t):1 for t in names if set(e)<=set(t)},'<=',1))
    A.append(cmp(terms(T),'==',4 if n==6 else 7))
    return T,A

def completion(r):
    n=r['n'];T,A=constraints(n)
    for i,rec in enumerate(r['systems']):
        lines=rec['triples']
        for j,t in enumerate(lines):
            rest=[var(u) for u in lines if u!=t]
            fixed=cmp(terms(rest),'==',len(rest))
            yield eqset(f'missing{n}_{i}_{j}',T,A+[fixed],cmp({var(t):1},'==',1),
                    'The other complete circuits and the capacity bound force this missing unordered circuit.'),True
    V=range(n)
    for i in V:
        count={var(t):1 for t in choose(V,3)if i in t}
        yield eqset(f'degree{n}_{i}',T,A,cmp(count,'==',2 if n==6 else 3),
                    'This site participates in the same number of records in every maximal configuration.'),True
    # Delete two circuits. Whether an alternative completion exists is
    # determined independently by the census, not supplied to Milfoil.
    pack=[set(map(var,x['triples']))for x in r['systems']]
    for j,k in choose(range(4 if n==6 else 7),2):
        lines=r['systems'][0]['triples']
        rest=set(map(var,lines))-{var(lines[j]),var(lines[k])}
        possible=sum(rest<=v for v in pack)
        yield eqset(f'two{n}_{j}_{k}',T,A+[cmp(terms(sorted(rest)),'==',len(rest))],
                    cmp(terms(sorted(pack[0])),'==',len(lines)),
                    'Even with two circuits hidden this particular completion is unique.'),possible==1

def parity_checks(r):
    n=r['n'];s=r['systems'][0];V=range(n)
    H=['b'+str(x)for x in V]
    P=['p'+str(x)for x in V]
    A=[cmp({v:1},op,k)for v in H for op,k in [('>=',0),('<=',1)]]
    for i,t in enumerate(s['triples']):
        A.append(cmp(terms([H[x]for x in t])|{P[i]:-2},'=='))
    for i,j in choose(V,2):
        yield eqset(f'separate{n}_{i}_{j}',H+P,A,cmp({H[i]:1,H[j]:-1},'=='),
                 'Every even binary marking identifies these two sites.'),False
    if n==6:
        present=set(tuple(e)for t in s['triples']for e in choose(t,2))
        pairs=sorted(set(choose(range(6),2))-present)
        for i,j in choose(range(3),2):
            c={H[x]:1 for x in pairs[i]+pairs[j]}
            # The sum on the two pairs must be even. Test both odd alternatives
            # with a slack variable for exact equality to avoid assuming parity.
            for odd in (1,3):
                U=[];b='w'
                U+=[cmp({b:1},'>='),cmp({b:1},'<=',1),
                    cmp(c|{b:4},'<=',4+odd),cmp(c|{b:-4},'>=',odd-4)]
                yield eqset(f'gap{i}_{j}_{odd}',H+P+[b],A+U,cmp({b:1},'=='),
                        'Every even marking gives the same XOR for both missing pairs.'),True

def run_all():
    groups={'shape':list(itertools.chain.from_iterable(bounds(n)for n in range(3,8)))}
    for r in get('laws.json')['census']:
        groups['complete'+str(r['n'])]=list(completion(r))
        groups['parity'+str(r['n'])]=list(parity_checks(r))
    for label,q in groups.items():
        rec=[];cases,expected=zip(*q)
        result=audit(list(cases),rec)
        for r,v in zip(result,expected,strict=True):
            assert (r['status']=='supported')==v and r['details']['assumptions']=='sat',r
        save(label+'-checks.json',rec)
        print(label,collections.Counter(e['status']for e in result),flush=True)
if __name__=='__main__':run_all()
