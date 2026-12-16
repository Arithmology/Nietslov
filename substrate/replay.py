"""Reissue all standalone checks and require every evidence record to match."""
from lib import *
import importlib.metadata as md,sys,milfoil,hashlib
def main():
    files={};tally=collections.Counter()
    for path in ['bare/milfoil.json','bare/order.json',*sorted(p.name for p in base.glob('*-checks.json'))]:
        r=get(path)
        if isinstance(r,dict):r=[r]
        n=0
        for row in r:
            req=row['request']
            e=check(req['claims'],[])
            assert e==row['evidence'],(path,n)
            for x in e:tally[(x['solver'],x['status'])]+=1
            n+=len(e)
        files[path]=dict(identical=n,requests=len(r),sha256=hashlib.sha256((base/path).read_bytes()).hexdigest())
        print(path,n,flush=True)
    total=sum(tally.values())
    versions={k:md.version(k) for k in ('z3-solver','scipy','sympy','numpy')}
    versions.update(milfoil=milfoil.__version__,python=sys.version.split()[0])
    report=dict(total=total,requests=sum(x['requests'] for x in files.values()),
        tally={f'{a} {b}':v for (a,b),v in tally.items()},files=files,versions=versions)
    save('replay.json',report)
    print(total,tally,versions)
if __name__=='__main__':main()
