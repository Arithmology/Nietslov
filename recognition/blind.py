"""Lossless large-coefficient serialization for Milfoil's 64-character input limit.
Added after the first held-out attempt reported an oversized fraction. The supplied
response function, probe sequence and solver equations are unchanged."""
import machine
from evaluate import *

def wide(cases,records):
    r=[]
    for case in cases:
        c=json.loads(json.dumps(case))
        s=c['parameters']['z3'];asm=[]
        for i,row in enumerate(s['assumptions']):
            if all(len(str(v))<=64 for v in row['coefficients'].values()):
                asm.append(row)
                continue
            assert row['op']=='==' and row['rhs']==0
            values={k:Fraction(v) for k,v in row['coefficients'].items()}
            common=math.lcm(*(x.denominator for x in values.values()))
            ints={k:int(x*common) for k,x in values.items()}
            factor=math.gcd(*ints.values())
            ints={k:v//factor for k,v in ints.items()}
            radix=10**30;level=0
            while max(map(abs,ints.values()))>=radix**(level+1):level+=1
            prev=None
            for j in range(level,-1,-1):
                d={k:(1 if v>=0 else -1)*(abs(v)//(radix**j)%radix) for k,v in ints.items()}
                if prev:d[prev]=radix
                if j:
                    prev=f'partial{i}_{j}'
                    s['variables'][prev]='real'
                    d[prev]=-1
                asm.append(cmp({k:v for k,v in d.items() if v},'=='))
        s['assumptions']=asm;r.append(c)
    return check(r,records)
if __name__=='__main__':
    for line in (base/'frozen.sha256').read_text().splitlines():
        sha,name=line.split()
        assert hashlib.sha256((base/name).read_bytes()).hexdigest()==sha
    machine.check=wide
    out=suite(get('worlds.json'),'blind')
    print([(r['n'],r['r']) for r in out])
