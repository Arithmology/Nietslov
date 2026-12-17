"""Cross-check recovered integer progressions with the frozen generic graph."""
from pathlib import Path
import json
from discover import orders,build,save,access
from nietslov import prepare
from itertools import product
root=Path(__file__).parent
rows=json.loads((root/'projection'/'index.json').read_text())
out={}
for name,case in rows.items():
    inp=case['source']
    if name in ['raw','expanded']:
        graph=json.loads((root/'main'/'0'/'graph.json').read_text())
        stats=None
    else:
        graph,stats,_=build(inp,orders(inp['bounds'])['high'],75000)
        assert graph
        save(root/'projection'/(name+'-graph.json'),graph)
    prepared=prepare(graph)
    if 'rows' in case:
        assert graph['count']==case['count']
        a,b=case['form']
        (u,p),(v,q)=case['inverse']
        assert a*u+b*v==1 and p==b and q==-a
        hits=0
        for d,L,U in case['rows']:
            for t in {L,U,(U+L)//2,L-1,U+1}:
                x,y=u*d+p*t,v*d+q*t
                addr=access(prepared,point=(x,y))
                if L<=t<=U:
                    assert addr is not None and access(prepared,address=addr)==[x,y]
                    hits+=1
                else: assert addr is None
        out[name]={'graph_count':graph['count'],'matched':True,'samples':hits,'rows':len(case['rows']),'states':stats}
    else:out[name]={'graph_count':graph['count'],'graph_only':True,'states':stats}
    if name in ('quartic','perturb'):
        true=lambda i,j: (10<=(3*i-2*j)**2<=100 if name=='quartic' else (3*i-2*j)**2<=25+i)
        for i,j in product(*(range(v+1) for v in inp['bounds'])):
            assert true(i,j)==(access(prepared,point=(i,j)) is not None)
        out[name]['enumeration']=True
    if name=='unequal':
        # Sum over x directly as an independent count of permissible y values.
        m,n=inp['bounds'];c=sum(max(0,min(n,(2*i+515)//3)-max(0,(2*i+485+2)//3)+1) for i in range(m+1))
        assert c==graph['count']
        out[name]['independent']=c
    print(name,out[name],flush=True)
save(root/'projection'/'audit.json',out)
