from kernel import *
from milfoil.agent import run as mf
import milfoil
def constraint(d,op,rhs):return dict(coefficients=d,op=op,rhs=rhs)
def choose(data,tag):
    available=[i for i,r in enumerate(data) if all(x['ok'] for x in r['results'])]
    assert available
    # A one-hot policy. All costs are observations + equivalence questions. Ties use program index.
    keys={f'p{i}':i for i in available}
    scores={var:sum(x['probes']+x['judgments'] for x in data[i]['results']) for var,i in keys.items()}
    cost={k:v*len(data)+keys[k] for k,v in scores.items()}
    assume=[constraint({v:1},'>=',0) for v in keys]+[constraint(dict.fromkeys(keys,1),'==',1)]
    def test(lb,step):
        binding=dict(variables=dict.fromkeys(keys,'int'),assumptions=assume,target=constraint(cost,'>=',lb))
        claim=dict(id=f'step{step}',statement=f'Every qualifying program has integer objective at least {lb}.',parameters={'z3':binding},stages=[dict(solvers=['z3'])])
        req=dict(version='milfoil/v1',operation='evaluate',claims=[claim])
        response=mf(req);assert response['ok'] and response==mf(req)
        evidence=response['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
        record.append(dict(request=req,response=response))
        if evidence['status']=='supported':return None
        assert evidence['status']=='counterexample',evidence
        active=[k for k,v in evidence['counterexample']['assignments'].items() if int(v)]
        assert len(active)==1 and cost[active[0]]<lb
        return active[0]
    record=[]
    # Restrict the objective using each witness. Finite, no arithmetic inside candidates.
    lo=0;hi=max(cost.values())+1
    winner=test(hi,0);hi=cost[winner]
    while lo<hi:
        bound=(lo+hi+1)//2
        w=test(bound,len(record))
        if w is None:lo=bound
        else:winner=w;hi=cost[w]
    assert lo==hi==cost[winner] and test(hi,len(record)) is None
    save(tag+'-solver.json',record)
    return dict(milfoil=milfoil.__version__,index=keys[winner],eligible=len(keys),total=len(data),
      score=scores[winner],chosen=data[keys[winner]]['program'],checks=len(record))
if __name__=='__main__':
    W=training();save('train-worlds.json',W)
    data=[dict(program=p,results=[run(w,p) for w in W]) for p in programs()]
    save('train-results.json',data)
    report=choose(data,'train')
    print(report)
    save('training.json',report);save('transplant.json',report['chosen'])
