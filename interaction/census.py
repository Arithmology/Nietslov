"""Enumerate additive orbits with no prescribed interaction pattern. Cross-check
the equally spaced subset by a separate path enumeration on a fixed scale."""
from lib import get,save,base
from itertools import product, permutations, combinations
import math,collections,subprocess,tempfile
import sympy as sp
from nietslov import nullspace

def expand(H):return H+[p[::-1]for p in H]
def canonical(H):
    C=expand(H)
    def normalize(row):
        m={}
        return tuple(m.setdefault(a,len(m))for p in row for a in p)
    return min(normalize((C+C)[i:i+len(H)])for i in range(len(C)))
def code(H):return ''.join(map(str,canonical(H)))
def patterns(C):
    R=C*2
    for i,j in combinations(range(len(C)),2):
        if R[i][0]!=R[j][0]:continue
        if R[i+1][0]!=R[j+1][0] or R[i+1][1]!=R[i][1]or R[j+1][1]!=R[j][1]:continue
        if R[i+2][0]!=R[j+2][0] or R[i+3][0]==R[j+3][0]:continue
        yield [i,j,len({t for m in [i,j] for p in R[m:m+3]for t in p})]
def equations(C):
    n=max(max(p)for p in C)+1;D=[]
    for j,(x,y) in enumerate(C):
        a=C[(j+1)%len(C)][0]
        v=[0]*(2*n);v[a]+=1;v[x]-=1;v[n+y]-=1;D.append(v)
    return sp.Matrix(D)
def normalize(h,g):
    h=list(h);g=list(g)
    if h[1]<h[0]:h=[-a for a in h];g=[-a for a in g]
    return [int(a-min(h)) for a in h],list(map(int,g))
def inspect(H):
    C=expand(H);n=max(max(p)for p in C)+1
    N=list(map(sp.Matrix,nullspace(equations(C).tolist())['basis']))
    assert len({tuple(v[i]for v in N)for i in range(n)})==n
    h=g=None
    if len(N)==2:
        u=next(v for v in N if any(v[n:]))
        digits=[int(a*math.lcm(*(v.q for v in u)))for a in u]
        h,g=normalize(digits[:n],digits[n:])
    return dict(word=code(H),half=H,dimension=len(N)-1,h=h,g=g,tests=list(patterns(C)))

def equal_scale(n,k):
    # A separate, much smaller search restricted to a unit grid. Assign the
    # displacement of each partner state at its first appearance and reuse it.
    seen=set();S=range(n);values=[None]*n;path=[]
    def dfs(x,y):
        if len(path)==k:
            if (x,y)==start[::-1] and None not in values:yield list(path),list(values)
            return
        if x==y:return
        key=min(x,y),max(x,y)
        if key in seen or key<start:return
        seen.add(key);path.append((x,y))
        oldx,oldy=values[x],values[y]
        for nx in S if oldy is None else [x+oldy]:
            if not 0<=nx<n:continue
            values[y]=nx-x
            for ny in S if oldx is None else [y+oldx]:
                if not 0<=ny<n:continue
                values[x]=ny-y
                yield from dfs(nx,ny)
        values[x]=oldx;values[y]=oldy
        seen.remove(key);path.pop()
    for start in combinations(S,2):yield from dfs(*start)

def main():
    report=[];terminal={};unique=[]
    with tempfile.TemporaryDirectory() as work:
        binary=work+'/orbits'
        subprocess.run(['c++','-std=c++17','-O3',str(base/'orbits.cpp'),'-o',binary],check=True)
        for n in range(3,8):
            for k in range((n+1)//2,math.comb(n,2)+1):
                proc=subprocess.run([binary,str(n),str(k)],text=True,capture_output=True,check=True)
                examples=[]
                for row in proc.stdout.splitlines():
                    d,h=row.split();H=list(zip(*[iter(map(int,h))]*2));record=inspect(H)
                    assert d==str(record['dimension'])and record['word']==h
                    examples.append(record)
                assert len(set(r['word']for r in examples))==len(examples)
                summary=dict(n=n,k=k,count=len(examples),rigid=sum(e['dimension']==1 for e in examples),
                     probe=sum(bool(e['tests']) for e in examples),counts=proc.stderr.strip())
                report.append(summary)
                if examples:terminal[n]=examples
                if n==7 and k==9:unique=examples
    assert len(unique)==3
    grid=[dict(half=H,shift=g,word=code(H))for H,g in equal_scale(7,9)]
    assert len(grid)==2 and len({g['word']for g in grid})==1
    assert {e['word'] for e in unique if sorted(e['h'])==list(range(7))}=={g['word']for g in grid}
    save('census.json',dict(report=report,longest=terminal,grid=grid))
    print([(n,len(L),len(L[0]['half'])*2)for n,L in terminal.items()])
if __name__=='__main__':main()
