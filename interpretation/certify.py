"""Fresh solver checks on the objects the learner inferred."""
from lib import *
from fractions import Fraction as Q
def enumproof(tag,rows,n,solutions):
    # Exclude every reported 0/1 solution, and seek one more. A switch keeps
    # premises satisfiable even for a world without any complete coordinate scheme.
    names=[f'a{i}' for i in range(n)]
    variables=dict.fromkeys(names+['on'],'int')
    asm=[cmp({v:1},op,rhs)for v in variables for op,rhs in [('>=',0),('<=',1)]]
    asm.extend(cmp({v:1,'on':-1},'<=')for v in names)
    for row in rows:
        asm.append(cmp({**{names[i]:1 for i in row},'on':-1},'=='))
    for sol in solutions:
        assert all(len(set(sol)&set(row))==1 for row in rows)
        asm.append(cmp({**{names[i]:1 for i in sol},'on':1-len(sol)},'<='))
    return claim('complete'+tag,dict(variables=variables,assumptions=asm,target=cmp({'on':1},'==')),
                 'No further binary solutions exist after excluding the reported exact covers.')
def recover(L,law,tag):
    w=law['weights'];ids=[i for i,v in enumerate(w)if v]
    variables={f'a{j}':'real'for j in ids}
    rows={tuple(sorted(set(r)&set(ids))) for r in L}
    asm=[cmp({v:1},'>=')for v in variables]
    asm.extend(cmp({f'a{j}':1 for j in r},'==',1)for r in sorted(rows))
    return claim('recover'+tag,dict(variables=variables,assumptions=asm,
        target=cmp(dict.fromkeys(variables,1),'==')),'No nonnegative unit-total law exists on this support.')
def affine(L,n,t,tag):
    v=[f'a{i}'for i in range(n)];var=dict.fromkeys(v+['k'],'real')
    def form(w):return cmp({**{v[i]:1 for i in w},'k':-1},'==')
    return claim('affine'+tag,dict(variables=var,assumptions=list(map(form,L)),target=form(t)),
          'Every real additive equality on the examples also holds on this tested record.')
def split_case(L,probe):
    # Check every eliminated split using only the two actual source records
    # witnessing the recombination and a negative behavioral answer.
    ids=[f'd{i}'for i in range(len(probe['cuts']))]
    asm=[cmp({v:1},'>=')for v in ids]+[cmp(dict.fromkeys(ids,1),'==',1)]
    for q in probe['trials']:
        if q['accepted'] or q['stage']!='swap':continue
        for j in q['separates']:
            A=set(probe['cuts'][j]);u=set(q['bag'])
            assert any(set(r)&A==u&A for r in L) and any(set(r)-A==u-A for r in L)
        asm.append(cmp({ids[j]:1 for j in q['separates']},'=='))
    return claim('split',dict(variables=dict.fromkeys(ids,'int'),assumptions=asm,
        target=cmp({ids[probe['split']]:1},'==',1)),'The rejected swaps leave exactly the identified possible split among the candidate cuts.')
def run_checks():
    inputs=get('observations.json');fitted=get('learned.json');ev=get('evaluation.json')['results']
    probes=get('probes.json')['behavior']
    rec=[];queries=[];recovered=[]
    for name,I in fitted.items():
        L=inputs[name];n=ev[name]['tokens']
        queries.append(enumproof(name+'tokens',L,n,I['questions']))
        col=[[i for i,v in enumerate(I['questions']) if a in v]for a in range(n)]
        queries.append(enumproof(name+'schemes',col,len(I['questions']),I['systems']))
        for i,r in enumerate(I['laws']):recovered.append((recover(L,r,name+str(i)),r))
    queries.append(split_case(inputs['loop'],probes))
    queries.append(affine(inputs['loop'],28,ev['loop']['false_completion'],'falsepositive'))
    # Strengthen the test by using all four falsifying swaps, irrespective of how
    # many different cuts a single swap excludes.
    for j,t in enumerate(probes['trials']):
        if t['stage']=='swap':
            queries.append(affine(inputs['loop'],28,t['bag'],f'probe{j}'))
    supported=audit(queries,rec)
    assert all(t['status']=='supported' and t['details']['assumptions']=='sat' for t in supported)
    witnesses=audit([x for x,w in recovered],rec)
    for e,(_,w) in zip(witnesses,recovered):
        assert e['status']=='counterexample'
        sol=e['counterexample']['assignments']
        assert all(Q(sol[f'a{j}'])==Q(x,w['total']) for j,x in enumerate(w['weights'])if x)
    save('space-checks.json',rec)
    print(len(supported),len(witnesses))
if __name__=='__main__':run_checks()
