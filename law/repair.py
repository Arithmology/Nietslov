"""Remove entire currents. Nothing in the update rule refers to the previous pattern."""
from lib import *
import subprocess,tempfile,statistics
from laws import parse,routes
def run_one(binary,trials,n,q,d,runs,steps):
    first=next(r['first']for r in trials if r['n']==n and r['q']==(256 if n==6 else 16))
    routes(n,parse(n,first))
    labels=sorted(set(abs(v)for v in first if v))
    initial=[(1 if v>0 else -1)*(labels.index(abs(v))+1)if v else 0 for v in first]
    raw=subprocess.run([binary,*map(str,[n,q,runs,steps,d])],input=' '.join(map(str,initial)),check=True,capture_output=True,text=True)
    records=[list(map(int,r.split()))for r in raw.stdout.splitlines()]
    assert len(records)==runs
    hits=[r[0]for r in records if r[0]]
    stats=dict(entered=len(hits),median=statistics.median(hits)if hits else None,
               same_structure=sum(r[1]==len(labels)for r in records),
               same_arrows=sum(r[2]==len(labels)for r in records),same_names=sum(r[3]==len(labels)for r in records))
    return dict(n=n,q=q,d=d,runs=runs,horizon=steps,initial=initial,stats=stats,observations=records)
def main():
    report=[];trials=get('trials.json')
    with tempfile.TemporaryDirectory()as work:
        binary=work+'/repair'
        subprocess.run(['c++','-std=c++17','-O3',str(base/'repair.cpp'),'-o',binary],check=True)
        for n,q,d in itertools.product((6,7),(16,256),(1,2)):
            row=run_one(binary,trials,n,q,d,1024,100000)
            print(n,q,d,row['stats'],flush=True)
            report.append(row)
    save('repair.json',report)
if __name__=='__main__':main()
