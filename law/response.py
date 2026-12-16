"""Measure responses of the transfer process itself, with no added pulses."""
from laws import *
import subprocess,tempfile
from math import perm
def test(exe,m,targets,previous):
    runs=48;epochs=100000
    raw=subprocess.check_output([exe,str(m),str(runs),str(epochs)],text=True)
    records=[Counter()for _ in range(runs)];example=None
    for line in raw.splitlines():
        trial,epoch,key,num,*links=line.split()
        report=records[int(trial)]
        report['samples']+=1;report['channels']+=int(num)
        report['full']+=int('0'not in links)
        if '!' in key:
            report['branched']+=1
            continue
        T=tuple(tuple(map(int,key[i:i+6])) for i in range(0,36,6))
        if T in targets:
            report['structure']+=1
            if T in previous:
                report['prior']+=1
                if example is None:
                    example=dict(trial=int(trial),epoch=int(epoch),links=list(map(int,links)),
                                 channels=int(num),table=T,relabel=previous[T])
    total=sum(records,Counter())
    assert total['samples']==runs*epochs//400
    return dict(m=m,runs=runs,epochs=epochs,total=total,trials=records,first_match=example)
def main():
    targets={routes(6,oriented(s['triples'],bits))[0]for s in get('laws.json')['census'][0]['systems']
             for bits in product(range(2),repeat=4)}
    previous={renamed(reference(),p):p for p in permutations(range(6))}
    assert len(previous)==180 and len(targets)==480 and set(previous)<=targets
    data=[]
    with tempfile.TemporaryDirectory()as work:
        exe=work+'/response'
        subprocess.run(['c++','-O3','-std=c++17',str(base/'response.cpp'),'-o',exe],check=True)
        for m in (1,8,12,16,24,32,64):
            row=test(exe,m,targets,previous);data.append(row)
            d=m*m;q=256
            z=next((Fraction(x['total'])for x in get('local-counts.json')if x['d']==d),None)
            if z and m>1:
                lb=Fraction(480*perm(q,4)*(2*(q-4))**3,d**3)/z
                row['guaranteed_mass']=float(lb)
            print(m,row['total'],row.get('guaranteed_mass'),flush=True)
    save('response.json',data)
if __name__=='__main__':main()
