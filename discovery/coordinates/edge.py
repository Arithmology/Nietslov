from pathlib import Path
src=Path('probe.py').read_text()
exec(src[:src.index('studies=')])
import math, random
rnd=random.Random(72)
T=s.Matrix(6,6,[rnd.randint(-3,3) for _ in range(36)])
assert T.det()
mixed=s.expand(poly.subs(dict(zip(var,T*s.Matrix(var))),simultaneous=True))
over=s.expand((1+a**2)*poly)
# Identify a factor that cannot affect the zero set on the given domain.
def interval_node(expr):
    if expr.is_Integer: return int(expr)
    if expr.is_Symbol: return str(expr)
    if expr.is_Pow and expr.exp==2: return ['*',interval_node(expr.base),interval_node(expr.base)]
    if expr.is_Add: return ['+',interval_node(expr.args[0]), interval_node(s.Add(*expr.args[1:]))]
    if expr.is_Mul: return ['*',interval_node(expr.args[0]), interval_node(s.Mul(*expr.args[1:]))]
    raise ValueError(expr)
def remove_proven_factors(expr):
    q=s.Integer(1)
    for i,(factor,k) in enumerate(s.factor_list(expr,*var)[1]):
        if k!=1 or len(factor.free_symbols)!=1:
            q*=factor**k
            continue
        claim=dict(id=f'nonvanishing-factor-{i}',statement=f'{factor} is bounded away from zero for all arguments on [0,8].',parameters={'interval':dict(box={str(v):[0,8] for v in factor.free_symbols},expression=interval_node(factor),target=[1,10**9])},stages=[dict(solvers=['interval'])])
        allclaims.append(claim)
        ev=run(dict(version='milfoil/v1',operation='evaluate',claims=[claim]))['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
        if ev['status']!='supported': q*=factor**k
    return q
studies=[reduce(v,var,t) for v,t in [(mixed,'mixed'),(over,'redundant-factor')]]
simplified=remove_proven_factors(over)
studies.append(reduce(simplified,var,'simplified'))
batch=dict(version='milfoil/v1',operation='evaluate',claims=allclaims)
dump('edge-milfoil.json',batch)
r=run(batch)
assert r==run(batch)
dump('edge-results.json',r)
print([c for c in r['result']['profiles']['mathematical_possibility'] if c['claim']['id'].startswith('nonvanishing')])
U=s.Matrix(studies[0]['project'])
D=math.lcm(*(int(x.q) for x in U))
J=(D*U).tolist()
# Count quotient points by partial sum of scaled projections of coordinates.
grid=range(9); seen={(0,)*U.rows}; counts=[]
for col in zip(*J):
    shifts=[tuple(int(k*w) for w in col) for k in grid]
    seen={tuple(a+b for a,b in zip(pt,delta)) for pt in seen for delta in shifts}
    counts.append(len(seen))
dump('edge-discoveries.json',dict(change=T.tolist(),studies=studies,counts=counts))
for study in studies:print(study['tag'],study['basis'],study['input'],study['reduced'])
print('projected cardinals',counts)
