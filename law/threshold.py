"""Check the entropic threshold and the relation between the two transfer models."""
from lib import *
from certify import eqset
from math import comb
from fractions import Fraction as Q
def exponent(n,r):
    maxlinks=comb(n,2);cap=4 if n==6 else 7
    # a counts balanced types. b counts unbalanced types. w counts
    # surplus bins. k-2*r*w is the exponent after dividing by m^(nq).
    v=['a','b','w']
    cond=[cmp({i:1},'>=')for i in v]+[cmp({'a':1},'<=',cap),
          cmp({'a':3,'b':1},'<=',maxlinks),cmp({'b':1,'w':-1},'<=')]
    factor=r.denominator;cost=r.numerator*2
    objective={k:a for k,a in [('a',factor),('b',factor),('w',-cost)] if a}
    optimum=max(factor*a+(factor-cost)*(maxlinks-3*a if factor>cost else 0)for a in range(cap+1))
    prefix=f'exp{n}r{r.numerator}x{r.denominator}'
    yield eqset(prefix+'bound',v,cond,cmp(objective,'<=',optimum),
           'These capacity and inventory constraints bound the multiplicity exponent.'),True
    top=cond+[cmp(objective,'==',optimum)]
    for x in (0,cap):
        yield eqset(prefix+'need'+str(x),v,top,cmp({'a':1},'==',x),
               'Every leading pattern in this relaxation has '+str(x)+' balanced types.'), (x==0 and 3*r<1)or(x==cap and 3*r>1)

def enumerate_threshold(n,counts):
    kmax=4 if n==6 else 7;E=comb(n,2)
    leading=[]
    for a in range(kmax+1):
        # Terms at the exact exponent 1/3 have a triangles and E-3a
        # singleton open links, each with a fresh type and either direction.
        c,=[c for m,k,c in counts['closed'] if m==3*a and k==a]
        leading.append(c*2**(E-3*a))
    return dict(n=n,weights=leading,critical=str(Q(leading[-1],sum(leading))))
def main():
    report=[];records=[];cases=[]
    for n in (6,7):
        report.append(enumerate_threshold(n,get('counts.json')[n-3]))
        for r in sorted({Q(i,j) for j in range(1,9)for i in range(j+1)}):
            cases.extend(exponent(n,r))
    tests,want=zip(*cases)
    actual=audit(list(tests),records)
    assert all((v['status']=='supported')==x and v['details']['assumptions']=='sat'for v,x in zip(actual,want))
    print(report,collections.Counter(x['status']for x in actual))
    save('threshold-checks.json',records)
    save('threshold.json',report)
if __name__=='__main__':main()
