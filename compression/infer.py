"""Only input is an array of categorical records, eight fields of four symbols.
The hypothesis class is a partition into finite maps with common cycle profiles."""
import numpy as np
from nietslov import cycles,join as complete
from itertools import product, permutations, combinations
from pathlib import Path
from collections import Counter
import json
V=range(4)
maps=list(product(V,repeat=4))
def signature(m):
    recurrent=cycles(m)
    return tuple(sorted(map(len,recurrent))),tuple(sorted(i for row in recurrent for i in row))
profiles=sorted({signature(m)[0] for m in maps})
index=np.array([profiles.index(signature(m)[0]) for m in maps],dtype=np.int8)
# All independent maps from each field's anonymous alphabet to the four positions.
keys=np.array(list(product(permutations(V),repeat=4)),dtype=np.int16).transpose(1,2,0).copy()
def decode(record,key):
    return tuple(int(k[i]) for k,i in zip(key,record))
def search(rows,targets):
    def lookup(t,select=slice(None)):
        return index[sum(w*keys[i,j,select] for i,(w,j) in enumerate(zip((64,16,4,1),t)))]
    first=lookup(rows[0]);select=np.flatnonzero(first==lookup(rows[1]))
    for j in range(2,len(rows)):
        if len(select):select=select[lookup(rows[j],select)==first[select]]
        if j+1 in targets:yield j+1,select,first
        if not len(select):break
def discover(data,targets=None):
    if targets is None:targets=[len(data)]
    result={n:[] for n in targets}
    for group in combinations(range(len(data[0])),4):
        rows=[tuple(record[i] for i in group) for record in data]
        for n,sel,first in search(rows,targets):
            for ix in sel:
                key=keys[:,:,ix].tolist()
                values={decode(row,key) for row in rows[:n]}
                recurrent=sorted({s for m in values for s in signature(m)[1]})
                result[n].append(dict(fields=group,key=key,profile=profiles[first[ix]],
                    positions=recurrent,observed=len(values)))
    return result
def splits(hits):
    return [(x,y) for x,y in combinations(hits,2) if set(x['fields']).isdisjoint(y['fields'])]
def allow(part):
    return [m for m in maps if signature(m)[0]==tuple(part['profile']) and
            set(signature(m)[1])<=set(part['positions'])]
def join(parts,rows):
    z=[None]*8
    for part,m in zip(parts,rows):
        for i,k,v in zip(part['fields'],part['key'],m):z[i]=k.index(v)
    return tuple(z)
def predict(parts):
    tables=[[{i:k.index(v) for i,k,v in zip(part['fields'],part['key'],m)}
             for m in allow(part)] for part in parts]
    n=sum(len(part['fields']) for part in parts)
    return {tuple(int(row[i]) for i in range(n)) for row in complete(n,tables)}
if __name__=='__main__':
    here=Path(__file__).parent
    records=json.loads((here/'examples.json').read_text())
    hits=discover(records)[len(records)]
    pair,=splits(hits)
    predicted=sorted(predict(pair))
    assert set(map(tuple,records))<=set(predicted)
    out=dict(examined=70*len(keys[0,0]),observations=len(records),hits=hits,parts=pair,generated=len(predicted))
    (here/'inferred.json').write_text(json.dumps(out,indent=2)+'\n')
    (here/'predicted.json').write_text(json.dumps(predicted,separators=(',',':'))+'\n')
    print(out)
