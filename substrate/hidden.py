"""Find collective identities from the dynamics. No pair of nodes needs to be nominated."""
from lib import *
import sympy as sp
from nietslov import factor,nullspace

def lattice(A):
    # Minimal linear subspace containing uniform states and closed under x*(Ax).
    # Polarization handles cross terms exactly, even for time-varying common drive.
    cols=[sp.ones(6,1)]
    while True:
        new=[x.multiply_elementwise(A*y)+y.multiply_elementwise(A*x)
             for x,y in itertools.combinations_with_replacement(cols,2)]
        candidates=cols+new
        ports=factor([list(x) for x in candidates])['ports']
        extended=[candidates[i] for i in ports]
        if len(extended)==len(cols):break
        cols=extended
    return sp.Matrix.hstack(*cols)

def classes(B):
    d={}
    for i in range(6):d.setdefault(tuple(B.row(i)),[]).append(i)
    return list(d.values())

def main():
    records=[];out={};cases=[];extra=[];merged=[]
    for g in graphs:
        A=sp.Matrix(links(g))
        B=lattice(A)
        groups=classes(B)
        tag=g['id']
        if len(g['orbits'])>B.cols:extra.append(tag)
        if len(g['orbits'])>len(groups):merged.append(tag)
        # Independent check on arbitrary coefficients, including the uniform drive.
        # Treat products of the coordinates on B as free real variables. This overapproximates
        # their values. If an identity holds here, it holds on the actual subspace.
        terms={'drive':sp.ones(6,1)}
        for i,x in enumerate(B.columnspace()):
            terms[f'v{i}']=x
            for j,y in enumerate(B.columnspace()[:i+1]):
                cross=x.multiply_elementwise(A*y)+y.multiply_elementwise(A*x)
                terms[f'q{i}_{j}']=cross if j!=i else cross/2
        names={k:'real' for k in terms}
        names.update({f'd{i}':'real' for i in range(6)})
        cond=[cmp({**{k:-int(v[i]) for k,v in terms.items() if v[i]},f'd{i}':1},'==') for i in range(6)]
        null=list(map(sp.Matrix,nullspace(B.T.tolist())['basis']))
        for i,c in enumerate(null):
            assert all((c.T*v)[0]==0 for v in terms.values())
            spec=dict(variables=names,assumptions=cond,target=cmp({f'd{j}':str(x) for j,x in enumerate(c) if x},'=='))
            cases.append(claim(f'closure{tag}r{i}',spec,'The allowed tangent directions preserve this recovered linear identity.'))
        out[tag]=dict(dimension=B.cols,basis=B.tolist(),identities=[list(map(str,c)) for c in null],groups=groups)
        out[tag]['basis']=[list(map(int,r)) for r in B.tolist()]
    ev=audit(cases,records)
    assert all(e['status']=='supported' for e in ev)
    save('hidden.json',dict(extra=extra,merged=merged,types=out))
    save('hidden-checks.json',records)
    print(len(ev),extra,merged)
if __name__=='__main__':main()
