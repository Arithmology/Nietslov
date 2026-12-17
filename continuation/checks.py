"""Audit decoder recovery and the exact law for all single-edge changes with Milfoil."""
from lib import audit,claim,cmp,get,save
from exact import fresh,rational_step,inspect
from audit import envelope,flip,frozen
from fractions import Fraction as Q
from collections import Counter
from itertools import combinations

def check(label,cases):
    q,expected=zip(*cases)
    record=[]
    actual=audit(list(q),record)
    for r,ok in zip(actual,expected,strict=True):
        assert (r['status']=='supported')==ok and r['details']['assumptions']=='sat',str(r)[:400]
    print(label,Counter(x['status'] for x in actual),flush=True)
    save(label+'-checks.json',record)
    return actual
def real(name,A,T,message):
    names=sorted({k for t in A+[T]for k in t['coefficients']})
    return claim(name,dict(variables={k:'real'for k in names},assumptions=A,target=T),message)
def reconstruct(key,X,J):
    # The common denominator of this exact number field snapshot cancels.
    A=[];V={'live':'int'}
    A.extend([cmp({'live':1},'>='),cmp({'live':1},'<=',1)])
    for i,r in enumerate(X[0]):
        if i in J:continue
        for k,v in enumerate(r):
            eq={f'w{i}x{j}':str(X[0][j][k])for j in J if X[0][j][k]}
            if v:eq['live']=str(-v)
            if eq:A.append(cmp(eq,'=='))
    V.update({k:'real'for t in A for k in t['coefficients']if k!='live'})
    return claim(key,dict(variables=V,assumptions=A,target=cmp({'live':1},'==')),
                 'No linear decoder of the omitted sites fits all coefficients of this one snapshot.')
def calibration(G):
    problems=[];meta=[]
    for g in G:
        X=fresh()
        for i in range(4):X=rational_step(g['edges'],X)
        key='n'+str(g['id'])
        J=g['ports']
        if len(J)<6:
            problems.append((reconstruct(key,X,J),False))
            meta.append((key,J,frozen(g)))
        if g['id']==954:
            for pair in [(0,4),(2,3)]:
                Y=X
                for i in [1,2]:
                    Y=rational_step(flip(g['edges'],pair),Y)
                    k=key+'e'+str(pair[0])+str(pair[1])+'t'+str(i)
                    ports,P=inspect(Y,3 if i==1 or pair==(2,3)else 4)
                    problems.append((reconstruct(k,Y,ports),False))
                    meta.append((k,ports,P))
    answers={}
    for e,(key,J,ref)in zip(check('snapshot',problems),meta,strict=True):
        z=e['counterexample']['assignments']
        P=[[Q(i==j) if i in J else Q(z[f'w{i}x{j}'])for j in J]for i in range(6)]
        assert P==ref
        answers[key]=dict(ports=J,decoder=[[str(x) for x in r]for r in P])
    save('recovered.json',answers)
def shifts(G):
    # A toggle only adds or subtracts one scalar times the endpoint sum.
    old={g['id']:g for g in G}
    names={};cases=[];mappings={}
    for s in get('switches.json'):
        g=old[s['id']]
        i,j=s['edge']
        P=g['decoder']
        key=(str(P),i,j)
        if key not in names:
            name='toggle'+str(len(names))
            names[key]=name
            A=[cmp({f'c{k}':v for k,v in enumerate(col) if Q(v)},'==')for col in zip(*P)]
            T=cmp({f'c{i}':1,f'c{j}':1},'==')
            cases.append((real(name,A,T,'Every linear identity on the incoming decoder cancels the endpoint sum.'),not s['off'][0]))
            mappings[name]=[]
        name=names[key]
        mappings[name].append([g['id'],i,j])
    resp=check('endpoint',cases)
    all_rows={(s['id'],*s['edge']):s for s in get('switches.json')}
    for r in resp:
        for index in mappings[r['claim_id']]:
            s=all_rows[tuple(index)]
            assert (r['status']=='counterexample')==s['off'][0]==(s['before']<s['bound'])
    save('coverage.json',mappings)
if __name__=='__main__':
    G=get('networks.json')
    calibration(G)
    shifts(G)
