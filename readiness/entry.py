"""Find an untimed entry from one unknown four-way source and one common start."""
from lib import *
from itertools import product,combinations
from circulation import step
from memory import fair,reach

def search(letters):
    signals='ABCD'
    key=lambda x,y:''.join(sorted((x,y)))
    dest={x+y for x in 'AB' for y in 'CD'}
    # No two histories may share an unordered pair, or their futures could coincide.
    # The four target pairs are fixed by the incidence graph in circulation.py.
    count=collections.Counter();examples={}
    for assets in combinations(letters,2):
        for f in product(assets,repeat=4):
            if f.count(assets[0])!=2:continue
            base=[x+y for x,y in zip(f,signals)]
            initial={key(*p) for p in base}
            if len(initial)<4 or any(x==y for x,y in base):continue
            def walk(paths,used,edit):
                if len(paths)==4 and key(*paths[-1][-1]) in dest:
                    K=(len(edit),max(map(len,paths)),all(p[-1][0]in 'AB'for p in paths))
                    count[K]+=1
                    examples.setdefault(K,dict(first=dict(zip(signals,f)),extra=edit,paths=paths))
                    return
                if not paths or key(*paths[-1][-1])in dest:
                    walk(paths+[[base[len(paths)]]],used,edit)
                    return
                x,y=paths[-1][-1]
                for a,b,i in [(x,y,0),(y,x,1)]:
                    if a in 'CD':continue
                    for z in letters:
                        k=key(z,b)
                        if k in used or z==b:continue
                        nxt=(z+b if not i else b+z)
                        walk(paths[:-1]+[paths[-1]+[nxt]],used|{k},edit|{a+b:z})
            walk([],initial,{})
    return [dict(changes=k[0],longest=k[1],x_first=k[2],count=count[k],one=examples[k]) for k in sorted(count)]

def extend(rule):
    t=get('device.json')
    for s in 'HP':
        for x in t:t[x][s]=x
        t[s]={x:s for x in sorted(list(t)+[s])}
    t['H'].update(rule['first'])
    for (x,y),z in rule['extra'].items():
        assert t[x][y]==x
        t[x][y]=z
    return t

def joint(t,x,y):
    return t[x][y],t[y][x]

def verify(t):
    states=list(product(t,repeat=2))
    g={p:tuple(step(t,p,i)for i in (0,1))for p in states}
    rows={}
    rec=get('circulation.json')
    for s in 'ABCD':
        p=('H',s);S=reach(g,p)
        for pair in S:
            results=set(g[pair])
            assert pair in results and len(results)==2
            assert joint(t,*pair) in results-{pair}
        names={x for pair in S for x in pair if x in 'KLMN'}
        r,=names
        h,=[v for v in rec['handoffs']if v['record']==r]
        recurrent=set(map(tuple,h['trace']))
        assert recurrent<=S
        assert all(not fair(g,S-{q})for q in recurrent)
        before=S-recurrent
        assert all(not (set(q)&set('KLMN')) for q in before)
        table={''.join(q):[''.join(v)for v in g[q]]for q in sorted(before)}
        rows[s]=dict(record=r,arrival=h['start']+h['peer'],before=table,reachable=sorted(''.join(q)for q in S))
    assert len({r['record']for r in rows.values()})==4
    for a,b in itertools.combinations(rows.values(),2):assert set(a['reachable']).isdisjoint(b['reachable'])
    return rows

if __name__=='__main__':
    report=dict(small=search('ABCD'),larger=search('ABCDP'))
    assert report['small']==[] and sum(k['count']for k in report['larger'])==64
    # Prefer the same first recording part in all cases. Minimize the number
    # of changed entries and then the largest path length. Break ties by name.
    chosen=next(k['one'] for k in report['larger']if k['x_first'])
    t=extend(chosen)
    rows=verify(t)
    report.update(chosen=chosen,entry=rows)
    # A former nine-state candidate works for serial attempts but fails on a tie.
    trial=extend(dict(first=dict(zip('ABCD','BBAA')),extra={'AB':'C','BB':'D'}))
    p=('H','B');path=[''.join(p)]
    for _ in range(3):p=joint(trial,*p);path.append(''.join(p))
    assert path==['HB','BB','DD','DD']
    report['simultaneous_failure']=path
    print(chosen,rows)
    save('entry.json',report);save('extended.json',t)
