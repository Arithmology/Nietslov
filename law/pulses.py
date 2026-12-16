"""Score traces after the run. The tracer has no target interaction table."""
from laws import *
from collections import Counter
import tempfile,subprocess
def test(exe,m,targets,previous):
    runs=48;epochs=100000
    raw=subprocess.check_output([exe,str(m),str(runs),str(epochs)],text=True)
    records=[Counter()for _ in range(runs)];example=None
    for line in raw.splitlines():
        trial,epoch,*paths=line.split()
        report=records[int(trial)]
        report['windows']+=1
        report['started']+=len(paths)
        for length in (1,12):
            T=[[x]*6 for x in range(6)]
            for p in paths:
                if len(p)<length+2:continue
                x,y,z=map(int,p[:3])
                if length>1 and any(c!=p[j%3]for j,c in enumerate(p)):continue
                T[x][y]=z
            key=tuple(map(tuple,T))
            if key in targets:
                report['structure'+str(length)]+=1
                if key in previous:
                    report['prior'+str(length)]+=1
                    if length==12 and example is None:
                        example=dict(trial=int(trial),epoch=int(epoch),paths=paths,
                                    table=key,relabel=previous[key])
    total=sum(records,Counter())
    assert total['windows']==runs*epochs//400
    return dict(m=m,runs=runs,epochs=epochs,total=total,trials=records,first_match=example)
def main():
    targets={routes(6,oriented(s['triples'],bits))[0]for s in get('laws.json')['census'][0]['systems']
             for bits in product(range(2),repeat=4)}
    previous={renamed(reference(),p):p for p in permutations(range(6))}
    assert len(previous)==180 and len(targets)==480 and set(previous)<=targets
    data=[]
    with tempfile.TemporaryDirectory()as work:
        exe=work+'/pulses'
        subprocess.run(['c++','-O3','-std=c++17',str(base/'pulses.cpp'),'-o',exe],check=True)
        for m in (1,16,64,256):
            row=test(exe,m,targets,previous);data.append(row)
            print(m,row['total'],flush=True)
    save('pulses.json',data)
if __name__=='__main__':main()
