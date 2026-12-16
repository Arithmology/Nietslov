"""Finite solver tests for the source relations and the bounds used in the proof."""
from lib import *
from itertools import product,combinations
def spec(label,A,T,text):
    names=sorted({k for t in A+[T]for k in t['coefficients']})
    return claim(label,dict(variables={k:'int'for k in names},assumptions=A,target=T),text)
def bit(k):return [cmp({k:1},'>='),cmp({k:1},'<=',1)]
def binary(K):return [v for k in K for v in bit(k)]
def parity(K,name):
    return cmp({k:1 for k in K}|{name:-2},'==')
def perform(label,cases):
    q,w=zip(*cases);record=[]
    result=audit(list(q),record)
    for r,v in zip(result,w,strict=True):
        assert (r['status']=='supported')==v and r['details']['assumptions']=='sat',r
    save(label+'-checks.json',record)
    print(label,collections.Counter(r['status']for r in result),flush=True)

def xor_eq(names,k):
    return cmp({x:1 for x in names}|{'q'+str(k):-2},'==')
def fixed(names,values):
    return [cmp({x:1},'==',v)for x,v in zip(names,values,strict=True)]
def pattern(bits):
    return ''.join(map(str,bits))
def one_block():
    # The five predecessor equations, without their combined result.
    A=list('abcd');B=list('efgh');D=list('ijkl')
    s='s'
    base=binary(A+B+D+[s])+[xor_eq(A+[s],0)]
    for i in range(4):base.append(xor_eq([A[i],s,D[i-1],D[i],B[i]],i+1))
    return A,B,D,s,base

def transition():
    A,B,D,s,base=one_block()
    for vals in product(range(2),repeat=5):
        old=base+fixed([s]+D,vals)
        delta=[vals[0]^vals[1+(i-1)%4]^vals[1+i] for i in range(4)]
        for i,k in enumerate(delta):
            target=cmp({A[i]:1,B[i]:(1 if k else -1)},'==',k)
            yield spec(f'diff{pattern(vals)}x{i}',old,target,
                    'The five local equations fix whether this position changes, with both compared bits hidden.'),True
        for x in (A[0],B[0]):
            yield spec(f'fixed{pattern(vals)}{x}',old,cmp({x:1},'=='),
                    'The same readings force the compared bit to be zero.'),False
def links():
    # Use arbitrary exterior patterns, all terminal combinations and no supplied hidden interface.
    K=['v'+str(i)for i in range(24)]
    info=get('empty.json');tests=info['shortest']
    for cutoff in (7,8):
        A=binary(K)+[xor_eq([K[i]for i in row],j)for j,row in enumerate(tests)if len(row)<=cutoff]
        # All states are indexed by their observed short-side and long-side examples.
        # Check whether a fixed whole short side fixes the four independent bridge parities.
        for u,cl in enumerate(info['groups']):
            p=cl['p'][0];f=cl['f'][0]
            B=A+fixed(K[:8],[(p>>i)&1 for i in range(8)])
            rhs=sorted({tuple(i for i in row if i>=8)for row in tests if len(row)==8})
            for index,curve in enumerate(rhs):
                answer=sum(f>>(i-8)&1 for i in curve)%2
                t=B+bit('out')+[xor_eq(['out']+[K[i]for i in curve],'sum')]
                yield spec(f'cross{cutoff}u{u}i{index}',t,cmp({'out':1},'==',answer),
                        'Exterior compatibility forces this opposite-side parity.'),cutoff==8
def absence():
    A,B,D,s,base=one_block()
    for x in product(range(2),repeat=4):
        for y in product(range(2),repeat=4):
            # Try to exclude an entire successor pattern with the precursor known.
            target=cmp({k:1 if v else -1 for k,v in zip(B,y)},'<=',sum(y)-1)
            yield spec('forbid'+pattern(x)+'w'+pattern(y),base+fixed(A,x),target,
                    'The known inner interaction rules out this particular outer pattern.'),sum(x)%2!=sum(y)%2
def capacity():
    # Distinct neighborhood classes cannot share a state in a lossless compatibility factorization.
    for n in range(1,17):
        labels=['n'+str(i)for i in range(n)]
        A=[cmp({x:1},'>=')for x in labels]+[cmp({x:1},'<=',1)for x in labels]
        yield spec(f'classes{n}',A,cmp({k:1 for k in labels},'<',16),
                    'If one state can cover at most one class, these states cannot cover 16 classes.'),n<16
if __name__=='__main__':
    for label,tests in [('transition',transition),('history',absence),('bridge',links),('capacity',capacity)]:
        perform(label,tests())
