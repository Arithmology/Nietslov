"""Exact equilibrium mass of a sufficient condition for the response graph."""
from local_count import catalogue,distribution,perm,Q,save
def main():
    graph=catalogue(6)
    report=[]
    for k in (2,3,4,8,16,32,64,128,256,512,1024,4096):
        q=k**5;m=k**2
        # Three spare links make a matching, so they can reuse a type
        # among themselves without introducing new responses.
        mass=Q(480*perm(q,4)*(2*(q-4))**3,m**6)
        prob=mass/distribution(graph,q,m*m)
        report.append(dict(k=k,q=q,m=m,exact=str(prob),lower=float(prob)))
        print(k,q,m,float(prob),flush=True)
    save('scaling.json',report)
if __name__=='__main__':main()
