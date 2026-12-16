"""Remove matched coefficients. Ask which identities can be forced by connectivity alone."""
from lib import *
from discover import primitive
import sympy as sp

def search():
    # Coefficients within each network are positive and pairwise distinct, including
    # every direction of each wire. The idealized law is dx_i/dt = alpha_i - beta_i*x_i
    # - x_i sum_j w_ij*x_j. No common wire weight, source or decay rate is needed.
    primes=list(sp.primerange(101,550))
    alpha=primes[:6]; beta=primes[6:12]
    table={};cases=[];metadata=[];stats=collections.Counter()
    for g in graphs:
        edges=g['edges'];n=len(edges);id=g['id']
        direct=[[primes[12+2*h],primes[13+2*h]] for h in range(n)]
        assert len(set(alpha+beta+sum(direct,[])))==12+2*n
        row={}
        for name,weights in [('shared',[[v,v] for v,w in direct]),('distinct',direct)]:
            # Search in the full signed coefficient space. For connected graphs,
            # a nonzero solution cannot have c0=0, since zeros propagate.
            specs=[cmp({f'c{i}':a,f'c{j}':b},'==') for (i,j),(a,b) in zip(edges,weights)]
            z=dict(variables={f'c{i}':'real' for i in range(6)},assumptions=specs,target=cmp({'c0':1},'=='))
            cases.append(claim(name+str(id),z,'No nonzero linear combination eliminates every pair interaction on this connected graph.'))
            metadata.append((id,name,edges,weights))
        table[id]=dict(edges=edges,weights=direct)
    records=[];states=audit(cases,records)
    for (id,name,edges,weights),ev in zip(metadata,states):
        m=sp.zeros(len(edges),6)
        for k,((i,j),(a,b)) in enumerate(zip(edges,weights)):m[k,i]=a;m[k,j]=b
        found=ev['status']=='counterexample'
        assert (6-m.rank())==int(found)
        if name=='distinct':assert found==(len(edges)==5)
        if not found:continue
        c=primitive([Fraction(ev['counterexample']['assignments'][f'c{i}']) for i in range(6)])
        assert all(c) and m*sp.Matrix(c)==sp.zeros(len(edges),1)
        table[id][name]=c
        stats[name]+=1
    save('distinct-checks.json',records)
    save('distinct.json',dict(alpha=alpha,beta=beta,counts=stats,types=table))
    print(stats,[(i,v['distinct']) for i,v in table.items() if 'distinct' in v])
if __name__=='__main__':search()
