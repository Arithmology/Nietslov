"""Follow the first two changes as ordinary terms of the old six-site arithmetic."""
from audit import *
from checks import real,check,cmp
import sympy as sp

def evolve(x,edges,h):
    return sp.Matrix([(7*x[i]+h-x[i]*sum(x[j]for j in range(6)if tuple(sorted((i,j)))in edges))/8 for i in range(6)])
def symbolic(g):
    u,v,h,a,b,d,e,t=sp.symbols('u v h a b d e t')
    m=(u+v)/2
    old_edges=list(map(tuple,g['edges']))
    edges=flip(old_edges,(0,4))
    x=sp.Matrix([u,u,u,v,m,m])
    y=evolve(x,old_edges,h)
    yy=evolve(x,edges,h)
    pulse=u*m/8
    assert (yy-y-pulse*sp.Matrix([1,0,0,0,1,0])).applyfunc(sp.expand).is_zero_matrix
    w=(b+d)/2
    z=evolve([b+t,b,b,d,w+t,w],edges,h)
    residue=sp.factor(2*z[5]-z[1]-z[3])
    assert sp.expand(residue+t*d/8)==0
    Y=evolve([a,b,b,d,e,a+d-e],edges,h)
    assert sp.expand(Y[1]-Y[2])==sp.expand(Y[0]+Y[3]-Y[4]-Y[5])==0
    return dict(pulse=str(sp.factor(pulse)),second=str(residue),persistent=['C=B','E+F=A+D'])

def rational(g):
    F=Field(d=1,c=1,p=0)
    old=F.zero()
    for _ in range(4):old=F.step(g['edges'],old)
    edges=flip(g['edges'],(0,4))
    first=F.step(edges,old)
    d=first[0][0]-first[1][0]
    assert d==old[0][0]*old[4][0]/8
    expected=-d*first[3][0]/8
    def measure(x):
        y=F.step(edges,x)
        return 2*y[5][0]-y[1][0]-y[3][0]
    quiet=F.step(g['edges'],old)
    assert measure(first)==expected and measure(quiet)==0 and expected!=0
    return dict(before=[str(x[0])for x in old],after=[str(x[0])for x in first],
                difference=str(d),second=str(expected),suppress=str(measure(quiet)))
def damage(g):
    F=Field()
    X,_=runs(g)
    state=pack(X)
    state[1][4][0]=cast('1/3')
    Y=read(F,state)
    stats=[]
    for i in range(65):
        assert read(F,state)==Y
        stats.append(dict(rank=len(state[2]),changed=[i for i in range(6)if Y[i]!=X[i]]))
        X=F.step(g['edges'],X)
        Y=F.step(g['edges'],Y)
        state=advance(F,state,g['edges'])
    return stats

def blind():
    # Project onto the two old live ports. The B–E edit cannot be seen
    # there on the first update but changes A on the next one.
    a,b,c,d,e,f=range(6)
    g=next(r for r in get('networks.json')if r['id']==954)
    edges=flip(g['edges'],(b,e))
    F=Field(1,1,p=0)
    x=F.zero()
    for _ in range(4):x=F.step(g['edges'],x)
    y=F.step(g['edges'],x)
    z=F.step(edges,x)
    assert y[a]==z[a]and y[d]==z[d]and y!=z
    yp=F.step(g['edges'],y)
    zp=F.step(edges,z)
    assert yp[a]!=zp[a]
    return dict(first=[str(y[a][0]),str(y[d][0])],nextA=[str(yp[a][0]),str(zp[a][0])])
def ambiguity():
    # Both original histories are possible at the first display. Model the
    # hidden choice and the difference in units of its nonzero magnitude.
    cases=[]
    for tick in range(2):
        A=[cmp({'switch':1},'>='),cmp({'switch':1},'<=',1),
           cmp({'seen':1},'==') if tick==0 else cmp({'seen':1,'switch':-1},'==')]
        for v in (0,1):
            asm=A+[cmp({'seen':1},'==',v if tick else 0)]
            test=real('ambiguity'+str(tick)+str(v),asm,cmp({'switch':1},'==',v),
                      'The retained observation identifies the wiring among these two cases.')
            test['parameters']['z3']['variables']['switch']='int'
            cases.append((test,bool(tick)))
    check('ambiguity',cases)
if __name__=='__main__':
    g=next(r for r in get('networks.json')if r['id']==954)
    data=dict(equations=symbolic(g),rational=rational(g),blind=blind(),damage=damage(g))
    ambiguity()
    print(data['equations'],data['rational'],data['blind'],data['damage'][:4])
    save('propagation.json',data)
