"""Score actual receiver changes, snapshots and effects with Milfoil."""
from lib import *
from circulation import step
from delivery import events
from fractions import Fraction as Q
from old import T
states='ABCD'

def exact_step(dist,successor,p):
    more=collections.defaultdict(Q)
    for pair,w in dist.items():
        for i,k in enumerate([p,1-p]):
            more[successor(pair,i)]+=w*k
    return more

def old(pair,i):
    x,y=pair
    return (T[y][x],y) if not i else (x,T[x][y])

def observe(dist,label):
    values=collections.defaultdict(Q)
    for p,w in dist.items():values[str(label(p))]+=w
    return dict(values)

def schedule(t,s,p):
    g,e=events(t,s)
    # Expected attempts until first actual use. Collapse idle self-loops.
    # Record the output of the action itself, without its time or actor.
    def compute(q,seen):
        assert q not in seen
        wait=Q(1);go=Q(0);possible=set()
        for i,kind in e[q]:
            w=(1-p)if i else p;go+=w
            if kind=='use':possible.add(q[i]+g[q][i][i])
            else:
                cost,answers=compute(g[q][i],seen|{q})
                wait+=w*cost;possible.update(answers)
        return wait/go,possible
    cost,answers=compute(('H',s),set());answer,=answers
    return cost,answer

def provisions(p):
    t=get('extended.json')
    scenarios=collections.defaultdict(dict);costs={}
    for i,s in enumerate(states):
        start={('H',s):Q(1)};prior={(2,i):Q(1)}
        d=start
        for n in range(1,17):
            d=exact_step(d,lambda q,j:step(t,q,j),p)
            if n<=4:prior=exact_step(prior,old,p)
            if n in (1,4,8,16):scenarios['X'+str(n)][s]=observe(d,lambda pair:pair[0])
        scenarios['oldX4'][s]=observe(prior,lambda pair:pair[0])
        scenarios['first'][s]={t['H'][s]:Q(1)}
        cost,action=schedule(t,s,p)
        costs[s]=str(cost)
        scenarios['use'][s]={action:Q(1)}
        scenarios['after'][s]={action[-1]:Q(1)}
    return scenarios,costs

def evaluate(cases,weights):
    tests={};expected={}
    for case,likelihood in cases.items():
        outputs=sorted(set().union(*likelihood.values()))
        channels={s:{y:likelihood[s].get(y,Q(0)) for y in outputs} for s in states}
        assert all(sum(r.values())==1 for r in channels.values())
        mass={z:sum(weights[s]*channels[s][z]for s in states)for z in outputs}
        expected[case]=sum(float(weights[s]*v)*math.log2(v/mass[z])for s in states for z,v in channels[s].items()if v)
        tests[case]=dict(cost=1,likelihoods={s:{z:float(v)for z,v in row.items()}for s,row in channels.items()})
    req=dict(version='milfoil/v1',operation='investigate',prior={s:float(weights[s])for s in states},cost_unit='trial',tests=tests)
    out=run(req);assert out['ok'],str(out)[:400]
    ev=out['result']
    assert ev['conflict']is None
    bits={v['test']:v['bits_per_cost']for v in ev['ranking']}
    assert all(math.isclose(v,expected[k],abs_tol=1e-10)for k,v in bits.items())
    assert math.isclose(bits['use'],ev['entropy_bits'],abs_tol=1e-10)
    return dict(request=req,evidence=ev),bits

def main():
    report=[];records=[]
    for p in (Q(1,100),Q(1,10),Q(1,4),Q(1,2),Q(3,4),Q(9,10),Q(99,100)):
        cases,cost=provisions(p)
        for label,weights in [('equal',[1,1,1,1]),('skew',[7,1,1,1])]:
            req,bits=evaluate(cases,dict(zip(states,[Q(w,sum(weights))for w in weights])))
            if label=='equal':
                assert bits['first']==bits['after']==1 and bits['use']==2
                print(p,*(round(bits[k],6)for k in ('oldX4','X4','X16','use')),float(sum(map(Q,cost.values()))/4))
            report.append(dict(p=str(p),prior=label,attempts=cost,bits=bits))
            records.append(req)
    save('information.json',report);save('rankings.json',records)
if __name__=='__main__':main()
