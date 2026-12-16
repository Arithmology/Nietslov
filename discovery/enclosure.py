"""Research experiment. Input is a finite integer domain and an inequality expr >= 0."""
from collections import Counter
from fractions import Fraction as Q
from math import comb, gcd, lcm, prod
import json,sys,time
from pathlib import Path
import milfoil
from milfoil.agent import run

def square(a): return ['*',a,a]
def magnitude(t):
    if not isinstance(t,list):return Q(t),Q(t)
    op,a,b=t
    if op=='box':return Q(a),Q(b)
    x,y=magnitude(a); u,v=magnitude(b)
    if op=='+':return x+u,y+v
    if op=='-':return x-v,y-u
    if op=='*':
        points=x*u,x*v,y*u,y*v
        return (0 if a==b and x<=0<=y else min(points)),max(points)
    raise ValueError(op)
def lower(expr,bounds):
    # Positive constants divided by a positive square root. Check guards before squaring.
    if isinstance(expr,list) and expr[0:1]==['-'] and isinstance(expr[1],list) and expr[1][0]=='/':
        (_,f,rad),t=expr[1:]
        assert rad[0]=='sqrt' and Q(f)>0 and Q(t)>0
        def domain(a):
            if isinstance(a,list):return [a[0],domain(a[1]),domain(a[2])]
            if str(a).startswith('x'):return ['box',0,bounds[int(a[1:])]]
            return a
        assert magnitude(domain(rad[1]))[0]>0
        return ['-',square(f),['*',square(t),rad[1]]]
    return expr

def primitive(poly):
    # Drop positive common factors, which do not affect a sign decision.
    d=lcm(*(Q(c).denominator for c in poly.values()))
    v=[(m,int(c*d)) for m,c in poly.items() if c]
    g=gcd(*(c for m,c in v)) or 1
    return tuple(sorted((m,c//g) for m,c in v))
def polynomial(t,n):
    if isinstance(t,list):
        op,a,b=t; A=polynomial(a,n); B=polynomial(b,n)
        if op=='*':
            out=Counter()
            for u,i in A.items():
                for v,j in B.items():out[tuple(a+b for a,b in zip(u,v))]+=i*j
            return out
        assert op in ['+','-']
        for v,j in B.items():A[v]+=j if op=='+' else -j
        return A
    if str(t).startswith('x'):
        j=int(t[1:]); assert 0<=j<n
        return Counter({tuple(int(i==j) for i in range(n)):Q(1)})
    return Counter({(0,)*n:Q(t)})
def translate(poly,j,h,fixed):
    # Substitute x_j = h + u_j. When u_j has no bits left it is identically zero.
    if not h and not fixed:return poly
    out=Counter()
    for m,c in poly:
        for i in range(1 if fixed else m[j]+1):
            out[m[:j]+(i,)+m[j+1:]]+=c*comb(m[j],i)*h**(m[j]-i)
    return primitive(out)
def amount(t):return 1 if not isinstance(t,list) else 1+amount(t[1])+amount(t[2])
def bound(t,box,log):
    # Use Milfoil's public interval solver. Split an expression only to respect the native 63-node limit.
    if amount(t)>63:
        op,a,b=t
        x,y=bound(a,box,log); u,v=bound(b,box,log)
        return bound([op,'a','b'],{'a':[str(x),str(y)],'b':[str(u),str(v)]},log)
    params={'box':box,'expression':t,'target':[-10**60,10**60]}
    claim={'id':'range','statement':'Enclose the signed expression on this box.','parameters':{'interval':params},'stages':[{'solvers':['interval']}]}
    ans=run({'version':'milfoil/v1','operation':'evaluate','claims':[claim]})
    assert ans['ok'],ans
    row=ans['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
    assert row['status'] in ('supported','counterexample','inconclusive') and 'enclosure' in row['details'],row
    interval=row['details']['enclosure']
    log.append([params,interval])
    return tuple(map(Q,interval))

class Limit(Exception): pass
def build(instance,order,budget):
    bounds=tuple(instance['bounds']); n=len(bounds)
    t=lower(instance['expr'],bounds)
    poly=primitive(polynomial(t,n))
    for j,b in enumerate(bounds):
        if not b:poly=translate(poly,j,0,True)
    N=len(order); bits=[(1<<b.bit_length())-1 for b in bounds]
    one=(((0,)*n,1),)
    nodes=[(N,0,0,0),(N,1,1,1)]; unique={};seen={};log=[];stats=Counter()
    def ways(node,l):return nodes[node][3]<<(nodes[node][0]-l)
    def visit(level,lo,mask,cap,p):
        key=level,cap,p
        if key in seen:
            stats['reused']+=1
            return seen[key]
        if len(seen)>=budget:raise Limit()
        if not p or (len(p)==1 and not any(p[0][0])):
            sign=int(not p or p[0][1]>=0)
        else:
            box={f'x{i}':[x,x+c] for i,(x,c) in enumerate(zip(lo,cap))}
            a,b=bound(t,box,log)
            sign=1 if a>=0 else (0 if b<0 else -1)
            stats[['mixed','negative','nonnegative'][sign+1]]+=1
        if sign==0 or (sign==1 and cap==mask):idx=sign
        else:
            assert level<N
            j,h=order[level]
            rest=mask[:j]+(mask[j]-h,)+mask[j+1:]
            child=[]
            for add in [0,h]:
                if add>cap[j]:child.append(0);continue
                cc=cap[:j]+(min(cap[j]-add,rest[j]),)+cap[j+1:]
                start=lo[:j]+(lo[j]+add,)+lo[j+1:]
                q=one if sign==1 else translate(p,j,add,cc[j]==0)
                child.append(visit(level+1,start,rest,cc,q))
            a,b=child
            if a==b:idx=a
            else:
                edge=level,a,b
                if edge not in unique:
                    unique[edge]=len(nodes)
                    nodes.append((*edge,ways(a,level+1)+ways(b,level+1)))
                idx=unique[edge]
        seen[key]=idx
        return idx
    out=None
    try:
        root=visit(0,(0,)*n,tuple(bits),bounds,poly)
        out=dict(dimensions=n,order=order,root=root,nodes=nodes,count=ways(root,0))
    except Limit:pass
    return out,dict(stats,states=len(seen),checks=len(log),branches=len(nodes)-2,finished=out is not None),log

def orders(bounds):
    levels=[(j,1<<k) for j,b in enumerate(bounds) for k in reversed(range(b.bit_length()))]
    return {'high':sorted(levels,key=lambda t:(-t[1],t[0])),
            'reverse':sorted(levels,key=lambda t:(-t[1],-t[0])),
            'group':levels,'low':sorted(levels,key=lambda t:(t[1],t[0]))}

def access(graph,*,address=None,point=None):
    assert (address is None)!=(point is None)
    if address is not None:assert 0<=address<graph['count']
    order=graph['order']; nodes=graph['nodes']; id_=graph['root']
    out=[0]*graph['dimensions']; rank=0
    for level,(j,h) in enumerate(order):
        d,l,r,_=nodes[id_]
        if level<d:l=r=id_
        split=nodes[l][3]<<(nodes[l][0]-level-1)
        high=address>=rank+split if point is None else bool(point[j]&h)
        if high:out[j]+=h;rank+=split
        id_=r if high else l
    if point is None:
        assert id_==1 and rank==address
        return out
    return rank if id_==1 and list(point)==out else None

def save(path,data):
    Path(path).write_text(json.dumps(data,separators=(',',':'))+'\n')
def discover(obj,folder):
    folder=Path(folder);folder.mkdir(parents=True,exist_ok=True)
    save(folder/'input.json',obj)
    summary={'grid':prod(x+1 for x in obj['bounds']),'milfoil':milfoil.__version__,'orders':{}}
    win=None; best=None; audit=None
    for id_,order in orders(obj['bounds']).items():
        budget=75000 if best is None else max(2000,2*summary['orders'][win]['states'])
        start=time.perf_counter()
        res,stats,log=build(obj,order,budget)
        stats.update(budget=budget,seconds=round(time.perf_counter()-start,5))
        summary['orders'][id_]=stats
        if res:
            stats['count']=res['count']
            if best:assert best['count']==res['count']
            if not best or len(res['nodes'])<len(best['nodes']):best=res;win=id_;audit=log
    summary['winner']=win
    if best is not None:
        save(folder/'graph.json',best);save(folder/'intervals.json',audit)
        summary.update(branches=len(best['nodes'])-2,valid=best['count'],total_checks=sum(s['checks'] for s in summary['orders'].values()))
        if best['count']:
            for a in range(0,best['count'],max(1,best['count']//577)):
                pt=access(best,address=a);assert access(best,point=pt)==a
    save(folder/'summary.json',summary)
    print(folder,summary,flush=True)
if __name__=='__main__':
    for i,case in enumerate(json.loads(Path(sys.argv[1]).read_text())):
        discover(case,Path(sys.argv[2])/str(i))
