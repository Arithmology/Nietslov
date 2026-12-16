"""Experimental apparatus. Only anonymous bags cross into space.py and learn.py."""
from random import Random
from itertools import product, permutations
from lib import get
from functools import lru_cache

def pairings(items):
    if not items:yield ();return
    for i,b in enumerate(items[1:],1):
        for suffix in pairings(items[1:i]+items[i+1:]):
            yield ((items[0],b),)+suffix

def scramble(data,seed):
    tokens=sorted(set().union(*data))
    Random(seed).shuffle(tokens)
    return [frozenset(tokens.index(x)for x in r)for r in data],tokens

def other():
    for name,pop,k in [('pairings',list(pairings(tuple(range(8)))),32),
                       ('permutations',[tuple(enumerate(p))for p in permutations(range(6))],48)]:
        whole,_=scramble(pop,555)
        yield name,Random(123).sample(whole,k),set(whole)

A=((1,2,2,0),(0,0,3,0))
@lru_cache(None)
def isolated(m):
    end={m[m[m[x]]] for x in range(4)}
    return len(end)==1 and {m[x] for x in end}==end

def qualify(record):
    a,b=record[:4],record[4:]
    if not (isolated(a) and isolated(b)):return False
    for x,y,z in product(range(4),repeat=3):
        if (a,b)[z//2][x]==x and A[x//2][y]==y and A[y//2][z]==z:return False
    return True

def encoding():
    rng=Random(1020261216)
    return rng.sample(range(8),8),[rng.sample(range(4),4)for _ in range(8)]
def hide(m):
    order,symbols=encoding()
    return tuple((i,symbols[i][m[k]]) for i,k in enumerate(order))
@lru_cache(None)
def population():
    # Held out for the evaluator and extra sample draws. Never consulted by either probe.
    return [m for m in product(range(4),repeat=8) if qualify(m)]
def apparatus(seed=None):
    if seed is None:bags=[tuple(enumerate(s))for s in get('examples.json')]
    else:bags=[hide(m)for m in Random(seed).sample(population(),64)]
    S,tokens=scramble(bags,7218 if seed is None else seed+7000)
    order,codes=encoding()
    def compatible(a,b):
        # A construction question. No behavior test here.
        return tokens[a][0]!=tokens[b][0]
    def trial(s):
        # A behavioral question. Infeasible assembly also returns False.
        r=[None]*8
        for atom in s:
            i,x=tokens[atom]
            if r[order[i]] is not None:return False
            r[order[i]]=codes[i].index(x)
        return None not in r and qualify(tuple(r))
    def audit():
        index={a:i for i,a in enumerate(tokens)}
        return {frozenset(index[a]for a in hide(m))for m in population() if set(hide(m))<=set(index)}
    return S,compatible,trial,audit,tokens
