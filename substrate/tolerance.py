"""Ablate exact equality of wire strengths. The rate changes leave the fixed point alone,
whereas symmetric changes to an edge's coupling usually move it."""
from lib import *
from enclose import D
def main():
    g=next(o for o in graphs if o['id']==954)
    cases=[];records=[];results=[]
    for scenario in range(-1,8):
        factors=[100+(i+1 if scenario==7 else int(i==scenario)) for i in range(7)]
        a=[[0]*6 for i in range(6)]
        for (u,v),f in zip(g['edges'],factors):a[u][v]=a[v][u]=f
        lo,hi=[0]*6,[D]*6
        def step(v,upper):
            denom=[100*D+sum(x*y for x,y in zip(row,v)) for row in a]
            return [-(-100*D*D//d) if upper else 100*D*D//d for d in denom]
        for _ in range(250):
            l,h=step(hi,False),step(lo,True)
            if (l,h)==(lo,hi):break
            lo,hi=l,h
        assert max(y-x for x,y in zip(lo,hi))<8
        def val(u):return str(Fraction(u,D))
        for i,row in enumerate(a):
            acc=1
            for j,f in enumerate(row):
                if f:acc=['+',acc,['*',str(Fraction(f,100)),f'x{j}']]
            for face,tgt,v in [('low',[0,1],lo[i]),('high',[-6,0],hi[i])]:
                b={f'x{j}':[val(lo[j]),val(hi[j])] for j in range(6)}
                b[f'x{i}']=[val(v),val(v)]
                spec=dict(box=b,expression=['-',1,['*',f'x{i}',acc]],target=tgt)
                cases.append(claim(f'w{scenario+1}s{i}{face}',spec,'The weighted field points inward or tangentially on this entire face.','interval'))
        ac=[lo[0]-hi[2],hi[0]-lo[2]]
        err=[2*lo[4]-hi[0]-hi[3],2*hi[4]-lo[0]-lo[3]]
        def split(b):return b[0]>0 or b[1]<0
        data=dict(edge_factors_percent=factors,lo=lo,hi=hi,A_minus_C=ac,twice_E_minus_A_minus_D=err,different=split(ac),mean_fails=split(err))
        results.append(data)
        print(scenario,data['different'],data['mean_fails'],ac,err)
    checks=audit(cases,records)
    assert all(c['status']=='supported' for c in checks)
    save('tolerance-checks.json',records)
    save('tolerance.json',dict(denominator=D,edges=g['edges'],cases=results))
if __name__=='__main__':main()
