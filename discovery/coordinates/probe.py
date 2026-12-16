"""Standalone exact quotient inquiry. Requires sympy and milfoil with Z3."""
from pathlib import Path
import json, itertools, collections, subprocess
import sympy as s
def dump(file, data): Path(file).write_text(json.dumps(data,indent=2,default=str)+'\n')
def run(req):
    cmd = ['milfoil','agent']
    raw = subprocess.check_output(cmd,input=json.dumps(req),text=True)
    resp = json.loads(raw)
    if not resp['ok']: raise RuntimeError(resp)
    return resp
def eq(v): return dict(coefficients={f'd{i}':str(x) for i,x in enumerate(v) if x},op='==',rhs=0)
allclaims = []
def reduce(poly, var, tag):
    # Coefficient in each first derivative for every occurring monomial.
    cols=[s.Poly(poly.diff(z), *var).as_dict() for z in var]
    M=s.Matrix([[c.get(m,0) for c in cols] for m in sorted(set().union(*cols))])
    n=len(var)
    K=[]; pivots=[]; status=[]
    for j in range(n):
        assume=[eq(r) for r in M.tolist()]+[eq(s.eye(n).row(i)) for i in pivots]
        claim=dict(id=f'{tag}-{j}',statement=f'Every remaining invariant direction has component {j} zero.',parameters={'z3':dict(variables={f'd{i}':'real' for i in range(n)},assumptions=assume,target=eq(s.eye(n).row(j)))},stages=[dict(solvers=['z3'])])
        allclaims.append(claim)
        resp=run(dict(version='milfoil/v1',operation='evaluate',claims=[claim]))
        ev=resp['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
        status.append(ev['status'])
        if ev['status']=='supported':
            assert ev['details']=={'assumptions':'sat','negated_target':'unsat'}
            continue
        assert ev['status']=='counterexample',ev
        v=s.Matrix([s.Rational(ev['counterexample']['assignments'].get(f'd{i}',0)) for i in range(n)])
        assert v[j] and all(not v[i] for i in pivots) and M*v==s.zeros(M.rows,1)
        K.append(v/v[j]);pivots.append(j)
    assert n-M.rank()==len(K)
    V=s.Matrix.hstack(*K) if K else s.zeros(n,0)
    live=[i for i in range(n) if i not in pivots]
    P=s.eye(n)
    if K: P=P-V*V[pivots,:].inv()*s.eye(n)[pivots,:]
    U=P[live,:]
    Q=poly.subs({var[i]:0 for i in pivots})
    coordinates=list(U*s.Matrix(var))
    recovered=Q.subs(dict(zip([var[i] for i in live],coordinates)),simultaneous=True)
    assert s.expand(poly-recovered)==0
    return dict(tag=tag,input=poly,matrix=M.tolist(),status=status,basis=V.T.tolist(),live=live,project=U.tolist(),coordinates=coordinates,reduced=Q,polynomial_identity=True)
a,b,c,d,e,f=var=s.symbols('a b c d e f')
poly=a*d-a*f-c*b+c*f+e*b-e*d-1
studies=[reduce(v,var,t) for v,t in [(poly,'raw'),(poly**2,'square'),(poly+a,'perturbed')]]
dump('discoveries.json',studies)
batch=dict(version='milfoil/v1',operation='evaluate',claims=allclaims)
dump('milfoil.json',batch)
r=run(batch)
assert r==run(batch)
dump('results.json',r)
for x in studies: print(x)
# Partition by the discovered projection's row support. Count any projected input multiplicities first.
p=studies[0]
U=s.Matrix(p['project'])
parts=[]
for i in range(U.rows):
    support={j for j in range(U.cols) if U[i,j]}
    rel=[q for q in parts if q[1]&support]
    for q in rel:parts.remove(q)
    parts.append(({i}.union(*(x[0] for x in rel)),support.union(*(x[1] for x in rel))))
grid=range(9); buckets=[]
for rows,cols in parts:
    I,J=sorted(rows),sorted(cols)
    matrix=U[I,J].tolist()
    bucket=collections.Counter(tuple(sum(c*x for c,x in zip(row,pt)) for row in matrix) for pt in itertools.product(grid,repeat=len(J)))
    buckets.append((I,bucket))
F=s.lambdify([var[i] for i in p['live']],p['reduced'],'math')
q=collections.Counter(); unweighted=0
for tup in itertools.product(*(b.items() for I,b in buckets)):
    z=[0]*U.rows; m=1
    for (I,_),(pt,count) in zip(buckets,tup):
        for i,k in zip(I,pt):z[i]=int(k)
        m*=count
    value=F(*z)
    unweighted+=int(value==0)
    q[value]+=m
original=s.lambdify(var,poly,'math')
brute=collections.Counter(original(*z) for z in itertools.product(grid,repeat=len(var)))
assert q==brute
report=dict(grid=[min(grid),max(grid)],inputs=sum(brute.values()),partial_projection_input_counts=[sum(b.values()) for _,b in buckets],partial_projection_output_counts=[len(b) for _,b in buckets],reduced_inputs=s.prod(len(b) for _,b in buckets),distinct_outputs=len(q),histograms_identical=True,weighted_solutions=q[0],unweighted_solutions=unweighted)
dump('counts.json',report); print(report)
