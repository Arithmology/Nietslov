"""Follow-up to the unexpected second boundary. All site names and symbol names are shuffled."""
from boundary import *
import hashlib

def make(n):
    rng=random.Random(85581+n)
    labels=[[f'x{j:x}' for j in rng.sample(range(2**30),n)] for i in range(4)]
    perm=rng.sample(range(4),4)
    def code(t):return tuple(labels[i][t[i]] for i in perm)
    return {code((a,b,r,s)):code(((a+r)%n,(b+s)%n,(r+1+int(a==b==0))%n,s))
           for a,b,r,s in itertools.product(range(n),repeat=4)},perm

def compile_cut(table,S,part):
    # No hidden labels here. Retain all other sites. Check every transition.
    R=[i for i in range(4) if i not in S]
    def pack(x):return part[tuple(x[i] for i in S)],tuple(x[i] for i in R)
    reduced={}
    for x,y in table.items():
        key=pack(x);result=pack(y)
        assert reduced.setdefault(key,result)==result
    ids=sorted(set(part.values())); settings=sorted(set(w for _,w in reduced))
    # Do the class updates depend on the outside? If not, extract the intrinsic transition.
    successors=[{reduced[q,w][0] for w in settings} for q in ids]
    if any(len(s)!=1 for s in successors):return dict(independent=False)
    succ=[next(iter(s)) for s in successors]
    if sorted(succ)!=ids:return dict(independent=True,permutation=False)
    cycles=[];left=set(ids)
    while left:
        u=min(left);chain=[]
        while u in left:
            left.remove(u);chain.append(u);u=succ[u]
        assert u==chain[0]
        cycles.append(chain)
    return dict(independent=True,permutation=True,cycles=cycles,successors=succ,
        settings=settings,external=[[reduced[q,w][1] for w in settings] for q in ids])

def diagnostic(prog,tag,records):
    """Can one constant outside intervention separate all discovered classes?
    Milfoil supplies a physical setting for the diagnostic, if any."""
    nxt=prog['successors'];external=prog['external']
    q=len(nxt)
    paths=[list(range(q))]
    tests=[]
    for k in range(1,q+1):
        outcomes=[]
        for j in range(len(prog['settings'])):
            signals=[tuple(external[phase[i]][j] for phase in paths) for i in range(q)]
            outcomes.append(len(set(signals)))
        tests.append(outcomes)
        paths.append([nxt[i] for i in paths[-1]])
        if max(outcomes)==q:break
    assert max(tests[-1])==q
    # The compressed machine's symbol names are arbitrary. A full history is the key.
    d={f'a{j}':'int' for j in range(len(tests[-1]))}
    base_asm=[cmp({v:1},'>=') for v in d]+[cmp(dict.fromkeys(d,1),'==',1)]
    for depth in sorted(set([max(1,k-1),k])):
        z=dict(variables=d,assumptions=base_asm,
            target=cmp(dict(zip(d,tests[depth-1])),'<',q))
        ev=check([claim(f'constant{tag}d{depth}',z,'Every single constant intervention leaves two or more retained states indistinguishable by this horizon.')],records)[0]
        if depth<k:assert ev['status']=='supported'
        else:
            assert ev['status']=='counterexample'
            j=next(int(a[1:]) for a,v in ev['counterexample']['assignments'].items() if int(v))
            assert tests[-1][j]==q
    return dict(horizon=k,maximums=list(map(max,tests)),index=j,setting=prog['settings'][j])

def main():
    for ln in (base/'clock.sha256').read_text().splitlines():
        sha,name=ln.split()
        assert hashlib.sha256((base/name).read_bytes()).hexdigest()==sha
    report=[];records=[];programs={}
    for n in [7]+get('forecast.json')['sizes']:
        table,perm=make(n)
        rows,cuts=scan(table)
        # Generate the executable replacement for every nontrivial minimal cut.
        found=[(S,p,compile_cut(table,S,p)) for S,p in cuts]
        expected=[1]+[i for i in range(1,n+1) if n%i==0]
        description=[]
        for S,part,prog in found:
            raw=sorted(perm[i] for i in S)
            cycle_lengths=sorted(map(len,prog.get('cycles',[])))
            out=dict(sites=raw,classes=len(set(part.values())),cycles=cycle_lengths)
            if raw==[1,3]:
                out['matched']=cycle_lengths==expected
                if cycle_lengths:
                    out['probe']=diagnostic(prog,n,records)
                    programs[n]=dict(site_ids=S,program=prog,codebook=[[list(k),v] for k,v in sorted(part.items())])
            description.append(out)
        row=dict(n=n,expected=expected,classes=sum(expected),actual=description,
                 matched=any(item.get('matched') for item in description))
        print(n,row['matched'],[(o['sites'],o['cycles'],o.get('probe',{}).get('horizon')) for o in description],flush=True)
        report.append(row)
    save('clock-results.json',report);save('clock-programs.json',programs);save('clock-checks.json',records)
if __name__=='__main__':main()
