"""Stationary probabilities under closed and continuously occupied conditions."""
from lib import *
import subprocess,tempfile
from math import perm,comb
from fractions import Fraction as Q

def counts(data,q):
    # For q kinds, every partition into k nonempty kinds receives (q)_k names.
    n=data['n']
    kmax=max(k for m,k,a in data['closed'])
    z=sum(a*perm(q,k)for m,k,a in data['closed'])
    o=sum(a*perm(q-1,k)for m,k,a in data['open'])
    g=sum(a*perm(q,k)for m,k,a in data['closed']if k==kmax)
    return z,o,g
def report(data,q):
    n=data['n'];z,o,g=counts(data,q);d=z+(n-1)*o
    present=Q(g,d)*(Q(2*q-4,q) if n==6 else 1)
    # Null 1 draws each link independently and uniformly from its 1+2q possible states.
    # Null 2 fixes total nonempty activity per link as q grows.
    z_scaled=sum(Q(a*perm(q,k),q**m)for m,k,a in data['closed'])
    g_scaled=Q(g,q**(12 if n==6 else 21))
    return dict(q=q,balanced=z,open_per_pair_type=o,maximal=g,
                conditional=g/z,neutral=z/d,intact=float(present),exact=str(present),
                free=g/(1+2*q)**comb(n,2),rescaled=float(g_scaled/z_scaled))
def main():
    report_all=[]
    with tempfile.TemporaryDirectory()as work:
        binary=work+'/count'
        subprocess.run(['c++','-std=c++17','-O3',str(base/'count.cpp'),'-o',binary],check=True)
        for n in range(3,8):
            data=dict(n=n,closed=[],open=[])
            for row in subprocess.check_output([binary,str(n)],text=True).splitlines():
                label,*rest=row.split()
                data[label].append([int(k)for k in rest])
            if n>5:
                data['probabilities']=[report(data,q)for q in (4,7,8,16,32,64,100,128,256,512,1024,4096)]
                for cut in (50,90,99):
                    for q in range(4,100000):
                        z,o,g=counts(data,q)
                        if g*100>=z*cut:break
                    assert g*100>=z*cut
                    data['closed'+str(cut)]=q
                print(n,[data['closed'+str(c)]for c in (50,90,99)],report(data,256))
            report_all.append(data)
    save('counts.json',report_all)
if __name__=='__main__':main()
