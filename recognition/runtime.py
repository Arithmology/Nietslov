"""Standalone reduced engine. Input comprises generated local rules, wiring and reset values.
The connection list is an unlabelled stress test. It is generated after synthesis."""
import sys,json,hashlib,itertools
from fractions import Fraction
prime=2**61-1

def cast(s):
    v=Fraction(s)
    return (v.numerator*pow(v.denominator,-1,prime))%prime

def decode(programs):
    compiled=[]
    for p in programs:
        r=len(p['ports'])
        names=[()]+[(i,) for i in range(r)]+list(itertools.combinations_with_replacement(range(r),2))
        w=[[(j,cast(x)) for j,x in enumerate(row) if cast(x)] for row in p['map']]
        fields=[[[ (names[j],cast(x)) for j,x in enumerate(row) if cast(x)] for row in M] for M in p['fields']]
        compiled.append((fields,w))
    return compiled

def execute(job):
    programs=job['programs']
    compiled=decode(programs)
    states=[[cast(s) for s in p['start']] for p in programs]
    log=[];digest=hashlib.sha256()
    for _ in range(job['steps']):
        out=[sum(v*z[j] for j,v in row)%prime for z,(_,decoder) in zip(states,compiled) for row in decoder]
        digest.update(b''.join(x.to_bytes(8,'big') for x in out))
        log.append(digest.hexdigest())
        inp=[(out[j]+bias)%prime for j,bias in job['routing']]
        updated=[]
        for i,(z,(fields,w)) in enumerate(zip(states,compiled)):
            values=z.copy()
            for u,field in zip(inp[3*i:3*i+3],fields):
                for a,row in enumerate(field):
                    contribution=0
                    for term,v in row:
                        for j in term:v*=z[j]
                        contribution+=v
                    values[a]+=u*contribution
            updated.append([x%prime for x in values])
        states=updated
    return dict(digest=log,coordinates=sum(map(len,states)))
if __name__=='__main__':print(json.dumps(execute(json.load(sys.stdin))))
