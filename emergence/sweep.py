"""A finite witness that applies to all passive replacements, without scoring."""
from replacement import *

def graphs(rules,neighbor):
    x=np.arange(64,dtype=np.int32)
    a=x%4;b=x//4%4;c=x//16
    first=x-a+np.array(rules)[:,c//2,a]
    second=x+4*(np.array(neighbor)[a//2,b]-b)
    third=x+16*(np.array(A)[b//2,c]-c)
    moves=[first,second,third]
    fixed=(first==x)&(second==x)&(third==x)
    return moves,fixed

def apply(moves,fixed,word):
    y=np.broadcast_to(np.arange(64),fixed.shape)
    for k in word:
        y=np.take_along_axis(moves[0],y,axis=1) if k==0 else moves[k][y]
    return np.take_along_axis(fixed,y,axis=1)

def shortest(rules):
    # Filter words of length 11 or 12 by concrete initial states on which they fail.
    # A shorter successful schedule would stay successful under any extension.
    moves,fixed=graphs(rules,A)
    witnesses=[];sizes=[]
    for d in (11,12):
        words=np.indices([3]*d,dtype=np.int8).reshape(d,-1).T
        j=0
        while len(words):
            if j==len(witnesses):
                w=words[0]
                failures=np.argwhere(~apply(moves,fixed,w))
                if not len(failures):
                    assert d==12
                    return w.tolist(),witnesses,sizes
                i,x=map(int,failures[0])
                witnesses.append(dict(rule=rules[i],start=x))
            item=witnesses[j];j+=1
            g=np.array(graph(item['rule'])).T
            y=item['start']
            for k in words.T:y=g[k,y]
            words=words[(g[:,y]==y).all(axis=0)]
            if d==11:sizes.append(len(words))
        assert d==11 and sizes[-1]==0
    raise AssertionError('no schedule')
def main():
    L=[r for r in product(product(V,repeat=4),repeat=2) if response(r)!='-']
    w,witnesses,sizes=shortest([r for r in L if response(r)!='10'])
    outcomes={}
    prefixes={}
    for name,b,required in [('original',A,'10'),('reverse',B,'01')]:
        G,fixed=graphs(L,b)
        stop=apply(G,fixed,w)
        labels=np.array([response(r) for r in L])
        prefixes[name]=[]
        for j in range(len(w)+1):
            active=~apply(G,fixed,w[:j])
            prefixes[name].append({k:int(active[labels==k].sum()) for k in ('00','01','10','11')})
        expected=np.array([response(r)!=required for r in L])
        assert (stop==expected[:,None]).all()
        assert fixed[~expected].sum()==0
        outcomes[name]=dict(at_rest=int(stop.sum()),still_active=int((~stop).sum()))
    result=dict(schedule=''.join('ABC'[k] for k in w),outcomes=outcomes,
                active_after=prefixes,length_11_words=3**11,remaining=sizes,exclude=witnesses[:len(sizes)])
    save('sweep.json',result)
    print(result['schedule'],outcomes,len(sizes),sizes)
if __name__=='__main__':main()
