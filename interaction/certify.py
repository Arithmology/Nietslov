"""Ask Milfoil to reconstruct the scale, check all alternatives and locate failures."""
from lib import *
from census import expand,equations
from itertools import product,combinations

def clean(d):return {k:v for k,v in d.items()if v}
def constraints(ns,records):
    vars={p+str(x):'real' for p in 'hg' for x in ns}
    asm=[]
    for x,y,z in records:
        a=collections.Counter()
        a['h'+str(z)]+=1;a['h'+str(x)]-=1;a['g'+str(y)]-=1
        asm.append(cmp(clean(a),'=='))
    return vars,asm
def query(tag,model,target,text,extra=()):
    v,a=model
    return claim(tag,dict(variables=v,assumptions=a+list(extra),target=target),text)
def check_batch(tests,status,record):
    solved=audit(tests,record)
    assert all(v['status']==status and v['details']['assumptions']=='sat' for v in solved)
    return solved
def from_cycle(H):
    C=expand(H)
    return constraints(range(7),[(x,y,C[(i+1)%len(C)][0]) for i,(x,y) in enumerate(C)])
def census(rec):
    tests=[]
    for i,ex in enumerate(get('contacts.json')['nonconstant']):
        if ex['injective']:continue
        H=ex['half'];N=equations(expand(H)).nullspace()
        a,b=next((x,y)for x,y in combinations(range(7),2) if all(u[x]==u[y]for u in N))
        tests.append(query(f'collapse{i}',from_cycle(H),cmp({f'h{a}':1,f'h{b}':-1},'=='),
            f'Every additive labeling identifies distinct states {a} and {b}.'))
    check_batch(tests,'supported',rec)
    # Every remaining long orbit's scale is unique up to translation and
    # nonzero rescaling. Fix two arbitrary coordinates to remove that freedom.
    tests=[]
    for i,r in enumerate(get('census.json')['longest']['7']):
        m=from_cycle(r['half'])
        extra=[cmp({'h0':1},'==',r['h'][0]),cmp({'h1':1},'==',r['h'][1])]
        for key in ('h','g'):
            for j,a in enumerate(r[key]):
                tests.append(query(f'scale{i}{key}{j}',m,cmp({key+str(j):1},'==',a),
                     'The two reference levels determine this coordinate or effect.',extra))
    check_batch(tests,'supported',rec)

def device(rec):
    F=get('device.json');data=get('readout.json');C=data['cycle']
    all_edges=[(x,y,F[x][y])for x,y in product(F,repeat=2)]
    edges=[e for e in all_edges if e[0]+e[1] in C]
    # No response equivalence, displacement or scale beyond two normalizing
    # anchor levels enters these reconstruction queries.
    anchors=[cmp({'hF':1},'==',0),cmp({'hD':1},'==',1)]
    tests=[]
    for i,(x,y,z) in enumerate(edges):
        model=constraints(F,edges[:i]+edges[i+1:])
        tests.append(query(f'missing{i}',model,cmp({'gC':1},'==',0),
             'The observed transitions under these reference levels force C to have zero effect.',anchors))
    ev=check_batch(tests,'counterexample',rec)
    predictions=[];tests=[]
    for i,((x,y,z),e) in enumerate(zip(edges,ev)):
        val={k:Fraction(v)for k,v in e['counterexample']['assignments'].items()}
        pred,=[u for u in F if val['h'+u]==val['h'+x]+val['g'+y]]
        assert pred==z
        predictions.append([x,y,pred])
        # Ensure the predicted destination holds independently of the chosen
        # witness. All seven levels remain distinct under every solution.
        model=constraints(F,edges[:i]+edges[i+1:])
        relation=constraints(F,[(x,y,z)])[1][0]
        tests.append(query(f'implied{i}',model,relation,'The missing response satisfies this equality.'))
    check_batch(tests,'supported',rec)
    # The full set has a unique normalized solution, so each subset that implies
    # the missing equation has the same unique solution.
    tests=[];model=constraints(F,edges)
    for x in F:
        for key,v in [('h',data['h'][x]),('g',data['value'][data['labels'][x]])]:
            tests.append(query('unique'+key+x,model,cmp({key+x:1},'==',v),
                'Every normalized solution has this value.',anchors))
    check_batch(tests,'supported',rec)
    full=constraints(F,all_edges)
    tests=[query('global'+y,full,cmp({'g'+y:1},'=='),
           'All-context additive measurement on this finite table forces this effect to vanish.')for y in F]
    check_batch(tests,'supported',rec)
    h=data['h'];g={a:data['value'][v]for a,v in data['labels'].items()}
    violations=[x+y for x,y,z in all_edges if h[z]!=h[x]+g[y]]
    assert not set(C).intersection(violations)
    save('audit.json',dict(leave_one_out=predictions,off_orbit_violations=violations))
def main():
    rec=[];census(rec);device(rec)
    save('scale-checks.json',rec)
    print(collections.Counter(e['status'] for r in rec for e in r['evidence']))
if __name__=='__main__':main()
