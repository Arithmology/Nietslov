"""Research experiment. Input is a finite integer domain and an inequality expr >= 0."""
from fractions import Fraction as Q
from math import prod
import json,sys,time
from pathlib import Path
import milfoil
from milfoil.agent import run

from nietslov import access, index, normalize

def lower(expr, bounds):
    return normalize(bounds,expr)['expression']

def amount(t):return 1 if not isinstance(t,list) else 1+amount(t[1])+amount(t[2])
def bound(t,box,log,guard):
    # Use Milfoil's public interval solver. Split an expression only to respect the native 63-node limit.
    if amount(t)>63:
        op,a,b=t
        x,y=bound(a,box,log,guard); u,v=bound(b,box,log,guard)
        return bound([op,'a','b'],{'a':[str(x),str(y)],'b':[str(u),str(v)]},log,guard)
    params={'box':box,'expression':t,'target':[-10**60,10**60]}
    claim={'id':'range','statement':'Enclose the signed expression on this box.','parameters':{'interval':params},'stages':[{'solvers':['interval']}]}
    ans=run({'version':'milfoil/v1','operation':'evaluate','claims':[claim]})
    assert ans['ok'],ans
    row=ans['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
    if row['status']!='supported':
        assert guard is not None and row['status'] in {'inconclusive','counterexample'},row
        guard.add(row['status'])
    interval=row['details']['enclosure']
    log.append([params,interval])
    return tuple(map(Q,interval))


def build(instance,order,budget,guard=None):
    result=index(**instance,order=order,budget=budget,trace=True)
    t=lower(instance['expr'],instance['bounds'])
    log=[]
    for box,want in result['trace']:
        actual=bound(t,box,log,guard)
        assert actual==want,(box,actual,want)
    stats=result['stats']
    stats['checks']=len(log)
    return result['graph'],stats,log

def orders(bounds):
    levels=[(j,1<<k) for j,b in enumerate(bounds) for k in reversed(range(b.bit_length()))]
    return {'high':sorted(levels,key=lambda t:(-t[1],t[0])),
            'reverse':sorted(levels,key=lambda t:(-t[1],-t[0])),
            'group':levels,'low':sorted(levels,key=lambda t:(t[1],t[0]))}

def save(path,data):
    Path(path).write_text(json.dumps(data,separators=(',',':'))+'\n')
def discover(obj,folder,control=None):
    folder=Path(folder);folder.mkdir(parents=True,exist_ok=True)
    save(folder/'input.json',obj)
    summary={'grid':prod(x+1 for x in obj['bounds']),'milfoil':milfoil.__version__,'orders':{}}
    win=None; best=None; audit=None
    for id_,order in orders(obj['bounds']).items():
        budget=75000 if best is None else max(2000,2*summary['orders'][win]['states'])
        start=time.perf_counter()
        guard=set() if control is not None else None
        res,stats,log=build(obj,order,budget,guard)
        if guard:
            # The original guard rejects this enclosure. Save the independently
            # computed high-order graph once for the separate enclosure control.
            assert id_=='high' and res and 'counterexample' in guard
            print('Reproduced original guard failure',folder)
            control.mkdir(exist_ok=True)
            assert not any(control.iterdir())
            for name,value in [('graph',res),('intervals',log),('summary',stats)]:
                save(control/(name+'.json'),value)
            return
        stats.update(budget=budget,seconds=round(time.perf_counter()-start,5))
        summary['orders'][id_]=stats
        if res:
            stats['count']=res['count']
            if best:assert best['count']==res['count']
            if not best or len(res['nodes'])<len(best['nodes']):best=res;win=id_;audit=log
    summary['winner']=win
    if best is not None:
        save(folder/'graph.json',best);save(folder/'intervals.json',audit)
        summary.update(branches=len(best['nodes'])-2,valid=best['count'],total_checks=sum(s['checks'] for s in summary['orders'].values()))
        if best['count']:
            for a in range(0,best['count'],max(1,best['count']//577)):
                pt=access(best,address=a);assert access(best,point=pt)==a
    save(folder/'summary.json',summary)
    print(folder,summary,flush=True)
if __name__=='__main__':
    for i,case in enumerate(json.loads(Path(sys.argv[1]).read_text())):
        discover(case,Path(sys.argv[2])/str(i))
