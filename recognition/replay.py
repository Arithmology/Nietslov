"""Reissue solver checks, audit assignments, compare all preserved evidence."""
from lib import *
import hashlib,sys,importlib.metadata as md,milfoil

def main():
    for path in ('clock.sha256','frozen.sha256'):
        for row in (base/path).read_text().splitlines():
            sha,name=row.split()
            assert hashlib.sha256((base/name).read_bytes()).hexdigest()==sha
    tally=collections.Counter();details={}
    batches={p.name:get(p.name) for p in sorted(base.glob('*-checks.json'))}
    for inp,out in [('checks','results'),('global-input','global-result')]:
        req=get('bags/'+inp+'.json');resp=get('bags/'+out+'.json')
        ev=[x['evidence'][0] for x in resp['result']['profiles']['mathematical_possibility']]
        batches['bags/'+inp+'.json']=[dict(request=req,evidence=ev)]
    for name,batch in batches.items():
        statuses=collections.Counter();matched=0
        for row in batch:
            req=row['request']
            response=run(req)
            assert response['ok']
            ev=[x['evidence'][0] for x in response['result']['profiles']['mathematical_possibility']]
            assert ev==row['evidence'],(name,len(ev),len(row['evidence']))
            for claim,e in zip(req['claims'],ev,strict=True):
                assert claim['id']==e['claim_id']
                assert e['status'] in {'supported','counterexample'}
                if e['status']=='counterexample':
                    z=claim['parameters']['z3']
                    vals={v:Fraction(x) for v,x in e['counterexample']['assignments'].items()}
                    def holds(t):
                        x=sum(Fraction(c)*vals.get(k,0) for k,c in t['coefficients'].items())
                        y=Fraction(t['rhs'])
                        return {'==':x==y,'!=':x!=y,'<=':x<=y,'>=':x>=y,'<':x<y,'>':x>y}[t['op']]
                    assert all(holds(t) for t in z['assumptions']) and not holds(z['target'])
                statuses[e['status']]+=1
            matched+=len(ev)
        details[name]=dict(matched=matched,requests=len(batch),statuses=statuses)
        tally.update(statuses)
        print(name,matched,statuses,flush=True)
    stats=dict(versions=dict(milfoil=milfoil.__version__,z3=md.version('z3-solver'),sympy=md.version('sympy'),python=sys.version.split()[0]),
        total=sum(tally.values()),requests=sum(d['requests'] for d in details.values()),statuses=tally,files=details)
    print(stats['total'],tally)
    save('replay.json',stats)
if __name__=='__main__':main()
