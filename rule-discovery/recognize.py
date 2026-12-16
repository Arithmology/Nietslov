"""Independent, after-the-fact interpretation. This file is not imported by discovery."""
from kernel import load,save,itertools
from actions import actions,table
def check(tag):
    data=load(tag+'.json')
    a,b=data['first'],data['second']
    n=len(a)
    R=range(n)
    assert n==7 and len(b)==n
    # Exhaustive independent check of completeness.
    valid={(0,)+tail for tail in itertools.product(R,repeat=n-1)
           if all(((0,)+tail)[a[i][j]]==a[((0,)+tail)[i]][((0,)+tail)[j]] for i in R for j in R)}
    assert valid==set(map(tuple,data['maps']))
    assert [h[1] for h in data['maps']]==list(R)
    norm=(lambda k:k%n) if tag=='A' else (lambda k:min(k,n-1))
    assert all(a[i][j]==norm(i+j) and b[i][j]==norm(i*j) for i in R for j in R)
    return dict(checked_entries=2*n*n,maps_considered=n**(n-1),valid=len(valid),first34=a[3][4],second34=b[3][4])
report={tag:check(tag) for tag in 'AB'}
a=load('A.json')['world'];b=load('B.json')['world']
assert a['start']==b['start'] and a['out']==b['out']
assert sum(ia!=ib for x,y in zip(a['next'],b['next']) for ia,ib in zip(x,y))==1
control=load('blind-learned.json')[8]['model']
maps,g=actions(control)
t=table(maps)
i,j=g
assert t[i][j]!=t[j][i]
report['control']=dict(world=8,actions=len(maps),generators=g,ab=t[i][j],ba=t[j][i])
save('recognition.json',report)
print(report)
