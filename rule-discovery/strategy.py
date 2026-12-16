"""Treat the rule for finding operations as another finite discovery problem.
The rows are the sets of masks that exposed each distinct new family."""
from unhinted import *
def rules(tag,patterns,receipts):
    vs={k:'int' for k in patterns}
    asm=[cmp({k:1},'>=') for k in vs]
    asm.extend(cmp(dict.fromkeys(keys,1),'>=',1) for keys in patterns.values() if keys)
    for k in range(len(vs)+2):
        ev=check(tag+str(k),vs,asm,cmp(dict.fromkeys(vs,1),'>=',k),
            f'Covering every observed new family requires at least {k} rewrite patterns.',receipts)
        if ev['status']=='counterexample':
            active=[v for v,x in ev['counterexample']['assignments'].items() if int(x)]
            assert len(active)==k-1 and all(set(active).intersection(r) for r in patterns.values() if r)
            return sorted(active)
def inventory(edges,rows):
    known=set(tuple(map(tuple,e['maps'])) for e in edges)
    possible={};sizes={}
    for e in rows:
        mask='m'+''.join(map(str,e['mask']))
        group=tuple(map(tuple,e['maps']))
        sizes[mask]=len(group)
        possible[mask]=[('m'+''.join(map(str,r['mask']))) for r in rows if e['maps']==r['maps']] if len(group)>1 and group not in known else []
    return possible,sizes
def score(patterns,rule):
    return len({tuple(keys) for keys in patterns.values() if keys and set(keys)&set(rule)})
if __name__=='__main__':
    receipts=[];result={}
    for tag in ('A','B','square'):
        if tag in 'AB':
            e,m=[row['tried'] for row in load('observed-free.json')[tag]]
        else:
            model=load('observed-transfer.json')['14'][8]['model']
            d=range(len(model['out']))
            def solve(facts,level):
                out=[]
                for mask in itertools.product((0,1),repeat=len(next(iter(facts[0])))):
                    if not any(mask):continue
                    family=maps_for(facts,mask,d)
                    label=level+''.join(map(str,mask))
                    if len(family)>20:
                        # Split into disjoint exhaustive cases to stay within the solver timeout.
                        used=[verify_family(facts,mask,d,family,label+'b'+str(b),receipts,b) for b in d]
                    else:used=verify_family(facts,mask,d,family,label,receipts)
                    out.append(dict(mask=mask,maps=family,rows=used))
                return out
            e=solve(input_facts(model),'squarePrimary')
            fresh=[g['maps'] for g in e if len(g['maps'])>1]
            assert len(fresh)==1
            keys=distinguish_maps(fresh[0],d,'squareNames',receipts)
            assert keys[0]==(0,)
            m=solve(as_facts(sorted(fresh[0],key=lambda h:h[0])),'squareSecondary')
            save('square.json',dict(edges=e,columns=m))
        choices,sizes=inventory(e,m)
        optimum=rules(tag,choices,receipts)
        if tag=='A':selected=optimum
        result[tag]=dict(sizes=sizes,families=choices,selected_on_A=selected,covered=score(choices,selected),
                         available=score(choices,list(choices)),optimal=optimum)
        print(tag,result[tag],flush=True)
    save('strategy.json',result)
    save('strategy-solver.json',receipts)
