"""Find the interface from the unlabeled exterior possibilities only."""
from field import *
from random import Random
from functools import reduce
from operator import xor,or_
def geometry():
    p=arms(1)+ring(1)
    h=[(0,0)]+arms(2)
    f=arms(4)+arms(6)+[(2*x+u,2*y+v)for x,y in arms(2) for u,v in arms(2) if x*u+y*v==0]
    return p,h,f

def span(V):
    basis={}
    for v in V:
        while v:
            k=v.bit_length()-1
            if k not in basis:basis[k]=v;break
            v^=basis[k]
    return basis
def checks(history,n):
    # All parity equations on an affine set of exterior assignments.
    first=history[0]
    basis=span(v^first for v in history)
    orth={0}
    for i in range(n):
        if i in basis:continue
        v=bit(i)
        for k,r in sorted(basis.items()):
            if (v&r).bit_count()%2:v|=bit(k)
        orth.update([x^v for x in orth])
    assert len(orth)==1<<(n-len(basis))
    return {q:(q&first).bit_count()%2 for q in orth if q}

def decode(words,n):
    laws=checks(words,n)
    # Reveal constraints in order of size. Group positions by the
    # smallest constraint in which they participate.
    seen=0;levels=[]
    for size in sorted({q.bit_count()for q in laws}):
        rows1=sorted(q for q in laws if q.bit_count()==size)
        touched=reduce(or_,rows1)
        if touched&~seen:levels.append((size,touched&~seen))
        seen|=touched
        if seen.bit_count()==n:break
    end,late=levels[-1]
    early=seen^late
    bridges=[q for q in laws if q.bit_count()==end and q&early and q&late]
    signs=sorted({q&late for q in bridges})
    frequencies=collections.Counter(q&late for q in bridges)
    # No quadrant or word names. Equal neighborhoods in the compatibility
    # graph are the operational states of the interface.
    neighbors=collections.defaultdict(set)
    for w in words:neighbors[w&late].add(w&early)
    components=collections.defaultdict(set)
    for x,ys in neighbors.items():components[frozenset(ys)].add(x)
    assert sum(map(len,components))==len(set().union(*components))
    assert sum(len(y)*len(x)for y,x in components.items())==len(words)
    assert all(len({tuple((x&k).bit_count()%2 for k in signs)for x in xs})==1 for xs in components.values())
    assert len({tuple((next(iter(xs))&k).bit_count()%2 for k in signs)for xs in components.values()})==len(components)
    return dict(levels=levels,laws=laws,late=late,early=early,bridges=bridges,signs=signs,
                frequencies=frequencies,components=components)
def origin():
    V=coordinates(8);p,h,f=geometry()
    records=sorted(image(rows(V,p+f+h)))
    assert len(records)==65536
    mask=(1<<24)-1
    truth={k&mask:k>>24 for k in records}
    assert len(truth)==len(records)
    return truth
def trial(truth,seed):
    rng=Random(seed);permutation=list(range(24))
    if seed:rng.shuffle(permutation)
    flip=rng.randrange(1<<24)if seed else 0
    LUT=[[sum(bit(permutation[8*b+i])for i in range(8)if k>>i&1)for k in range(256)]for b in range(3)]
    def rename(k):return LUT[0][k&255]|LUT[1][k>>8&255]|LUT[2][k>>16&255]
    def undo(k):return sum(bit(i)for i,j in enumerate(permutation)if k>>j&1)
    blind={rename(x)^flip:y for x,y in truth.items()}
    words=list(blind);rng.shuffle(words)
    r=decode(words,24)
    assert undo(r['late'])==255
    assert {undo(k) for k,v in r['frequencies'].items()if v==1}=={15}
    assert {undo(k) for k,v in r['frequencies'].items()if v==2}=={bit(i)|bit(4+i)|bit(4+(i-1)%4)for i in range(4)}
    labels={}
    for ys,xs in r['components'].items():
        h,={blind[x|y]for x in xs for y in ys}
        assert h not in labels
        labels[h]=dict(near=len(xs),far=len(ys))
        assert len(xs)==16 and len(ys)==256
    assert len(labels)==16
    return dict(seed=seed,groups=len(labels),levels=[(t,k.bit_count())for t,k in r['levels']],
                sizes=sorted(r['frequencies'].values()),cases=len(blind)),r

def main():
    truth=origin()
    summary,r=trial(truth,0)
    print(summary,flush=True)
    tests=[summary]
    for k in range(1,17):
        more,_=trial(truth,619300+k);tests.append(more)
    law=lambda v:[i for i in range(24)if v>>i&1]
    weights=collections.Counter(v.bit_count()for v in r['laws'])
    # Assigning each word a semantic label happens only here.
    sample=[]
    for ys,xs in r['components'].items():
        p=sorted(xs);f=sorted(x>>8 for x in ys)
        h=truth[p[0]|(f[0]<<8)]
        sample.append(dict(key=word(project(h,5)),p=p,f=f))
    spectrum=[]
    for t in (5,6,7,8):
        v=[x for x in r['laws']if x.bit_count()<=t]
        spectrum.append(dict(size=t,relations=len(v),rank=dim(v),possible=1<<(24-dim(v))))
    print(spectrum,flush=True)
    save('empty.json',dict(tests=tests,groups=sorted(sample,key=lambda x:x['key']),weights=dict(sorted(weights.items())),
            shortest=[law(v)for v in sorted(r['laws'])if v.bit_count()<=8],census=spectrum))
if __name__=='__main__':main()
