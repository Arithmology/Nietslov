"""One learning procedure, three sources. Emit predictions before asking the evaluator."""
from lib import get,save
from worlds import apparatus,other
from learn import derive,distinguish,separate
from collections import Counter
import math
from sympy import Matrix

def dump(L):return sorted([sorted(w)for w in L])
def main():
    S,co,trial,audit,keys=apparatus()
    I,G=derive(S)
    fit,log=distinguish(I,co)
    # No field boundaries are passed to separate, including the ones just inferred.
    P,probes=separate(S,I,G,trial)
    inputs={'loop':dump(S)};learned={'loop':I};pred={'loop':dump(P)}
    reports={}
    save('probes.json',dict(assembly=log,chosen=fit,behavior=probes))
    save('predicted.json',pred)
    truth=audit()
    assert P==truth and set(S)<=truth and len(truth)==1024
    known=set(S)|{frozenset(v['bag'])for v in probes['trials']}
    assert len(known)==len(S)+len(probes['trials'])
    assert all(len({keys[i][0]for i in I['questions'][j]})==1 for j in I['systems'][fit])
    # All real additive invariants persist after seeing every positive. The
    # training rays span the entire nullspace, and hold on the full population.
    assert Matrix([r['weights']for r in I['laws']]).rank()==I['dim']
    assert all(sum(r['weights'][j]for j in t)==r['total'] for r in I['laws'] for t in truth)
    def row_sizes(info):
        return [sorted(len(info['questions'][j])for j in sys)for sys in info['systems']]
    def stats(D,U,F,candidates):
        return dict(tokens=len(set().union(*D)),seen=len(D),dim=F['dim'],extremes=len(F['laws']),
            binary_questions=len(F['questions']),coordinate_schemes=len(F['systems']),
            candidates=len(candidates),true=len(U),misses=len(U-set(candidates)),extras=len(set(candidates)-U))
    hide=min(P-known,key=sorted)
    # Removing a single unqueried member is observationally invisible.
    changed=truth-{hide}
    assert (truth&known)==(changed&known) and changed!=P
    reports['loop']=dict(stats(S,truth,I,G),widths=row_sizes(I),ambient=[math.prod(x)for x in row_sizes(I)],
        probes=len(probes['trials']),physical_tests=len(log),observed_good=len(known&truth),
        untouched_good=len(truth-known),untouched_candidates=len(set(G)-known),counterexample=sorted(hide),
        false_completion=sorted(min(set(G)-truth,key=sorted)),accepted=len(P),
        tested_bags=len(known),extra_final=0,missed_final=0)
    for name,X,T in other():
        info,candidates=derive(X)
        inputs[name]=dump(X);learned[name]=info;pred[name]=dump(candidates)
        assert T==set(candidates)
        reports[name]=stats(X,T,info,candidates)
    save('observations.json',inputs);save('learned.json',learned);save('predicted.json',pred)
    save('evaluation.json',dict(results=reports,labels_for_audit=keys))
    print(reports)
if __name__=='__main__':main()
