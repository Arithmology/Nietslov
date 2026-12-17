"""Start with each historical contradiction in isolation. No candidate language or family decomposition."""
from families import get,save,old,permutations_of_rows,Matrix,inputs
from transport import orbit
from clauses import spans
from checks import real,lin,cmp,perform

def direct(R,r,balances,j,tests):
    good=r['working']
    G=permutations_of_rows(R)
    H=old(R,2)
    result=[]
    all_bases=[]
    for b in balances:
        t=b['target']
        w=b['weights']
        support=[i for i,v in enumerate(w)if v]
        assert [i for i in support if i not in good]==[t] and w[t]==1
        assert (Matrix(w).T*H).is_zero_matrix
        assert H[support,:].rank()==len(support)-1
        info=orbit(G,w)
        V=Matrix(sorted({tuple(w[i]for i in p)for p in G})).T
        basis=Matrix.hstack(*V.columnspace())
        all_bases.append(basis)
        assert H.row_join(basis).rank()==H.rank()+basis.cols
        only=spans(H.row_join(Matrix(w)),good)
        full=spans(H.row_join(basis),good)
        assert full==good
        # The same failed case can admit a second, different signed reconstruction.
        keys=good+[t]
        tags=['r'+str(i)for i in keys]
        for tag,Z in [('one',Matrix(w)),('all',basis)]:
            eq=[cmp(lin(tags,v),'==')for v in H.row_join(Z)[keys,:].T.tolist()if any(v)]
            tests.append((real(f's{j}t{t}'+tag,eq,cmp({'r'+str(t):1},'=='),
                 'This space rules out any further reconstruction of the same failure from successes.'),tag=='all'))
        # The old readings restricted to these records have exactly one blind contrast.
        labels=['r'+str(i)for i in support]
        A=[cmp(lin(labels,v),'==')for v in H[support,:].T.tolist()if any(v)]
        for i in support:
            if i==t:continue
            tests.append((real(f's{j}t{t}r{i}',A,cmp({'r'+str(i):1,'r'+str(t):-w[i]},'=='),
                 'Every balance on these records has the original signed coefficient ratio.'),True))
        tests.append((real(f's{j}t{t}exists',A,cmp({'r'+str(t):1},'=='),
                      'No balance on this support can include the failed record.'),False))
        result.append(dict(target=t,support=support,old_rank=H.rank(),old_on_support=H[support,:].rank(),
                           single_extras=sorted(set(only)-set(good)),after=full,
                           **{k:v for k,v in info.items()if k!='signed_sum'}))
    # Intersect the actual orbit spans with exact linear algebra.
    annihilator=Matrix.hstack(*(Matrix.hstack(*B.T.nullspace())for B in all_bases))
    intersection=Matrix.hstack(*annihilator.T.nullspace())
    assert H.row_join(intersection).rank()==H.rank()+intersection.cols
    assert spans(H.row_join(intersection),good)==good
    return result,intersection

def main():
    tests=[];results=[];bases=[]
    for j,(R,r,W)in enumerate(zip(inputs(),get('records.json'),get('previous.json'))):
        info,B=direct(R,r,W,j,tests)
        results.append(info);bases.append(B)
        print(j,[(s['target'],s['dimension'],s['single_extras'])for s in info])
    # Post hoc comparison only, unnecessary for the direct construction.
    from families import matrix
    for B,m in zip(bases,get('families.json')[0]):
        overlaps=[k for k,e in m['extra'].items()if not (B.T*matrix(e['columns'])).is_zero_matrix]
        assert len(overlaps)==1 and B.cols==m['extra'][overlaps[0]]['dim']
        print('matches',overlaps)
    save('direct.json',results)
    perform('historical',tests)
if __name__=='__main__':main()
