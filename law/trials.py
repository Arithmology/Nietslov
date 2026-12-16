"""Finite horizon trials. Never stop at a desired configuration."""
from lib import *
import subprocess,tempfile,statistics
def run_trials(binary,n,q,count=192,steps=300000):
    reply=subprocess.run([binary,str(n),str(q),str(count),str(steps)],capture_output=True,check=True,text=True)
    data=[];snapshot=None
    for i,line in enumerate(reply.stdout.splitlines()):
        s,hit,duration,ended,episodes,balanced,active,last,*links=map(int,line.split())
        assert s==i
        if not i and hit:
            assert len(links)==n*(n-1)//2
            snapshot=links
        data.append([hit,duration,ended,episodes,balanced,active,last])
    assert len(data)==count
    hits=[r[0]for r in data if r[0]]
    durations=[r[1]for r in data if r[0] and r[2]]
    fractions=[r[-2]/(steps//2)for r in data]
    stats=dict(hits=len(hits),end=sum(row[-1] for row in data),
        hit_median=statistics.median(hits) if hits else None,
        censored=len(hits)-len(durations),
        observed_duration=statistics.median(durations) if durations else None,
        at_least_100=sum(r[1]>=100 for r in data),
        late=statistics.mean(fractions),se=statistics.stdev(fractions)/math.sqrt(count),
        closed=statistics.mean(r[4]/(steps//2)for r in data))
    return dict(n=n,q=q,runs=count,steps=steps,summary=stats,first=snapshot,data=data)
if __name__=='__main__':
    report=[]
    with tempfile.TemporaryDirectory()as work:
        binary=work+'/motion'
        subprocess.run(['c++','-std=c++17','-O3',str(base/'motion.cpp'),'-o',binary],check=True)
        for n,q in itertools.product((6,7),(16,64,256,1024)):
            r=run_trials(binary,n,q);report.append(r)
            print(n,q,r['summary'],flush=True)
    save('trials.json',report)
