"""Rigorous bounds on how much the full six-bit state remembers."""
import numpy as np
from rings import *
from fractions import Fraction as R
# Nonnegative truncations give entrywise lower bounds. The row mass missing
# from one is the entire uncertainty budget, including accumulated roundoff.
scale=10**36
def enclosure(row):
    missing=scale-sum(row)
    assert 0<=missing<10**13
    mass=row[21]+row[42]
    return missing,[str(R(z,scale)) for z in (mass,mass+missing)]
def measure(k):
    F=table(6,k)
    M=np.array([[999**(6-(y^z).bit_count())*(scale//10**18) for z in range(64)] for y in F],dtype=object)
    assert all(sum(r)==scale for r in M)
    times=[1,10,100,1000,10000,100000,1000000,10000000]
    powers=[M]
    for _ in range(max(times).bit_length()-1):
        m=powers[-1]
        powers.append((m@m)//scale)
    results=[]
    for t in times:
        a=np.zeros((2,64),dtype=object)
        a[0,21]=a[1,42]=scale
        for j,m in enumerate(powers):
            if (t>>j)&1:a=(a@m)//scale
        u,v=a
        du,band=enclosure(u)
        dv,other=enclosure(v)
        assert band==other
        variation=sum(abs(i-j) for i,j in zip(u,v))
        bounds=[str(R(z,2*scale)) for z in (max(0,variation-du-dv),min(2*scale,variation+du+dv))]
        results.append(dict(ticks=t,mass=band,tv=bounds))
        print(k,t,*([float(R(x)) for x in band+bounds]))
    return results
if __name__=='__main__':
    save('phase.json',{k:measure(k) for k in (50,51)})
