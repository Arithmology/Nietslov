"""Cross-check every nonempty unordered bipartition from the exterior checks alone."""
from lib import *
from field import dim
def all_splits():
    N=24;ALL=(1<<N)-1
    H=[sum(1<<j for j in c)for c in get('empty.json')['shortest']]
    assert dim(H)==8
    # The rank of a projected subspace on columns S is |S| minus
    # the number of independent checks supported entirely within S.
    # This gives shared dimension rank(H_S) + rank(H_complement) - rank(H).
    cols=[sum(1<<j for j,x in enumerate(H)if x>>i&1)for i in range(N)]
    rank=bytearray(1<<N);pivots=[0]*(len(H)+1)
    def visit(s,k,r):
        while k:
            k-=1;v=cols[k];a=s|(1<<k)
            while v:
                i=v.bit_length()
                if not pivots[i]:break
                v^=pivots[i]
            if v:
                index=v.bit_length()
                pivots[index]=v;rank[a]=r+1
                if k:visit(a,k,r+1)
                pivots[index]=0
            else:
                rank[a]=r
                if k:visit(a,k,r)
    visit(0,N,0)
    assert rank[ALL]==8
    dist=[[0]*9 for i in range(13)]
    for s in range(1,1<<(N-1)):
        k=s.bit_count();b=rank[s]+rank[ALL^s]-8
        dist[min(k,N-k)][b]+=1
    k0=255
    assert rank[k0]+rank[k0^ALL]-8==4
    reference=collections.Counter()
    for r in get('controls.json')['histogram']:reference[r['common']]+=r['number']
    assert dist[8]==[reference[i]for i in range(9)]
    assert sum(map(sum,dist))==(1<<(N-1))-1
    return dist
if __name__=='__main__':
    data=all_splits()
    for k,row in enumerate(data):print(k,row)
    save('partitions.json',data)
