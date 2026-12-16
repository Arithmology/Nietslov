"""A finite mechanical test of what counts as an interchangeable part.
The solver only receives anonymous port alphabets and counterfactual responses.
It does not receive a target output, partition, field arithmetic, named 'source'
or 'receiver', or description of which contact is wired."""
from lib import *
import random

def fit(alph,step):
    decisions=[]
    for port in range(len(alph)):
        A=alph[port]
        contexts=list(itertools.product(*(a for i,a in enumerate(alph) if i!=port)))
        def response(x,c):
            nexts=step(c[:port]+(x,)+c[port:])
            return nexts[port],nexts[:port]+nexts[port+1:]
        table=[[response(x,c) for c in contexts] for x in A]
        lookup={s:i for i,s in enumerate(A)}
        partition=[0]*len(A)
        trail=[partition]
        while True:
            d={}
            keys=[(partition[i],tuple((other,partition[lookup[new]]) for new,other in row)) for i,row in enumerate(table)]
            refined=[d.setdefault(k,len(d)) for k in keys]
            if refined==partition:break
            partition=refined
            trail.append(refined)
        # Verify the retained relation on every intervention. For excluded pairs
        # supply just one edge of a potentially multi-step distinction to Milfoil.
        reasons=[]
        for i,j in itertools.combinations(range(len(A)),2):
            if partition[i]==partition[j]:
                assert all(a==b and partition[lookup[x]]==partition[lookup[y]]
                           for (x,a),(y,b) in zip(table[i],table[j]))
                continue
            k=next(t for t,L in enumerate(trail) if L[i]!=L[j])
            prev=trail[k-1]
            for u,((x,a),(y,b)) in enumerate(zip(table[i],table[j])):
                if a!=b or prev[lookup[x]]!=prev[lookup[y]]:
                    pair=sorted([lookup[x],lookup[y]]) if a==b else None
                    reasons.append([i,j,u,pair])
                    break
            else:raise AssertionError
        decisions.append(dict(port=port,rounds=[len(set(t)) for t in trail],
                              labels=dict(zip(A,partition)),reasons=reasons))
    return decisions

def certify(decision,tag,receipts):
    # A purported alternative equivalence may include a pair only if the other
    # part responds identically and its pair of successors can still be merged.
    def key(i,j):return f'p{i}_{j}'
    vars={key(i,j):'int' for i,j,u,p in decision['reasons']}
    if not vars:return
    asm=[]
    for i,j,which,p in decision['reasons']:
        v=key(i,j)
        asm.append(cmp({v:1},'>='))
        if p is None:asm.append(cmp({v:1},'=='))
        else:
            assert key(*p) in vars
            asm.append(cmp({v:1,key(*p):-1},'<='))
    z=dict(variables=vars,assumptions=asm,target=cmp(dict.fromkeys(vars,1),'=='))
    case=claim(tag,z,'No pair excluded by the recovered partition can be safely merged under these response constraints.')
    e=check([case],receipts)[0]
    assert e['status']=='supported'

def compress(alph,step,found):
    def quotient(x):return tuple(row['labels'][u] for row,u in zip(found,x))
    program={}
    for state in itertools.product(*alph):
        k=quotient(state);out=quotient(step(state))
        assert program.setdefault(k,out)==out
    return program,quotient

# Only this fixture and the after-the-fact audit know what a token encodes.
def fixture(which,seed=1493):
    rng=random.Random(seed)
    elements=list(itertools.product(range(7),repeat=2))
    names=[dict(zip(elements,[f't{x:06x}' for x in rng.sample(range(1<<24),len(elements))])) for _ in range(2)]
    inverse=[{v:k for k,v in m.items()} for m in names]
    def pack(a,b,r,s):return names[0][a,b],names[1][r,s]
    def step(state):
        a,b=inverse[0][state[0]];r,s=inverse[1][state[1]]
        choices=[False,(a+b)%7==0,(a-b)%7==0,(a,b)==(0,0)]
        return pack((a+r)%7,(b+s)%7,(r+1+int(choices[which]))%7,s)
    return [sorted(d.values()) for d in names],step,pack,inverse

def diagnose(worlds):
    # Every port and setting is eligible. Find a smallest set of tests that
    # distinguishes all installed devices. Cover all pairs using actual responses.
    alph=worlds[0][0]; masks={}
    for x in itertools.product(*alph):
        outputs=[w[1](x) for w in worlds]
        diff=tuple(k for k,(i,j) in enumerate(itertools.combinations(range(len(worlds)),2)) if outputs[i]!=outputs[j])
        if diff:masks.setdefault(diff,x)
    var={f't{i}':'int' for i in range(len(masks))}
    asm=[cmp({v:1},'>=') for v in var]
    for k in range(math.comb(len(worlds),2)):
        asm.append(cmp({f't{i}':1 for i,m in enumerate(masks) if k in m},'>=',1))
    records=[]
    for size in range(1,len(masks)+2):
        z=dict(variables=var,assumptions=asm,target=cmp(dict.fromkeys(var,1),'>=',size))
        ev=check([claim('identify'+str(size),z,f'All distinguishing sets need at least {size} interventions.')],records)[0]
        if ev['status']=='counterexample':
            tests=[list(masks.values())[int(v[1:])] for v,x in ev['counterexample']['assignments'].items() if int(x)]
            fingerprints=[tuple(w[1](t) for t in tests) for w in worlds]
            assert len(set(fingerprints))==len(worlds) and len(tests)==size-1
            save('identify-checks.json',records)
            return dict(tests=tests,signatures=fingerprints,available=len(masks))
    raise AssertionError

def main():
    records=[];res=[];summary=[]
    worlds=[fixture(i) for i in range(4)]
    for k,(alph,step,pack,inv) in enumerate(worlds):
        found=fit(alph,step)
        for dec in found:certify(dec,'fixture'+str(k)+'port'+str(dec['port']),records)
        program,project=compress(alph,step,found)
        # Disconnect the old component. Keep the receiver's exact state.
        assert len(set(found[1]['labels'].values()))==len(alph[1])
        back={v:k for k,v in found[1]['labels'].items()}
        assert all(back[program[project(x)][1]]==step(x)[1] for x in itertools.product(*alph))
        # Also validate every ordered pair of interventions, including forcing a
        # new receiving state between ticks.
        verified=0
        for x in itertools.product(*alph):
            y=step(x);z=program[project(x)]
            for external in alph[1]:
                got=program[z[0],found[1]['labels'][external]][1]
                assert back[got]==step((y[0],external))[1]
                verified+=1
        stats=dict(rounds=[dec['rounds'] for dec in found],rows=len(program),two_step_cases=verified)
        print(k,stats,flush=True)
        summary.append(stats)
        res.append(dict(decisions=found,replacement=[[list(i),list(j)] for i,j in program.items()]))
    # All three connected machines agree at every passive state with b=s=0 and stay there.
    for a,r in itertools.product(range(7),repeat=2):
        x=worlds[0][2](a,0,r,0)
        assert len(set(w[1](x) for w in worlds[1:]))==1
    # Wiring switch after loss of the original. Count ambiguities across the old names.
    losses={}
    for i,j in itertools.permutations(range(4),2):
        a,b=[res[k]['decisions'][0]['labels'] for k in (i,j)]
        sizes=[len({b[u] for u in a if a[u]==name}) for name in set(a.values())]
        losses[f'{i}to{j}']=sizes
    d=diagnose(worlds)
    print('diagnostic probes',len(d['tests']),'switch',losses['1to2'])
    save('contexts.json',dict(summary=summary,diagnosis=d,ambiguities=losses))
    save('contexts-checks.json',records)
    save('wiring.json',res)
if __name__=='__main__':main()
