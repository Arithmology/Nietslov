from pathlib import Path
src=Path('probe.py').read_text()
exec(src[:src.index('def reduce(')])
raw=json.loads(Path('discoveries.json').read_text())[0]
mixed=json.loads(Path('edge-discoveries.json').read_text())['studies'][0]
for case in [raw,mixed]:
    M=s.Matrix(case['matrix'])
    n=M.cols
    for side in ([8] if case['tag']=='raw' else range(8,13)):
        assume=[eq(r) for r in M.tolist()]+[dict(eq(s.eye(n).row(i)),op=op,rhs=rhs) for i in range(n) for op,rhs in [('>=',-side),('<=',side)]]
        for j in range(n):
            claim=dict(id=f"{case['tag']}-{side}-{j}",statement=f'Every difference between input points in the same class has component {j} zero.',parameters={'z3':dict(variables={f'd{i}':'int' for i in range(n)},assumptions=assume,target=eq(s.eye(n).row(j)))},stages=[dict(solvers=['z3'])])
            allclaims.append(claim)
batch=dict(version='milfoil/v1',operation='evaluate',claims=allclaims)
dump('collision-milfoil.json',batch)
r=run(batch)
assert r==run(batch)
dump('collision-results.json',r)
for c in r['result']['profiles']['mathematical_possibility']:
    ev=c['evidence'][0]
    print(c['claim']['id'],ev['status'],ev['counterexample'])
