"""Reverse the effect of incoming activity. Hold every network and all its links fixed."""
from lib import *
from enclose import D

def box(a):
    lo,hi=[0]*6,[D]*6
    def step(v,upper):
        den=[D+sum(x*y for x,y in zip(row,v)) for row in a]
        return [-(-D*D//d) if upper else D*D//d for d in den]
    for _ in range(260):
        l,h=step(hi,False),step(lo,True)
        assert all(x<=s<=t<=y for x,s,t,y in zip(lo,l,h,hi))
        if (l,h)==(lo,hi):break
        lo,hi=l,h
    assert max(y-x for x,y in zip(lo,hi))<8
    return lo,hi

def main():
    records=[];out={};cases=[];counts=collections.Counter()
    old=get('boxes.json')['types']
    hidden=get('hidden.json')['types']
    for g in graphs:
        a=links(g)
        lo,hi=box(a)
        def val(i):return str(Fraction(i,D))
        for k,row in enumerate(a):
            acc=1
            for j,u in enumerate(row):
                if u:acc=['+',acc,f'x{j}']
            y=f'x{k}'
            for face,tgt,v in [('low',[0,1],lo[k]),('high',[-5,0],hi[k])]:
                b={f'x{i}':[val(lo[i]),val(hi[i])] for i in range(6)}
                b[y]=[val(v),val(v)]
                spec={'box':b,'expression':['-',1,['*',y,acc]],'target':tgt}
                cases.append(claim(f"inhibit{g['id']}s{k}{face}",spec,'The inhibitory field points into the box or along the entire face.','interval'))
        order=sorted(hidden[str(g['id'])]['groups'],key=lambda o:lo[o[0]])
        for o1,o2 in zip(order,order[1:]):
            assert max(hi[i] for i in o1)<min(lo[i] for i in o2)
        original=old[str(g['id'])]['2']['order']
        counts['uniform']+=int(len(original)==1)
        counts['changed_highest']+=int(original[-1]!=order[-1])
        counts['reversed_nonuniform']+=int(len(original)>1 and order==original[::-1])
        out[g['id']]=dict(low=lo,high=hi,order=order)
    ev=audit(cases,records)
    assert all(e['status']=='supported' for e in ev)
    save('inhibit.json',dict(denominator=D,types=out,counts=counts))
    save('inhibit-checks.json',records)
    print(len(ev),counts,out[1781])
if __name__=='__main__':main()
