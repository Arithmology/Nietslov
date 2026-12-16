"""Ask Milfoil for exact reachability and incidence certificates."""
from lib import *
from old import T
from itertools import product

class Implications:
    # Each implication u => v is a linear inequality u <= v.
    # An assignment separating seeds from target gives a separating set at 1.
    def __init__(self):
        self.names={};self.seeds=[];self.edges=set()
    def name(self,x):
        return self.names.setdefault(x,'z'+str(len(self.names)))
    def start(self,a):self.seeds.append(self.name(a))
    def add(self,a,b):
        if a!=b:self.edges.add((self.name(a),self.name(b)))
    def query(self,label,text):
        target=cmp({self.name('hit'):1},'>=',1)
        asm=[cmp({s:1},'>=',1)for s in self.seeds]+[cmp({a:1,b:-1},'<=')for a,b in sorted(self.edges)]
        return claim(label,dict(variables={k:'real'for k in self.names.values()},assumptions=asm,target=target),text)

def old_paths():
    for y,z,v in product(range(4),(1,3),range(4)):
        p=Implications();p.start((0,y))
        for b in range(4):
            p.add((0,b),(0,T[2][b]))
            if T[b][2]==z:p.add((0,b),(1,b))
            p.add((1,b),(1,T[z][b]))
        p.add((1,v),'hit')
        yield p.query('old'+str(y)+str(z)+str(v),'The chosen first receiver change and current partner are reachable with exactly one receiver update.'),True

def avoid(m,z,label):
    # A finite fair avoidance witness can be repeated forever. The product
    # tracks a start h, current vertex i and two bits for X and Y attempts.
    p=Implications()
    states=[i for i in range(len(m)) if i!=z]
    for h in states:
        p.start((h,h,0))
        for i,k in product(states,range(4)):
            for a,j in enumerate(m[i]):
                if j!=z:p.add((h,i,k),(h,j,k|1<<a))
        p.add((h,h,3),'hit')
    return p.query(label,'Some closed walk avoids this vertex and includes attempts by both participants.')

def memory_checks():
    for i,r in enumerate(get('memory.json')['models']):
        for z in range(len(r['moves'])):
            yield avoid(r['moves'],z,'cell'+str(i)+'v'+str(z)),z in r['avoidable']

def incidence():
    # m_i counts private symbols in triangle i. d_j counts symbols used by j triangles.
    vs=['m'+str(i)for i in range(4)]+['d'+str(i)for i in range(1,5)]
    a=[cmp({v:1},'>=')for v in vs]+[cmp({m:1},'<=',1)for m in vs[:4]]
    a+=[cmp(dict.fromkeys(vs[4:],1),'==',8),cmp({v:i+1 for i,v in enumerate(vs[4:])},'==',12),
        cmp(dict(dict.fromkeys(vs[:4],1),d1=-1),'==')]
    for v,n in zip(vs,[1,1,1,1,4,4,0,0]):
        yield claim('star'+v,dict(variables=dict.fromkeys(vs,'int'),assumptions=a,target=cmp({v:1},'==',n)),
                    'Four triples using eight names, each with a shared pair, force this incidence count.'),True

def main():
    report={}
    for name,f in [('old',old_paths),('memory',memory_checks),('incidence',incidence)]:
        cases,expected=zip(*f());records=[]
        got=audit(list(cases),records)
        assert all((e['status']=='supported')==want and e['details']['assumptions']=='sat' for e,want in zip(got,expected,strict=True))
        save(name+'-checks.json',records)
        report[name]=dict(collections.Counter(e['status']for e in got))
        print(name,report[name],flush=True)
if __name__=='__main__':main()
