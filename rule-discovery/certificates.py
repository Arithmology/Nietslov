"""Coinductive certificates. A relation with equal outputs closed under either next input."""
import milfoil
from milfoil.agent import run as evaluate
from kernel import *

def mf(request):
    """Retry a timed-out Z3 conjunction without changing any constraint."""
    from copy import deepcopy
    for attempt in range(3):
        response = evaluate(request)
        if not response['ok'] or attempt == 2:
            return response
        item = response['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
        if (item['status'] != 'inconclusive'
                or item['details'].get('reason') not in ('timeout', 'canceled')):
            return response
        print("Retrying timed-out claim", item['claim_id'], flush=True)
        request = deepcopy(request)
        request['claims'][0]['parameters']['z3']['assumptions'].reverse()

def pair(i,j):return f'r{i}_{j}'
def cmp(d,op,k=0):return dict(coefficients=d,op=op,rhs=k)
def certificate(w,h,label):
    vars={};asm=[]
    for i,wi in enumerate(w['next']):
        for j,hj in enumerate(h['next']):
            p=pair(i,j); vars[p]='int'
            asm.extend([cmp({p:1},'>='),cmp({p:1},'<=',int(w['out'][i]==h['out'][j]))])
            for i1,j1 in zip(wi,hj):
                q=pair(i1,j1)
                if p!=q: asm.append(cmp({p:1,q:-1},'<='))
    init=pair(w['start'],h['start'])
    z3=dict(variables=vars,assumptions=asm,target=cmp({init:1},'=='))
    claim=dict(id=label,statement='No output-preserving relation closed under both inputs contains this starting pair.',parameters={'z3':z3},stages=[dict(solvers=['z3'])])
    req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
    resp=mf(req); assert resp['ok']
    ev=resp['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
    if ev['status']=='counterexample':
        witness=ev['counterexample']['assignments']
        active={(i,j) for i in range(len(w['out'])) for j in range(len(h['out'])) if int(witness.get(pair(i,j),'0'))}
        assert (w['start'],h['start']) in active
        assert all(w['out'][i]==h['out'][j] and all((a,b) in active for a,b in zip(w['next'][i],h['next'][j])) for i,j in active)
    return dict(request=req,response=resp),ev['status']
if __name__=='__main__':
    out=[];summary=[]
    for j,(w,r) in enumerate(zip(load('worlds.json'),load('blind-learned.json'),strict=True)):
        h=r['model']
        assert r['ok']
        entry,status=certificate(w,h,f'world{j}'); assert status=='counterexample',status
        out.append(entry)
        # Flip the output reached at greatest shortest distance in the learned model.
        wrong=dict(h,out=h['out'].copy());wrong['out'][-1]^=1
        entry,status=certificate(w,wrong,f'changed{j}');assert status=='supported',status
        short=distinguish(w,wrong);assert short is not None
        out.append(entry)
        summary.append({'world':j,'certificate':True,'altered_distinction':short,'states':len(h['out'])})
    save('certificates.json',out);save('certified.json',summary)
    print(milfoil.__version__,len(out),'checks')
