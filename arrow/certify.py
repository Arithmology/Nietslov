"""Finite solver tests for the source relations and the bounds used in the proof."""
from lib import *
from relations import inputs,product,combinations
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

def classification():
    # The unknowns are the membership indicators for *all* 32 words.
    values=['v'+str(i)for i in range(32)]
    base=binary(values)
    groups=[[cmp({values[i]:1,values[i|mask]:1},'==',1)
        for i in range(32)if not i&mask]for mask in [8,2,4,1,16]]
    for n in (2,4,5):
        A=base+sum(groups[:n],[])
        for i in range(1,32):
            # For n=4 the center is a free parameter. For n=2 both side bits are free too.
            j=0 if n==5 else i&(16 if n==4 else 21)
            if j==i:continue
            odd=(i^j).bit_count()%2
            target=cmp({values[i]:1,values[j]:(1 if odd else -1)},'==',odd)
            yield spec(f'port{n}case{i}',A,target,
                  'Single-valued completions force this membership bit from its component representative.'),True
        for index in (1,2,4,8,16):
            target=cmp({values[0]:1,values[index]:1},'==',1)
            yield spec(f'port{n}flip{index}',A,target,
                  'Flipping this coordinate must toggle membership even at the zero word.'),index in [8,2,4,1,16][:n]
        yield spec(f'origin{n}',A,cmp({values[0]:1},'=='),
                   'Unique completion alone forbids the all-zero word.'),False
def gluing():
    for k in (3,4,5):
        names=list('abcde'[:k])
        A=binary(names)
        if k==3:A+=[parity(names,'q')]
        if k==4:A+=bit('u')+[parity('abu','q'),parity('ucd','r')]
        if k==5:A+=bit('u')+bit('v')+[parity('abu','q'),parity('ucv','r'),parity('vde','s')]
        for v in inputs(k):
            # Disallow a single terminal word by bounding its linear matching score.
            target=cmp({x:1 if y else -1 for x,y in zip(names,v)},'<=',sum(v)-1)
            yield spec(f'ports{k}_'+''.join(map(str,v)),A,target,
                       'No assignment of internal binary variables can realize this terminal word.'),bool(sum(v)%2)
def interval():
    # The determinant identity is proved algebraically in METHOD. These checks
    # only concern the span arithmetic, including the seam of the closed ring.
    for u,v in product(range(1,9),repeat=2):
        name=f'span{u}_{v}'
        A=[cmp({'t':1},'>=',1),cmp({'q':1},'>=',1),
           cmp({'l':1,'t':-2,'q':-1},'==',-2),cmp({'l':1},'<=',u+v-1)]
        yield spec(name+'bound',A,cmp({'t':2},'<=',u+v),
            'The determinant width bounds the separation between the two intervals.'),True
        if u==v:
            yield spec(name+'strict',A,cmp({'t':1},'<',u),
                       'The width inequalities alone give a strictly earlier cutoff.'),False
        B=[cmp({'n':1},'>=',4*(u+v)),cmp({'s':1},'>='),cmp({'s':8,'n':-3},'<=')]
        yield spec(name+'lift',B,cmp({'n':1,'s':-2},'>=',u+v),
            'A lift of the shorter leg leaves enough columns free to put a seam outside the target.'),True
        yield spec(name+'copies',B,cmp({'n':1},'>',2*u-2),
            'The norm span contributed by three copies exceeds the entire possible source norm span.'),True
def stationarity():
    # Symmetric pairs of readings are compatible with loss of a chosen bit in both directions.
    for n in range(2,9):
        labels=range(n)
        def x(i,j):return f'p{i}_{j}'
        A=[cmp({x(i,j):1},'>=')for i,j in product(labels,repeat=2)]
        A+=[cmp({x(i,j):1,x(j,i):-1},'==')for i,j in combinations(labels,2)]
        A+=[cmp({x(i,j):1 for i,j in product(labels,repeat=2)},'==',100)]
        net={x(i,j):j-i for i,j in product(labels,repeat=2)if i!=j}
        change={x(i,j):1 for i,j in product(labels,repeat=2)if i!=j}
        up={x(i,j):1 for i,j in product(labels,repeat=2)if i<j}
        yield spec(f'drift{n}',A,cmp(net,'=='),'The ordered reading has zero mean drift.'),True
        yield spec(f'chance{n}',A,cmp(up,'<=',50),'Increase occurs with probability at most one half.'),True
        yield spec(f'fixed{n}',A+[cmp(up,'==')],cmp(change,'=='),
                   'A monotone stationary reading must be constant along transitions.'),True
        yield spec(f'motion{n}',A,cmp(change,'=='),'Every reversible stationary reading is fixed.'),False
if __name__=='__main__':
    for label,tests in [('ports',classification),('glue',gluing),('span',interval),('drift',stationarity)]:
        perform(label,tests())
