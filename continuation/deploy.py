"""Consume the new coordinates directly and compare them to an independent six-site execution."""
from audit import *
import hashlib,json,random,tempfile,subprocess,sys
from pathlib import Path

def detached():
    # New interpreter has only arithmetic and the live edge lists.
    here=Path(__file__).parent
    # Isolate the installed package and the arithmetic from all experiment files.
    import nietslov,shutil
    core="import sys; sys.path.insert(0,'.')\n"
    core+=(here/'number.py').read_text()+'\n'+(here/'codec.py').read_text().replace('from number import Field,prime','')
    R=random.Random(38491)
    G=get('networks.json')
    graph=next(g['edges']for g in G if g['id']==954)
    events=[graph]*4
    for _ in range(128):
        graph=flip(graph,R.choice(list(combinations(range(6),2))))
        events.extend([graph]*R.randrange(1,6))
    with tempfile.TemporaryDirectory()as work:
        # Give the isolated process only the engine and one edge list at a time.
        shutil.copytree(Path(nietslov.__file__).parent,Path(work)/'nietslov',
                        ignore=shutil.ignore_patterns('__pycache__'))
        with subprocess.Popen([sys.executable,'-I','-S','-c',core],cwd=work,env={},text=True,
                              stdin=subprocess.PIPE,stdout=subprocess.PIPE)as child:
            F=Field()
            X=F.zero();ranks=[]
            for g in events:
                child.stdin.write(json.dumps(g)+'\n');child.stdin.flush()
                state=json.loads(child.stdout.readline())
                X=F.step(g,X)
                assert read(F,state)==X
                ranks.append(len(state[0]))
            child.stdin.close()
            assert child.wait()==0
    return dict(steps=len(events),changes=128,counts=sorted(Counter(ranks).items()),ranks=ranks)

def scalar_step(edges,x,u):
    a,b,c=u;z=[0]*6
    for i,j in edges:
        z[i]+=x[j];z[j]+=x[i]
    return [(v+a-b*v-c*v*w)%prime for v,w in zip(x,z)]
def compile_live(edges,J,P):
    # Keep only sums that enter the live sites. No update for an omitted site survives.
    r=len(J)
    return [[sum(P[v][k]for v in range(6)if tuple(sorted((i,v)))in edges)%prime
             for k in range(r)]for i in J]
def reduced_step(M,z,u):
    a,b,c=u
    return [(v+a-b*v-c*v*sum(m*x for m,x in zip(w,z)))%prime for v,w in zip(z,M)]
def lift(P,z):return [sum(a*b for a,b in zip(w,z))%prime for w in P]
def audit_transfer():
    rng=random.Random(710936)
    F=Field()
    trace=hashlib.sha256();rows=Counter()
    for g in get('networks.json'):
        state=pack(F.zero())
        for _ in range(4):state=advance(F,state,g['edges'])
        for pair in combinations(range(6),2):
            edges=flip(g['edges'],pair)
            code=state
            for _ in range(3):code=advance(F,code,edges)
            J,P,_=code
            r=len(J)
            M=compile_live(edges,J,P)
            rows[r]+=1
            # One entirely new state drawn on the decoder, then new time-varying inputs.
            z=[rng.randrange(prime)for _ in range(r)]
            x=lift(P,z)
            for _ in range(32):
                u=[rng.randrange(prime)for _ in range(3)]
                z=reduced_step(M,z,u)
                x=scalar_step(edges,x,u)
                y=lift(P,z)
                assert x==y
                trace.update(b''.join(q.to_bytes(8,'big')for q in y))
    return dict(cases=sum(rows.values()),reduced=sum(v for i,v in rows.items()if i<6),sizes=sorted(rows.items()),
                steps=32,values=32*6*sum(rows.values()),sha256=trace.hexdigest())
if __name__=='__main__':
    data=dict(stream=detached(),transfer=audit_transfer())
    save('deployment.json',data)
    print(data['stream']['counts'],data['transfer'])
