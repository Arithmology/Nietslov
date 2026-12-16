"""What relation remains when the same pattern is sampled at twice its spacing?"""
from relations import *
from closed import dim,translate,period
def gval(g,L,C,R):return (g>>(4*C+2*R+L))&1
def decimate(g):
    # A row X of length five and the three central positions of the
    # row directly below it are completely free. Neither is reset.
    counts=collections.Counter()
    for X in inputs(5):
        h=[gval(g,*X[i:i+3]) for i in range(3)]
        for Y in inputs(3):
            Z=[a^b for a,b in zip(Y,h)]
            p=(X[2],X[2]^gval(g,*Z),X[4],X[2]^gval(g,*Y),X[0])
            counts[val(p)]+=1
    allowed=set(counts)
    # A doubled cross can have hidden dependence on the two unobserved
    # rows. Only infer a rule when all doubled inputs agree uniquely.
    if len(allowed)==16:
        match=[k for k in range(256)if all(legal(k,p)==(val(p)in allowed) for p in inputs(5))]
        new,=match
    else:new=None
    return dict(g=g,counts=[counts[i]for i in range(32)],allowed=len(allowed),effective=new)
def sampled(n,c,H,t):
    # Evaluate a five-place relation as linear forms on the two free
    # rows of a closed history. The order is center, north, east, south, west.
    A=[translate(H[i%len(H)],n,j)for i,j in [(0,0),(t,0),(0,t),(-t,0),(0,-t)]]
    code=0
    for v in A:code^=v
    rank=dim(A)
    relation=(code==0)if c else(code==A[0])
    if t&(t-1)==0:assert relation and rank==4
    return rank,relation
def main():
    report=[decimate(g) for g in range(256)]
    hist=collections.Counter(r['allowed']for r in report)
    closed=[r['g']for r in report if r['effective']is not None]
    assert len(closed)==14 and sum(r["g"]==r["effective"]for r in report)==11
    assert all(report[report[g]['effective']]['effective']==report[g]['effective'] for g in closed)
    print(hist,closed,flush=True)
    records=[]
    for n in (16,32,64,128,256,512,1024,2048):
        for c in (0,1):
            H=period(n,c);measure=[]
            for t in range(1,n//2):
                k,holds=sampled(n,c,H,t)
                if c:assert k==(4 if t&(t-1)==0 else 5) and holds==(k==4)
                measure.append([k,holds])
            records.append(dict(n=n,center=c,profile=measure))
    save('scale.json',dict(doubled=report,crosses=records))
if __name__=='__main__':main()
