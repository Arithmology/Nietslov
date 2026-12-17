"""Dual separation and inverse tests at the entire boundary between adequate and inadequate spaces."""
from clauses import *
from lib import cmp,claim,audit
from collections import Counter

def perform(label,cases):
    q,w=zip(*cases)
    record=[]
    result=audit(list(q),record)
    for r,v in zip(result,w,strict=True):
        assert (r['status']=='supported')==v and r['details']['assumptions']=='sat',r
    save(label+'-checks.json',record)
    print(label,Counter(r['status']for r in result),flush=True)

def real(name,A,T,text):
    names=sorted({k for t in A+[T]for k in t['coefficients']})
    return claim(name,dict(variables={k:'real'for k in names},assumptions=A,target=T),text)
def lin(labels,vals):
    return {k:int(x) for k,x in zip(labels,vals,strict=True) if x}

def boundary(model,d,good,prefix):
    names=model['extra']
    full=set(names)
    for t,ws in d['witnesses'].items():
        allowed=good+[int(t)]
        labels=['r'+str(i)for i in allowed]
        # Maximal failures are complements of the minimal supports.
        no=[''.join(sorted(full-set(w)))for w in ws]
        yes=minimal(models(names,ws))
        for s in no+yes:
            M=space(model,s)[allowed,:]
            A=[cmp(lin(labels,v),'==')for v in M.T.tolist()if any(v)]
            yield real(prefix+'r'+t+'x'+(s or 'zero'),A,cmp({labels[-1]:1},'=='),
                 'Every balance on the working records and this failure has zero weight on the failure.'),s in yes

def logic(model,d,prefix):
    keys=model['extra']
    # The solver only sees clauses actually certified by broken identities.
    A=[cmp({k:1},op,x)for k in keys for op,x in [('>=',0),('<=',1)]]
    A.extend(cmp(dict.fromkeys(c,1),'>=',1)for c in d['clauses'])
    budget={k:v['dim']for k,v in keys.items()}
    cost=min(sum(budget[k]for k in s)for s in d['minimal'])
    def test(name,T,text):
        return claim(prefix+name,dict(variables=dict.fromkeys(keys,'int'),assumptions=A,target=T),text)
    for k in keys:
        yield test('need'+k,cmp({k:1},'==',1),'This family is individually indispensable.'),k in d['mandatory']
    for i in [cost,cost+1]:
        yield test('size'+str(i),cmp(budget,'>=',i),'The stated number of extra independent directions is necessary.'),i==cost
    for s in d['minimal']:
        yield test('avoid'+s,cmp(dict.fromkeys(sorted(set(keys)-set(s)),1),'>=',1),
            'At least one family outside this proposed repair is required.'),False

def main():
    q=[];other=[]
    for a,(group,results)in enumerate(zip(get('families.json'),get('clauses.json'))):
        for j,(m,d,r)in enumerate(zip(group,results,get('records.json'))):
            prefix=f'g{a}p{j}'
            q.extend(boundary(m,d,r['working'],prefix))
            other.extend(logic(m,d,prefix))
    perform('necessity',other)
    perform('balance',q)
if __name__=='__main__':main()
