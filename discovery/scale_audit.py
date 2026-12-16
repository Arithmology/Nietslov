"""Independent audit of all accepted words through extrema and exact counts."""
from functools import lru_cache
import json
from pathlib import Path
from collections import Counter
import math
path=Path(__file__).parent/'scale'
def audit(k):
    g=json.loads((path/f'graph-{k}.json').read_text())
    M=10**k
    # From the physical equation after squaring, |j-i-0.0005 M| <= 0.000015 M.
    C=M//2000;w=15*(M//1000000)
    order=g['order'];ns=g['nodes']
    assert sorted(order)==[[j,1<<i] for j in [0,1] for i in range(M.bit_length())]
    @lru_cache(None)
    def dp(node,level):
        if node==0:return None
        if level==len(order):
            assert node==1
            return (1,0,0,0,0)
        axis,t=order[level]
        d,l,r,count=ns[node]
        assert d>=level
        if level!=d:l=r=node
        a=dp(l,level+1);b=dp(r,level+1)
        if b:
            size,x,y,lo,hi=b
            delta=t*(2*axis-1)
            b=size,x+(t if axis==0 else 0),y+(t if axis==1 else 0),lo+delta,hi+delta
        if a and b:v=(a[0]+b[0],max(a[1],b[1]),max(a[2],b[2]),min(a[3],b[3]),max(a[4],b[4]))
        else:v=a or b
        assert v[0]==count<<(d-level)
        return v
    size,x,y,lo,hi=dp(g['root'],0)
    assert max(x,y)<=M and lo>=C-w and hi<=C+w
    expected=(M+1-C)*(2*w+1)
    assert size==g['count']==expected
    return {'decimal_places':k,'size':size,'max_i':x,'max_j':y,'min_d':lo,'max_d':hi,'coverage':True}
res=[audit(k) for k in (6,9,12,18)]
print(res)
(path/'audit.json').write_text(json.dumps(res,indent=2)+'\n')
