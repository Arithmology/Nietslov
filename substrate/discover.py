"""Search without a target relation. Each witness is an independent dependence among incoming currents."""
from lib import *
from nietslov import factor

def primitive(v):
    den=math.lcm(*(x.denominator for x in v))
    z=[int(x*den) for x in v];d=math.gcd(*z)
    if next(a for a in z if a)<0:d=-d
    return [a//d for a in z]
def scalar(v):
    return cmp({f'c{i}':int(x) for i,x in enumerate(v) if x},'==')

def find():
    records=[];groups={};summaries=collections.Counter()
    for g in graphs:
        a=links(g)
        rows=[scalar(row) for row in zip(*a)]
        basis=[];i=0
        while i<6:
            z=dict(variables={f'c{k}':'real' for k in range(6)},assumptions=rows+[scalar(w) for w in basis],
               target=cmp({f'c{i}':1},'=='))
            c=claim(f"g{g['id']}n{len(basis)}i{i}",z,'Every remaining dependence orthogonal to earlier witnesses has zero coefficient at this site.')
            e=check([c],records)[0]
            if e['status']=='supported':
                i+=1
                continue
            v=primitive([Fraction(e['counterexample']['assignments'].get(f'c{k}','0')) for k in range(6)])
            assert v[i] and all(sum(x*y for x,y in zip(v,row))==0 for row in list(zip(*a))+basis)
            basis.append(v)
        rank=len(factor(a)['ports'])
        assert len(basis)==len(factor(basis)['ports'])==6-rank
        nrows=len(set(map(tuple,a)))
        clusters=len(basis)-(6-nrows)
        unique=len(g['fixed'])==6
        summaries['types']+=1
        summaries['with_relation']+=int(bool(basis))
        summaries['with_duplicate_feeds']+=int(nrows<6)
        summaries['beyond_duplicates']+=int(clusters>0)
        summaries['all_feeds_distinct_with_relation']+=int(bool(basis) and nrows==6)
        summaries['rigid']+=int(unique)
        summaries['rigid_with_relation']+=int(unique and bool(basis))
        groups[g['id']]=dict(basis=basis,independent=len(basis),unique_feed_rows=nrows,rigid=unique)
    save('dependences.json',dict(counts=summaries,types=groups))
    save('dependences-checks.json',records)
    print(summaries,len(records),[(k,v['basis']) for k,v in groups.items() if v['rigid'] and v['basis']])
if __name__=='__main__':find()
