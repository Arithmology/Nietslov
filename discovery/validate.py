"""Exhaustive address, membership and comparison checks on withheld relations only."""
import itertools,json,hashlib,time
from pathlib import Path
from discover import access,save
root=Path(__file__).parent
read=lambda path:json.loads((root/path).read_text())
hashes={file:hashlib.sha256((root/file).read_bytes()).hexdigest() for file in ('discover.py','blind.json','ground-truth.json')}
assert hashes=={'discover.py':'bbd7c31098f711590272d7cf941dff1115a372649902e59ffc01bd85ef668dd0','blind.json':'b2883fc5461699901b063869b4087e4408a74309f7f6b23ac643224e249de28e','ground-truth.json':'aadfc9b0ea78ac70f12f52eb9270d56df3c789ed07ea91c557828963918ed63d'}
def value(expr,x):
    if type(expr)==int:return expr
    if type(expr)==str:return x[int(expr[1:])]
    op,a,b=expr; u,v=value(a,x),value(b,x)
    if op=='+':return u+v
    if op=='-':return u-v
    assert op=='*'
    return u*v
report=[]
for j,(item,truth) in enumerate(zip(read('blind.json'),read('ground-truth.json'),strict=True)):
    base=root/'blind'/str(j)
    frozen=(base/'graph.json').exists()
    if not frozen:base=root/'repaired'
    x=list(itertools.product(*(range(u+1) for u in item['bounds'])))
    expected=[p for p in x if value(item['expr'],p)>=0]
    assert expected==list(map(tuple,truth)), j
    if not (base/'graph.json').exists():
        print('Unavailable',j);continue
    graph=read(base/'graph.json')
    assert graph['count']==len(truth)
    ranks=[access(graph,point=p) for p in x]
    assert [p for p,a in zip(x,ranks) if a is not None]==expected
    assert sorted(a for a in ranks if a is not None)==list(range(len(expected)))
    for p,a in zip(x,ranks):
        if a is not None:assert tuple(access(graph,address=a))==p
    summary=read(base/'summary.json')
    row={'index':j,'frozen':frozen,'grid':len(x),'valid':len(truth),'nodes':len(graph['nodes'])-2,'winner':summary.get('winner','high only'),'checks':summary.get('total_checks',summary.get('checks')),'exhaustive':True}
    report.append(row);print(row)
print('totals',[(k,sum(i[k] for i in report)) for k in ['grid','valid','checks']])
save(root/'validation.json',dict(hashes=hashes,tests=report))
