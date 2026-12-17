"""The ordinary six-site computation. A field element is stored as d coefficients."""
from fractions import Fraction
prime=2**61-1

class Field:
    def __init__(self,d=7,c=3,p=prime):
        self.d,self.c,self.p=d,c,p
        self.generator=[0,1]+[0]*(d-2) if d>1 else [c]
        self.eighth=pow(8,-1,p) if p else Fraction(1,8)
    def norm(self,x):return x%self.p if self.p else x
    def product(self,a,b):
        d=self.d
        v=[0]*(2*d)
        for i,x in enumerate(a):
            for j,y in enumerate(b):v[i+j]+=x*y
        return [self.norm(v[i]+self.c*v[d+i])for i in range(d)]
    def step(self,edges,X,drive=None):
        # x_i <- x_i + (drive - x_i - x_i sum_{j~i} x_j)/8
        drive=self.generator if drive is None else drive
        sums=[[0]*self.d for _ in X]
        for a,b in edges:
            for k in range(self.d):
                sums[a][k]+=X[b][k]
                sums[b][k]+=X[a][k]
        return [[self.norm((7*a+b-c)*self.eighth)for a,b,c in zip(x,drive,self.product(x,y))]
                for x,y in zip(X,sums)]
    def zero(self,n=6):return [[0]*self.d for _ in range(n)]
