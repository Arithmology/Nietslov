"""Implication with every site retained. Only the spacing of the test changes."""
from closed import dim,save
from certify import bit,parity,cmp,spec,perform
from itertools import product
def arms(i,j,d):
    return [(i,j),(i+d,j),(i-d,j),(i,j+d),(i,j-d)]
def separate(d):
    # A doubly periodic field satisfying every 2d-cross.
    def value(i,j):
        return int(i%(2*d)==0 and j%(2*d)==0 and (i//(2*d))%3!=2)
    def test(i,j,r):return sum(value(x,y) for x,y in arms(i,j,r))%2
    assert test(0,0,d)==1
    assert all(not test(i,j,2*d)for i,j in product(range(6*d),range(2*d)))
    return [''.join(str(value(i,j))for i in range(6*d))for j in range(2*d)]
def closed_torus(n,r):
    def row(i,j):
        out=0
        for x,y in arms(i,j,r):out^=1<<((x%n)+n*(y%n))
        return out
    return [row(i,j) for i in range(n)for j in range(n)]
def counterexamples():
    # Unknown field on a full 6 x 6 torus. No values are prescribed.
    for i,j in product(range(3),repeat=2):
        def var(x,y):return f'a{x%6}b{y%6}'
        vs=[var(x,y)for x,y in product(range(6),repeat=2)]
        A=[c for p in vs for c in bit(p)]
        for x,y in product(range(6),repeat=2):
            A.append(parity([var(u,v)for u,v in arms(x,y,2)],f's{x}c{y}'))
        selected=[var(u,v)for u,v in arms(i,j,1)]
        for odd in (1,3,5):
            k=f'v{i}{j}'
            A1=A+bit(k)+[cmp({p:1 for p in selected}|{k:6},'<=',6+odd),
                          cmp({p:1 for p in selected}|{k:-6},'>=',odd-6)]
            yield spec(f'reverse{i}_{j}_{odd}',A1,cmp({k:1},'=='),
                       'All the doubled equations exclude this odd sum on a unit cross.'),False
def main():
    periods=[]
    for n in (6,12,24,48):
        cases=[]
        for d in (1,2,4,8):
            if n%(6*d):continue
            R=closed_torus(n,d);S=closed_torus(n,2*d)
            k=dim(R);q=dim(S)
            assert k==dim(R+S) and k>q
            cases.append(dict(step=d,cells=n*n,small_bits=n*n-k,large_bits=n*n-q))
        periods.extend(cases)
    print(periods)
    save('implication.json',dict(tori=periods,fields=[dict(d=d,rows=separate(d))for d in (1,2,4,8,16,32)]))
    perform('reverse',counterexamples())
if __name__=='__main__':main()
