"""Look for a renaming that moves each role while preserving exactly the available evidence."""
from erase import dataset
from blind import smallest,relate
from checks import *
def example():
    events,truth,index=dataset(9,8653)
    blocks=smallest(events)
    b=next(v for v in blocks if index[2,4,4]in v and truth[v][0]==index[2,4,4])
    ids=sorted(b)
    common=[[len(events[i]&events[j])for j in ids]for i in ids]
    repeated=[[sum(i in a and j in a for a in blocks) if i!=j else 0 for j in ids] for i in ids]
    q,h,c=truth[b]
    assert [i for i in ids if c in events[i]]==ids
    return common,repeated,ids.index(q),ids.index(h)
def symmetries(M):
    return [p for p in itertools.permutations(range(6)) if all(M[i][j]==M[p[i]][p[j]]for i,j in combinations(range(6),2))]
def cases(rows):
    for k,W in enumerate(rows):
        M=W['matrix'];perms=W['maps'];V=range(6)
        def x(i,j):return f'x{i}t{j}'
        A=[cmp({x(i,j):1},'>=')for i,j in product(V,repeat=2)]
        for i in V:
            A+=[cmp({x(i,j):1 for j in V},'==',1),cmp({x(j,i):1 for j in V},'==',1)]
        for i,j in combinations(V,2):
            for a in V:
                bad=[b for b in V if M[i][j]!=M[a][b]]
                if bad:A.append(cmp({x(i,a):1}|{x(j,b):1 for b in bad},'<=',1))
        for i,j in product(V,repeat=2):
            yield spec(f'keep{k}from{i}to{j}',A,cmp({x(i,j):1},'=='),
                  'This pair of roles cannot be exchanged by a relabeling preserving the observed relations.'),all(p[i]!=j for p in perms)
if __name__=='__main__':
    a,b,q,h=example()
    data=[dict(matrix=M,maps=symmetries(M))for M in [a,b]]
    assert list(map(lambda x:len(x['maps']),data))==[48,8]
    assert {i for i in range(6)if all(p[i]==i for p in data[1]['maps'])}=={q,h}
    assert all(len({p[i]for p in data[0]['maps']})==6 for i in range(6))
    save('roles.json',dict(result=q,central=h,cases=data));perform('roles',cases(data))
