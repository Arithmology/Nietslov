"""Recover the old decoders from one autonomous trajectory and check the cascade."""
from flow import derivative_history
from checks import check,real,reconstruct,cmp
from audit import *
def laws():
    problems=[];meta=[]
    for g in get('networks.json'):
        J=g['ports']
        D=derivative_history(g['edges'],10)
        # Pivot rows are inferred from the trajectory itself.
        X=sp.Matrix(D).T
        ports=list(X.T.rref()[1])
        assert J==ports
        if len(ports)==6:continue
        problems.append((reconstruct('flow'+str(g['id']),(X.tolist(),1),ports),False))
        meta.append(g)
    responses=check('flow',problems)
    for r,g in zip(responses,meta,strict=True):
        f=r['counterexample']['assignments']
        J=g['ports']
        for i,row in enumerate(frozen(g)):
            if i not in J:assert row==[Q(f[f'w{i}x{j}'])for j in J]
def cascade():
    # The unscaled continuous law uses no Euler step.
    g=next(g for g in get('networks.json')if g['id']==954)
    edges=flip(g['edges'],(0,4))
    a,b,d,e=sp.symbols('A B D E')
    f=a+d-e
    x=[a,b,b,d,e,f]
    y=[1-x[i]-x[i]*sum(x[j]for j in range(6)if tuple(sorted((i,j)))in edges)for i in range(6)]
    delta=a-b;rho=2*f-b-d
    residuals=[y[1]-y[2],y[0]+y[3]-y[4]-y[5],
               y[0]-y[1]-(b*e-(1+b+f)*delta),
               2*y[5]-y[1]-y[3]+(1+a+b)*rho+d*delta]
    assert all(sp.expand(t)==0 for t in residuals)
    # Give the solver all six rates in independent monomial coordinates.
    # An identity for arbitrary formal coordinates holds on actual products too.
    basis=[1,a,b,d,e]+[u*v for u,v in combinations_with_replacement([a,b,d,e],2)]
    def linear(expr):
        polynomial=sp.Poly(sp.expand(expr),a,b,d,e)
        return {'m'+str(i):int(polynomial.coeff_monomial(z))for i,z in enumerate(basis)
                if polynomial.coeff_monomial(z)}
    equations=[cmp({'v'+str(i):1}|linear(-value),'==')for i,value in enumerate(y)]
    A=equations+[cmp({'m0':1},'==',1)]
    cases=[]
    for j,(rates,rhs)in enumerate([
        ({'v1':1,'v2':-1},0),
        ({'v0':1,'v3':1,'v4':-1,'v5':-1},0),
        ({'v0':1,'v1':-1},b*e-(1+b+f)*delta),
        ({'v5':2,'v1':-1,'v3':-1},-(1+a+b)*rho-d*delta)]):
        for wrong in [0,1]:
            T=cmp(rates|linear(-rhs+wrong*a*e),'==')
            cases.append((real(f'rate{j}case{wrong}',A,T,
                       'This derivative identity holds for all formal monomial assignments.'),not wrong))
    check('sign',cases)
if __name__=='__main__':laws();cascade()
