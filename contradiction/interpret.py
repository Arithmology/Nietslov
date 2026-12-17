"""Translate the anonymous families into familiar contrasts only after the fit."""
from families import *
def decode(R,m):
    counts=Counter(x for r in R for x in r)
    def of(n):return sorted(k for k,v in counts.items()if v==n)
    shared=of(18)
    U=sorted(x for x in shared if x==shared[0]or not any({x,shared[0]}<=r for r in R))
    V=sorted(set(shared)-set(U))
    bank=of(27)
    W=[sorted(x for x in of(9)if any({x,y}<=r for r in R))for y in bank]
    assert len(U)==len(V)==3 and len(bank)==2 and len(set(W[0]+W[1]))==6
    groups=[U,V,W[0]+W[1],bank]
    assert all(len(set(g)&r)==1 for g in groups for r in R)
    assert len({tuple(next(iter(set(g)&r))for g in groups[:3])for r in R})==len(R)
    def differences(tokens):
        return [Matrix([int(i in r)-int(tokens[-1] in r)for r in R])for i in tokens[:-1]]
    def mul(*factors):
        return [a.multiply_elementwise(b)for a in factors[0]for b in (mul(*factors[1:])if len(factors)>2 else factors[1])]
    u,v=map(differences,[U,V])
    w=differences(W[0])+differences(W[1])
    s=differences(bank)
    questions={'UV within':mul(u,v,w),'U or V within':mul(u+v,w),'UV bank':mul(u,v,s),'UV':mul(u,v),'U or V bank':mul(u+v,s)}
    result={}
    for name,C in questions.items():
        E=Matrix.hstack(*C)
        k,=[key for key,b in m['extra'].items()if not (matrix(b['columns']).T*E).is_zero_matrix]
        assert E.row_join(matrix(m['extra'][k]['columns'])).rank()==E.rank()==m['extra'][k]['dim']
        result[k]=name
    return dict(first=U,second=V,marks=bank,choices=W,reading=result)
if __name__=='__main__':
    out=[decode(R,m)for R,m in zip(inputs(),get('families.json')[0])]
    print(out)
    save('interpret.json',out)
