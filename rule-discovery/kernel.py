"""Finite research probe. The evaluator alone sees the world."""
import itertools, json, random
from collections import deque
from pathlib import Path
base=Path(__file__).parent
def save(f,data): (base/f).write_text(json.dumps(data,separators=(',',':'))+'\n')
def load(f): return json.loads((base/f).read_text())
def read(machine,w,start=None):
    state=machine['start'] if start is None else start
    for b in w: state=machine['next'][state][int(b)]
    return state

def distinguish(a,b):
    # External teacher. A complete product traversal. Returns only an input or None.
    frontier=deque([(a['start'],b['start'],'')])
    seen=set()
    while frontier:
        i,j,s=frontier.popleft()
        if (i,j) in seen:continue
        seen.add((i,j))
        if a['out'][i]!=b['out'][j]:return s
        for letter in (0,1):
            frontier.append((a['next'][i][letter],b['next'][j][letter],s+str(letter)))
    return None

class Fail(Exception):pass
def run(world,program,retain=False):
    bank={};teacher_calls=0;feedback=[];trace=[]
    def lamp(w):
        if w not in bank:
            if len(bank)>=2500:raise Fail('observation budget')
            bank[w]=world['out'][read(world,w)]
        return bank[w]
    def judge(hyp):
        nonlocal teacher_calls
        teacher_calls+=1
        return distinguish(world,hyp)
    try:
        machine=learn(lamp,judge,program,trace)
        ok=True; reason='equivalent'
    except Fail as e:
        ok=False;reason=str(e);machine=None
    record=dict(ok=ok,reason=reason,probes=len(bank),judgments=teacher_calls,
                press_cost=sum(map(len,bank)),states=len(machine['next']) if ok else None)
    if retain:record.update(model=machine,trace=trace,observations=bank)
    return record

def candidates(program,error,tests):
    if program=='stop':return []
    if program=='breadth':
        for k in range(1,21):
            for w in itertools.product('01',repeat=k):
                x='X'+''.join(w)
                if x not in tests:return [x]
        return []
    template,mode=program
    found=[]
    for cut in range(len(error)+1):
        reg={'U':error[:cut],'V':error[cut:],'X':'X','0':'0','1':'1'}
        t=''.join(reg[c] for c in template)
        if t not in tests and t not in found:found.append(t)
    if mode=='all':return found
    if mode=='front':return found[:1]
    if mode=='back':return found[-1:]
    if mode=='short':return sorted(found,key=lambda a:(len(a),a))[:1]
    raise ValueError(program)

def learn(lamp,judge,program,trace):
    # A generic predictive graph, no latent state count, operations or laws.
    tests=['X']
    for turn in range(21):
        reps=[];index={}
        def classify(w):
            key=tuple(lamp(t.replace('X',w)) for t in tests)
            if key not in index:
                if len(reps)>=64:raise Fail('state budget')
                index[key]=len(reps)
                reps.append(w)
            return index[key]
        start=classify('')
        trans=[]
        for w in reps:trans.append([classify(w+s) for s in '01'])
        hyp={'start':start,'next':trans,'out':[lamp(w) for w in reps]}
        error=judge(hyp)
        trace.append(dict(states=len(reps),error=error,tests=tests.copy()))
        if error is None:return hyp
        new=candidates(program,error,tests)
        if not new:raise Fail('no new experiment')
        tests.extend(new)
    raise Fail('round budget')

def training():
    rng=random.Random(8552)
    result=[]
    for n in (3,4,5,6,7,8,9,10,11,12,13,14):
        result.append(dict(start=rng.randrange(n),next_ignored=None,out=[rng.randrange(2) for _ in range(n)]))
        result[-1]['next']=[[rng.randrange(n),rng.randrange(n)] for i in range(n)]
        del result[-1]['next_ignored']
    return result
def programs():
    for k in (1,2,3):
        for words in itertools.product('XUV01',repeat=k):
            for mode in ('all','front','back','short'):
                yield [''.join(words),mode]
