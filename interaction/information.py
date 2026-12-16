"""Measure what the returned signal reveals. The running machine uses no scores."""
from lib import *

def compare(F,a,y1,y2):
    # First two receiver updates agree. Vary only the second outgoing signal.
    q=F[a][y1];r=F[q][y1]
    assert all((F[a][y],F[y][a],F[q][y])==(q,y,r) for y in (y1,y2))
    names={s:''.join(t for t in F if all(F[x][s]==F[x][t]for x in F))for s in F}
    logs=[]
    for p in (0.5,0.25,0.1):
        for read in ('state','effect'):
            label=names if read=='effect'else {v:v for v in F}
            tests={}
            for s in F:
                probs={y:{out:int(label[F[r][F[y][s]]]==out) for out in sorted(set(label.values()))}
                       for y in (y1,y2)}
                tests[s]=dict(cost=1,likelihoods=probs)
            req=dict(version='milfoil/v1',operation='investigate',prior={y1:p,y2:1-p},cost_unit='probe',tests=tests)
            resp=run(req);assert resp['ok'],str(resp)[:500]
            result=resp['result'];assert result['conflict'] is None
            values={t['test']:t['bits_per_cost']for t in result['ranking']}
            for s,v in values.items():
                info=-p*math.log2(p)-(1-p)*math.log2(1-p)
                diff=label[F[r][F[y1][s]]]!=label[F[r][F[y2][s]]]
                assert math.isclose(v,info if diff else 0,abs_tol=1e-10)
            logs.append(dict(readout=read,actual=q,held=a,request=req,evidence=result))
            if p==.5:print(read,q,a,values)
    return logs

def main():
    report={}
    for kind in ('stable','device'):
        report[kind]=compare(get(kind+'.json'),'A','E','G')
    v=next(t for r in get('complete.json')for t in r['results']if not t['usable'])
    t=v['actions']
    F={str(x):{str(y):str(t[y][x])for y in range(7)}for x in range(7)}
    report['other']=compare(F,'0','3','4')
    for key,logs in report.items():
        for entry in logs:
            score={t['test']:t['bits_per_cost']for t in entry['evidence']['ranking']}
            assert score[entry['held']]==0
            assert (score[entry['actual']]>0)==(key!='other' or entry['readout']=='state')
    sample=get('access.json')['survey'][-1]['examples']['cyclic']
    t=sample['T']
    for label in ('state','effect'):
        tests={}
        for name,rows in sample['test'].items():
            f=lambda x: str(x) if label=='state' else str(t.index(t[x]))
            outcomes={str(start[1]):f(last[0]) for start,_,_,last in rows}
            probs={key:{str(i):int(str(i)==out) for i in range(4)} for key,out in outcomes.items()}
            tests[name]=dict(cost=3,likelihoods=probs)
        req=dict(version='milfoil/v1',operation='investigate',prior={'0':0.5,'2':0.5},cost_unit='update',tests=tests)
        resp=run(req);assert resp['ok'],str(resp)[:500]
        evidence=resp['result'];assert evidence['conflict']is None
        a,b=evidence['ranking']
        assert a['test']=='probe' and a['bits_per_cost']==1/3 and b['bits_per_cost']==0
        report.setdefault('schedules',[]).append(dict(request=req,evidence=evidence,readout=label))
    save('information.json',report)
if __name__=='__main__':main()
