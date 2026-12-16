"""Both private exteriors, arbitrary depth. Only coordinates kept are those actually reached."""
from field import *
def grow(S,r):return {(x+i,y+j)for x,y in S for i,j in [(0,0)]+arms(r)}
def ancestry(k):
    s={(0,0)}
    for j in range(k):s=grow(s,bit(j))
    return grow(s,1)
def offspring(k):
    s={(0,0)}
    for j in range(k+1):s=grow(s,bit(j))
    return s
def diamond(r):return {(x,y)for x in range(-r,r+1)for y in range(-r+abs(x),r-abs(x)+1)}
def survey():
    data=[]
    for k in range(1,7):
        r=bit(k);V=coordinates(2*r)
        T=ancestry(k);F=offspring(k);D=diamond(2*r-1)
        assert T==diamond(r) and F<=D
        assert dim(rows(V,T))==4*r and dim(rows(V,F))==dim(rows(V,D))==4*(2*r-1)
        data.append(dict(depth=k,earlier_sites=len(T),earlier_rank=4*r,later_sites=len(F),later_rank=4*(2*r-1)))
    joint=[]
    for k,j in product(range(1,6),repeat=2):
        r=bit(k);h=grow({(0,0)},r)
        T=ancestry(k);F={(r*x,r*y)for x,y in offspring(j)}
        if r*(2*bit(j)-1)>256:continue
        V=coordinates(r*(2*bit(j)-1))
        assert T&F==h
        a,b,c=map(lambda M:dim(rows(V,M)),(T-h,F-h,(T|F)-h))
        assert (a,b,a+b-c)==(4*r,4*(2*bit(j)-1),4)
        joint.append(dict(earlier=k,later=j,rank_a=a,rank_b=b,rank_joint=c,shared=a+b-c))
    print(len(joint),data,flush=True)
    save('depth.json',dict(layers=data,intervals=joint))
if __name__=='__main__':survey()
