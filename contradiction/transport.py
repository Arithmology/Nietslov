"""Test whether the broken balance itself must belong to every adequate vocabulary."""
from checks import *
from collections import Counter

def orbit(G,w):
    n=len(w)
    variants=Counter(tuple(w[j]for j in p)for p in G)
    S=[[0]*n for _ in w]
    stab=0
    for p in G:
        v=[w[j]for j in p]
        if v==w:sign=1
        elif v==[-z for z in w]:sign=-1
        else:continue
        stab+=1
        for i,j in enumerate(p):S[i][j]+=sign
    U=Matrix(list(variants))
    S=Matrix(S)
    x=Matrix(w)
    assert S==S.T and S*x==stab*x and S*S==stab*S
    rank=S.rank()
    if rank==1:assert S*(x.dot(x))==stab*x*x.T
    return dict(distinct=len(variants),dimension=U.rank(),stabilizer=stab,rank=rank,
                signed_sum=[list(map(int,r))for r in S.tolist()])

def certify(prefix,w,O):
    S=Matrix(O['signed_sum'])
    x=Matrix(w)
    labels=['f'+str(i)for i in range(len(w))]
    rule=[cmp(lin(labels,w),'==',int(x.dot(x)))]
    # For arbitrary responses with the same discrepancy as w, is S f fixed?
    for i in range(len(w)):
        if not any(S[i,:]):continue
        target=cmp(lin(labels,S[i,:]),'==',int(O['stabilizer']*w[i]))
        strong=all(S[i,j]*x.dot(x)==O['stabilizer']*w[i]*w[j] for j in range(len(w)))
        yield real(prefix+'row'+str(i),rule,target,
                   'After taking the signed sum, this coordinate is fixed by the observed discrepancy.'),strong
    yield real(prefix+'survives',rule,cmp(lin(labels,x.T*S),'==',int(O['stabilizer']*x.dot(x))),
               'The signed sum preserves the discrepancy up to the exact stabilizer size.'),True

def explore(R,m,d,good,j,tests):
    G=permutations_of_rows(R)
    details={}
    for clause in d['clauses']:
        t=next(i for i in d['smallest_covers'][0]if clause in d['witnesses'][str(i)])
        w=d['witnesses'][str(t)][clause]
        info=orbit(G,w)
        tests.extend(certify('p'+str(j)+clause,w,info))
        v=Matrix(w)
        comps={}
        for name,b in m['extra'].items():
            E=matrix(b['columns'])
            component=E*(E.T*E).inv()*E.T*v
            if component.is_zero_matrix:continue
            u=primitive(component)
            assert v.dot(Matrix(u))!=0
            comps[name]=u
        assert set(comps)==set(clause)
        assert info['dimension']==sum(m['extra'][k]['dim']for k in clause)
        print(j,t,clause,[(k,v)for k,v in info.items()if k!='signed_sum'])
        details[clause]=dict(target=t,projections=comps,**info)
    # Retaining only renamings that preserve observed outcomes is strictly weaker.
    kept=set(good)
    K=[p for p in G if {p[i]for i in good}==kept]
    t=details[d['clauses'][0]]['target']
    special={p[t]for p in K}
    v=[int(i not in kept)for i in range(len(R))]
    u=[x+int(i in special)for i,x in enumerate(v)]
    assert all([u[i]for i in p]==u for p in K)
    assert base_matrix(m).row_join(matrix([u,v])).rank()==base_matrix(m).cols+2
    print('outcome-preserving',len(K),'orbit',sorted(special))
    return dict(details=details,with_outcomes=len(K),second_patch=u,first_patch=v)

if __name__=='__main__':
    tests=[]
    rows=[explore(R,m,d,r['working'],j,tests) for j,(R,m,d,r) in enumerate(zip(
        inputs(),get('families.json')[0],get('clauses.json')[0],get('records.json')))]
    save('transport.json',rows)
    perform('transport',tests)
