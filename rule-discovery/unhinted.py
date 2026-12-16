"""The same search over arbitrary columns and symbol maps on edges and again on new facts.
Independent completeness checks use Milfoil. A small subset of the actual rows is
sufficient if no additional maps preserve even the subset."""
from relations import input_facts,as_facts,maps_for,load,save,itertools
from certificates import mf,cmp
from collections import Counter

def check(tag,variables,assumptions,target,statement,receipts):
    req=dict(version='milfoil/v1',operation='evaluate',claims=[dict(id=tag,statement=statement,
         parameters={'z3':dict(variables=variables,assumptions=assumptions,target=target)},
         stages=[dict(solvers=['z3'])])])
    resp=mf(req)
    assert resp['ok'],str(resp)[:500]
    ev=resp['result']['profiles']['mathematical_possibility'][0]['evidence'][0]
    assert ev['status'] in ('supported','counterexample'),str(ev)[:500]
    receipts.append(dict(request=req,response=resp))
    return ev

def verify_family(facts,mask,domain,family,tag,receipts,branch=None):
    def v(x,y):return f'v{x}_{y}'
    vs={v(i,j):'int' for i in domain for j in domain}
    asm=[cmp({k:1},'>=') for k in vs]
    vs['live']='int'
    asm.extend([cmp({'live':1},'>='),cmp({'live':1},'<=',1)])
    for i in domain:asm.append(cmp({**{v(i,j):1 for j in domain},'live':-1},'=='))
    if branch is not None:
        asm.append(cmp({v(1,branch):1,"live":-1},"=="))
    for h in family:
        assert all(tuple(h[x] if bit else x for x,bit in zip(row,mask)) in rel for rel in facts for row in rel)
        asm.append(cmp({v(i,h[i]):1 for i in domain},'<=',len(domain)-1))
    # Every relation used here is the graph of a total function. This only shortens
    # the constraints. The external enumerator works on unordered sets of tuples.
    def addrow(d,row):
        inputs=row[:-1];answer=row[-1]
        free=sorted(set(x for x,b in zip(inputs,mask) if b))
        for values in itertools.product(domain,repeat=len(free)):
            m=dict(zip(free,values))
            args=tuple(m[x] if b else x for x,b in zip(inputs,mask))
            wanted=d[args]
            c=Counter(v(x,y) for x,y in m.items())
            if mask[-1]:
                if answer in m:
                    if m[answer]==wanted:continue
                else:c[v(answer,wanted)]-=1
            elif answer==wanted:continue
            # If no inputs move, live implies this output. Otherwise antecedents imply it.
            if not free:c['live']+=1
            asm.append(cmp(dict(c),'<=',max(0,len(free)-1)))
    remaining=[]
    for rel in facts:
        d={r[:-1]:r[-1] for r in rel}
        assert len(d)==len(rel)==len(domain)**(len(mask)-1)
        remaining.extend((d,row) for row in sorted(rel))
    used=[]
    while True:
        evidence=check(tag+'r'+str(len(used)),vs,asm[:],cmp({'live':1},'=='),
            'No additional total map preserves even the selected rows in these positions.',receipts)
        if evidence['status']=='supported':return used
        vals=evidence['counterexample']['assignments']
        h=tuple(next(j for j in domain if int(vals[v(i,j)])) for i in domain)
        assert h not in family
        violations=[]
        for d,row in remaining:
            g=tuple(h[x] if b else x for x,b in zip(row,mask))
            if d[g[:-1]]!=g[-1]:violations.append((d,row))
        assert violations
        # A failed prediction furnishes new discriminating rows. No target math law supplied.
        for pair in violations[:4]:
            remaining.remove(pair)
            addrow(*pair)
            used.append(pair[1])

def distinguish_maps(family,domain,tag,receipts):
    var={f'q{i}':'int' for i in domain}
    asm=[cmp({k:1},'>=') for k in var]
    for h,g in itertools.combinations(family,2):
        asm.append(cmp({f'q{i}':1 for i in domain if h[i]!=g[i]},'>=',1))
    for k in range(len(domain)+2):
        e=check(tag+'k'+str(k),var,asm,cmp(dict.fromkeys(var,1),'>=',k),
                f'At least {k} symbol readings are needed to distinguish this family.',receipts)
        if e['status']=='counterexample':
            answers=[x for x in itertools.combinations(domain,k-1)
                     if len(set(tuple(h[j] for j in x) for h in family))==len(family)]
            assert answers
            return answers

def discover(graph,tag):
    receipts=[];result=[]
    dom=range(len(graph['out']))
    facts=input_facts(graph)
    used=[]
    for depth in (0,1):
        fresh=[];record=[]
        for mask in itertools.product((0,1),repeat=len(next(iter(facts[0])))):
            if not any(mask):continue
            label=tag+'d'+str(depth)+'m'+''.join(map(str,mask))
            family=maps_for(facts,mask,dom)
            rows=verify_family(facts,mask,dom,family,label,receipts)
            record.append(dict(mask=mask,maps=family,rows=rows))
            if len(family)>1 and family not in used and family not in fresh:fresh.append(family)
        assert len(fresh)==1
        chosen=fresh[0]
        used.append(chosen)
        keys=distinguish_maps(chosen,dom,tag+'name'+str(depth),receipts)
        key=keys[0]
        ordered=sorted(chosen,key=lambda h:tuple(h[j] for j in key))
        result.append(dict(tried=record,new=chosen,keys=keys,key=key,ordered=ordered))
        if depth==0:
            assert len(key)==1 and [h[key[0]] for h in ordered]==list(dom)
            facts=as_facts(ordered)
        print(tag,depth,len(chosen),keys,len(receipts),flush=True)
    save('free-'+tag+'-solver.json',receipts)
    return result

if __name__=='__main__':
    save('free.json',{tag:discover(load(tag+'.json')['learned']['model'],tag) for tag in 'AB'})
