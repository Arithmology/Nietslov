"""Which parts of the result survive a change of scalar arithmetic or a return of the old edge?"""
from audit import *
def controls():
    G=get('networks.json')
    fields=[]
    for d,c in [(1,1),(2,2),(3,5),(4,2),(5,3),(6,7),(7,3),(8,2),(9,5),(11,2)]:
        # Modulo a monic polynomial for the integer lower bound. Only the
        # coefficient field of the matrix needs inverses here.
        X=sp.Symbol('x')
        assert sp.Poly(X**d-c,X).is_irreducible
        F=Field(d,c)
        exact=0;dims=Counter();miss=[]
        for g in G:
            y=F.zero()
            for _ in range(4):y=F.step(g['edges'],y)
            J,M,_=pack(y)
            dims[len(J)]+=1
            if len(J)==len(g['ports']):
                assert M==reduction(frozen(g))
                exact+=1
            else:
                # A failed modular lower bound alone is inconclusive. Confirm
                # every such case by independent exact rational arithmetic.
                FF=Field(d,c,0)
                v=FF.zero()
                for _ in range(4):v=FF.step(g['edges'],v)
                assert sp.Matrix(v).rank()==len(J)<len(g['ports'])
                miss.append(g['id'])
        fields.append(dict(d=d,c=c,matched=exact,rank_counts=sorted(dims.items()),miss=miss))
    return fields

def returns():
    g=next(g for g in get('networks.json')if g['id']==954)
    F=Field()
    result=[]
    for pair in [(0,4),(2,3)]:
        x=F.zero()
        ranks=[]
        for edges in [g['edges']]*4+[flip(g['edges'],pair)]*3+[g['edges']]*24:
            x=F.step(edges,x)
            ranks.append(len(pack(x)[0]))
        result.append(dict(edge=pair,ranks=ranks))
    return result
if __name__=='__main__':
    data=dict(degrees=controls(),restoration=returns())
    print([(a['d'],a['matched'])for a in data['degrees']],data['restoration'])
    save('controls.json',data)
