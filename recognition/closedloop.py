from evaluate import *
import subprocess,sys,tempfile
prime=2**61-1
def run_deployed(programs,route,steps):
    # A fresh isolated interpreter gets the artifact only. Its working directory is empty.
    with tempfile.TemporaryDirectory() as d:
        raw=json.dumps(dict(programs=programs,routing=route,steps=steps))
        args=[sys.executable,'-I','-S','-c',(base/'runtime.py').read_text()]
        result=subprocess.check_output(args,cwd=d,input=raw,text=True,env={})
    return json.loads(result)

def full(worlds,route,steps):
    # Same protocol with discovery disconnected. Compute all original updates.
    outputs=[0]*sum(len(w['b']) for w in worlds)
    sparse=[]
    for w in worlds:
        specs=[]
        for i,b in enumerate(w['b']):
            l=[(j,int(c)) for j,c in enumerate(w['L'][i]) if c]
            q=[(j,k,int(c)) for j,row in enumerate(w['Q'][i]) for k,c in enumerate(row) if c]
            specs.append((int(b),l,q))
        sparse.append(specs)
    log=[];digest=hashlib.sha256()
    for _ in range(steps):
        digest.update(b''.join(x.to_bytes(8,'big') for x in outputs))
        log.append(digest.hexdigest())
        u=[(outputs[i]+j)%prime for i,j in route]
        nxt=[];off=0
        for t,rows in enumerate(sparse):
            x=outputs[off:off+len(rows)];off+=len(rows)
            a,b,c=u[3*t:3*t+3]
            for i,(bias,linear,quad) in enumerate(rows):
                y=x[i]+a*bias+b*sum(v*x[j] for j,v in linear)+c*sum(v*x[j]*x[k] for j,k,v in quad)
                nxt.append(y%prime)
        outputs=nxt
    return log

def proof(w,code):
    # Independent coefficient-level check, with no simulator queries or interpolation.
    # Check every constant, linear coefficient and symmetrized quadratic cross term.
    P=array(code['map']);G=list(map(array,code['fields']))
    n,r=P.shape;assert P[code['ports'],:]==sp.eye(r)
    arrays=[sp.Matrix(w['b']),sp.Matrix(w['L'])*P]
    terms_=[P.T*sp.Matrix(M)*P for M in w['Q']]
    quad=sp.Matrix([[a[i,j]+(a[j,i] if i!=j else 0) for i,j in itertools.combinations_with_replacement(range(r),2)] for a in terms_])
    arrays.append(quad)
    checked=0;direct=0
    for A,F,offset in zip(arrays,G,[0,1,r+1]):
        rhs=sp.zeros(n,len(terms(r)))
        rhs[:,offset:offset+A.cols]=A
        assert rhs==P*F
        checked+=n*F.cols
    for M in w['Q']:
        for i,j in itertools.combinations_with_replacement(range(n),2):
            direct+=int(M[i][j]+(M[j][i] if i!=j else 0)!=0)
    direct+=sum(int(x!=0) for x in sp.Matrix(w['L']))+sum(int(x!=0) for x in w['b'])
    reduced=sum(int(v!=0) for F in G for v in F)
    reconstruction=sum(int(v!=0) for i in range(n) if i not in code['ports'] for v in P.row(i))
    return dict(identities=checked,full_terms=direct,reduced_terms=reduced,extra_decoder_terms=reconstruction)

def main():
    worlds=[net(links(g)) for g in graphs]+get('worlds.json')
    learned=get('connected-machines.json')+get('blind-machines.json')
    gold=get('labels.json')['worlds']
    assert [o['r'] for o in learned[len(graphs):]]==[o['invariant_linear_rank'] for o in gold]
    programs=[r['code'] for r in learned]
    metrics=[proof(w,c) for w,c in zip(worlds,programs,strict=True)]
    ns=sum(o['n'] for o in learned);rs=sum(o['r'] for o in learned)
    rng=random.Random(274337)
    steps=512
    route=[[rng.randrange(ns),rng.randrange(1,prime)] for i in range(3*len(worlds))]
    truth=full(worlds,route,steps)
    calc=run_deployed(programs,route,steps)
    assert calc['digest']==truth and calc['coordinates']==rs
    # Change just one deployed coefficient feeding a replica of the hidden average.
    tampered=json.loads(json.dumps(programs))
    ix=next(i for i,g in enumerate(graphs) if g['id']==954)
    tampered[ix]['map'][4][0]='1/3'
    wrong=run_deployed(tampered,route,steps)
    bad=next(k for k,(a,b) in enumerate(zip(wrong['digest'],truth)) if a!=b)
    stats=dict(worlds=len(worlds),rounds=steps,readings=ns*steps,full_updates=ns*steps,
        reduced_updates=rs*steps,full=ns,reduced=rs,first_damaged_mismatch=bad,
        before_discovery_calls=sum(s['evidence']['probes'] for s in learned),
        evidence={k:sum(m[k] for m in metrics) for k in metrics[0]},
        more_terms=sum(m['reduced_terms']+m['extra_decoder_terms']>m['full_terms'] for m in metrics),
        anchor=metrics[ix],root_digest=truth[-1])
    print(stats)
    save('deployment.json',dict(stats=stats,field=prime,routing=route,per_model=metrics,
          per_step=truth,damaged_first=wrong['digest'][bad]))
if __name__=='__main__':main()
