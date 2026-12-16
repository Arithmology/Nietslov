"""Remove matched clocks and matched starts in the inhibitory medium itself."""
from challenge import *
def prove(records):
    # Every site begins between 1/64 and 1/16. Every state remains in [0,1].
    # Up to first passage through 1/8, normalized velocities lie between 1/4 and 1.
    cases=[]
    for degree in range(1,6):
        box={'x':[0,'1/8']};total=1
        for i in range(degree):
            box[f'y{i}']=[0,1]
            total=['+',total,f'y{i}']
        spec=dict(box=box,expression=['-',1,['*','x',total]],target=['1/4',1])
        cases.append(claim(f'inhibitspeed{degree}',spec,'Normalized velocity is between one quarter and one up to first passage.','interval'))
    # Passage time belongs to [1/(16 k), 7/(16 k)]. Check the adjacent intervals.
    rates=[8**(5-i) for i in range(6)]
    asm=[cmp({f't{i}':16*r},op,v) for i,r in enumerate(rates) for op,v in [('>=',1),('<=',7)]]
    for i in range(5):
        z=dict(variables={f't{j}':'real' for j in range(6)},assumptions=asm,target=cmp({f't{i}':1,f't{i+1}':-1},'<'))
        cases.append(claim(f'inhibitpass{i}',z,'Every passage time in one interval precedes every time in the next.'))
    assert all(e['status']=='supported' for e in audit(cases,records))
    # Enumerate assignments of these envelopes, not sampled trajectories.
    orders=set()
    for speeds in itertools.permutations(rates):
        order=tuple(sorted(range(6),key=lambda i:-speeds[i]))
        assert all(Fraction(7,16*speeds[i])<Fraction(1,16*speeds[j]) for i,j in zip(order,order[1:]))
        orders.add(order)
    assert len(orders)==720
    return dict(orders=len(orders),rates=rates)
def measure():
    # Time-dependent numerical integration here uses a stiff method. The proof above
    # applies independently of the integration method and trajectory checks.
    A=matrix(954); x0=np.array([2,3,4,5,6,7])/128.
    results=[]
    for order in [(0,1,2,3,4,5),(5,4,3,2,1,0),(3,1,5,4,2,0)]:
        rates=np.array([8**(5-order.index(i)) for i in range(6)])
        def crossing(i):
            def event(t,x):return x[i]-.125
            return event
        r=solve_ivp(lambda t,x:rates*(1-x*(1+A@x)),(0,40),x0,method='Radau',
            rtol=2e-10,atol=1e-12,events=[crossing(i) for i in range(6)])
        assert r.success
        times=[float(a[0]) for a in r.t_events]
        assert tuple(np.argsort(times))==order
        x=r.y[:,-1]
        assert np.max(abs(1-x*(1+A@x)))<1e-8
        assert abs(x[0]-x[2])+abs(x[0]+x[3]-2*x[4])<1e-8
        results.append(dict(order=order,speed=rates.tolist(),times=times,final=x.tolist()))
    return dict(initial=x0.tolist(),examples=results)
if __name__=='__main__':
    records=[]
    data=dict(bounds=prove(records),simulation=measure())
    save('timing-checks.json',records)
    save('timing.json',data)
    print(data)
