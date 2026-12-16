"""Cross-check the surviving histories directly by constraining their observed words."""
import z3 as z
from lib import *
from census import expand
from returns import loops,observations
S=range(7)
T=[z.Function('s'+str(s),z.BitVecSort(3),z.BitVecSort(3)) for s in S]
def solutions(c):
    w=[''.join(map(str,p))for p in c]
    sol=z.SolverFor('QF_UFBV')
    sol.set(timeout=30000)
    for column in T:
        for x in S:sol.add(column(x)!=7)
    for x,s,y in observations(c):sol.add(T[s](x)==y)
    for word in dict.fromkeys(loops(w)):
        for x in S:
            f=x
            for s in word:f=T[int(s)](f)
            sol.add(f==x)
    while True:
        result=sol.check()
        if result==z.unsat:return
        assert result==z.sat,sol.reason_unknown()
        m=sol.model()
        value=[[m.eval(t(x)).as_long()for x in S]for t in T]
        yield value
        sol.add(z.Or([T[y](x)!=value[y][x]for x,y in itertools.product(S,repeat=2)]))

def compare(c,table):
    stable=get('stable.json')
    ref=get('readout.json')['cycle']
    for i in range(len(ref)):
        names={j:l for p,q in zip(c,ref[i:]+ref[:i])for j,l in zip(p,q)}
        if len(set(names.values()))!=7:continue
        if not all(''.join(names[j]for j in p)==q for p,q in zip(c,ref[i:]+ref[:i])):continue
        if all(names[table[y][x]]==stable[names[x]][names[y]]for x,y in itertools.product(S,repeat=2)):
            return True
    return False

def main():
    report=[]
    for r in get('complete.json'):
        c=expand(r['half'])
        v=list(solutions(c))
        assert sorted(v)==sorted(k['actions']for k in r['results'])
        for k in r['results']:assert compare(c,k['actions'])==k['usable']
        report.append(len(v));print(r['word'],len(v),flush=True)
    assert sum(report)==4
    save('direct.json',dict(version=z.get_version_string(),models=report))
if __name__=='__main__':main()
