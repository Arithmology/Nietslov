"""Interleaved transfers from equal inventories. Observing an epoch does not affect the model."""
from lib import *
import statistics,subprocess,tempfile
def trials(exe,q,d,runs=192,steps=300000):
    raw=subprocess.check_output([exe,*map(str,(q,d,runs,steps))],text=True)
    rows=[];sample=None
    for i,r in enumerate(raw.splitlines()):
        s,hit,late,neutral,end,life,censored,*links=map(int,r.split())
        assert i==s
        if not s and hit:sample=links
        rows.append([hit,late,neutral,end,life,censored]+links)
    assert len(rows)==runs
    hits=[r[0]for r in rows if r[0]]
    durations=[r[4]for r in rows if r[0]and not r[5]]
    freq=[r[1]/(steps//2)for r in rows]
    metrics=dict(hits=len(hits),hit_median=statistics.median(hits) if hits else None,
        late=statistics.mean(freq),se=statistics.stdev(freq)/math.sqrt(runs),
        balanced=statistics.mean(r[2]/(steps//2)for r in rows),final=sum(r[3]for r in rows),
        median_duration=statistics.median(durations) if durations else None,
        censored=sum(r[5]for r in rows))
    return dict(q=q,d=d,runs=runs,epochs=steps,summary=metrics,first=sample,data=rows)
def main():
    report=[]
    with tempfile.TemporaryDirectory()as work:
        exe=work+'/local'
        subprocess.run(['c++','-O3','-std=c++17',str(base/'local.cpp'),'-o',exe],check=True)
        for d in (1,256,4096,65536):
            row=trials(exe,256,d);report.append(row)
            print(d,row['summary'],flush=True)
    save('local-trials.json',report)
if __name__=='__main__':main()
