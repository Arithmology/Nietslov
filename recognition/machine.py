"""Interrogate a collection of local response ports and build a replacement.
Only the initial state, number of externally accessible modes, a degree bound of two,
and an exact response interface are supplied. No equations or graph are read here."""
from lib import *
import sympy as sp
from nietslov import factor

def numbers(a):
    return [str(x) for x in a]

def numbers2(m):
    return [numbers(row) for row in m.tolist()]

def array(x):
    return sp.Matrix([[sp.Rational(v) for v in row] for row in x])

def samples(r):
    # A determining set for total degree at most two.
    yield sp.zeros(r,1)
    units=[sp.eye(r).col(i) for i in range(r)]
    for v in units:
        yield v
        yield -v
    for a,b in itertools.combinations(units,2):
        yield a+b

def terms(r):
    return [()]+[(i,) for i in range(r)]+list(itertools.combinations_with_replacement(range(r),2))

def polynomial(values,r):
    zero=values[0]
    pos=values[1:1+2*r:2]
    neg=values[2:1+2*r:2]
    parts=[zero]+[(u-v)/2 for u,v in zip(pos,neg)]
    k=1+2*r
    for i,j in itertools.combinations_with_replacement(range(r),2):
        if i==j:parts.append((pos[i]+neg[i])/2-zero)
        else:
            parts.append(values[k]-pos[i]-pos[j]+zero)
            k+=1
    return sp.Matrix.hstack(*parts)

def realize(B,tag,receipts):
    """Certify the learned replacement with independently solved rows."""
    n,r=B.shape
    model=factor(B.tolist())
    ports=model['ports']
    decoder=sp.Matrix(n,r,lambda i,j:model['weights'][int(i)][int(j)])
    if not r or n==r:return ports,decoder
    variables={'live':'int'}
    asm=[cmp({'live':1},'>='),cmp({'live':1},'<=',1)]
    for i in range(n):
        if i in ports:continue
        variables.update({f'w{i}_{t}':'real' for t in range(r)})
        for j in range(r):
            d={f'w{i}_{t}':str(B[p,j]) for t,p in enumerate(ports) if B[p,j]}
            if B[i,j]:d['live']=str(-B[i,j])
            if d:asm.append(cmp(d,'=='))
    spec=dict(variables=variables,assumptions=asm,target=cmp({'live':1},'=='))
    item=claim(tag,spec,'No linear replacement of all omitted signals from these live ports fits every witness.')
    e=check([item],receipts)[0]
    assert e['status']=='counterexample'
    sol=e['counterexample']['assignments']
    P=sp.zeros(n,r)
    for i in range(n):
        if i in ports:P[i,ports.index(i)]=1
        else:
            for t in range(r):P[i,t]=sp.Rational(sol[f'w{i}_{t}'])
    assert P==decoder and P*B[ports,:]==B
    return ports,decoder

def learn(probe,modes,start,tag,receipts):
    n=len(start)
    B=start if any(start) else sp.zeros(n,0)
    cache={};history=[]
    def ask(x):
        key=tuple(x)
        if key not in cache:cache[key]=probe(x)
        return cache[key]
    while True:
        r=B.cols
        J,P=realize(B,tag+'r'+str(r),receipts)
        rows=[[] for i in range(modes)]
        failure=None
        for z in samples(r):
            x=P*z
            vals=ask(x)
            assert len(vals)==modes
            for k,v in enumerate(vals):
                keep=v.extract(J,[0])
                if P*keep!=v:
                    failure=dict(mode=k,input=numbers(x),output=numbers(v))
                    B=B.row_join(v)
                    break
                rows[k].append(keep)
            if failure:break
        history.append(dict(ports=J,map=numbers2(P),failure=failure))
        if failure:continue
        assert r
        G=[polynomial(vals,r) for vals in rows]
        return dict(n=n,ports=J,map=numbers2(P),fields=[numbers2(A) for A in G],
                    start=numbers(start[J,:]),modes=modes),dict(probes=len(cache),trace=history)

def execute(code,initial,inputs):
    # Only the reduced program is in scope. Projection is needed once. The full
    # state is recovered solely at the requested readout, never for a next step.
    G=list(map(array,code['fields']))
    z=initial
    r=len(code['ports'])
    mon=terms(r)
    for weights in inputs:
        feats=sp.Matrix([math.prod(z[i] for i in term) for term in mon])
        z=z+sum((w*(A*feats) for w,A in zip(weights,G)),sp.zeros(r,1))
    return array(code['map'])*z

def verifier(code,probe,start):
    """Verify on a shifted determining set disjoint in construction from training."""
    J=code['ports'];r=len(J);P=array(code['map'])
    G=list(map(array,code['fields']))
    assert P[J,:]==sp.eye(r) and P*start[J,:]==start
    assert start[J,:]==sp.Matrix(list(map(sp.Rational,code['start'])))
    for v in samples(r):
        z=v+sp.ones(r,1)*3
        f=sp.Matrix([math.prod(z[i] for i in term) for term in terms(r)])
        vals=probe(P*z)
        assert len(vals)==len(G)
        for k,w in enumerate(vals):
            pred=P*(G[k]*f)
            if w!=pred:return dict(mode=k,z=numbers(z),difference=numbers(w-pred))
    return None
