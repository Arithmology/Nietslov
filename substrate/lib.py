"""Common Milfoil bindings and independent witness checks."""
from pathlib import Path
import json,itertools,collections,math
from fractions import Fraction
from _nietslov_archive.experiments.certificates import audit, check, claim, cmp, run
base=Path(__file__).parent
def get(path):return json.loads((base/path).read_text())
def save(path,data):(base/path).write_text(json.dumps(data,separators=(',',':'))+'\n')
def links(g):
    a=[[0]*6 for i in range(6)]
    for i,j in g['edges']:a[i][j]=a[j][i]=1
    return a
def connected(a):
    s={0}
    for _ in range(5):s|={j for i in s for j in range(6) if a[i][j]}
    return len(s)==6
graphs=[g for g in get('bare/objects.json') if connected(links(g))]
