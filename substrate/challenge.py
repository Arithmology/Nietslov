"""Interventions on a single hidden equality and on the asymmetric network.
Times and activities are dimensionless model units. These trajectories are simulations."""
from lib import *
import numpy as np
from scipy.integrate import solve_ivp

def simulate(f,initial,times):
    r=solve_ivp(f,(times[0],times[-1]),initial,t_eval=times,method='DOP853',rtol=2e-12,atol=2e-14)
    assert r.success
    return r.y.T

def matrix(tag):return np.array(links(next(g for g in graphs if g['id']==tag)),float)

def trial(kind):
    A=matrix(954); speed=np.ones(6)
    initial=np.full(8,.35)
    if kind=='local_rate':speed[2]=2
    if kind=='uneven':initial[2]=.70
    if kind=='wire':A[2,3]=A[3,2]=0
    def rhs(t,state):
        x=state[:6]
        drive=1+.25*math.sin(1.7*t) if kind=='shared' else 1
        gain=1+.4*math.cos(.8*t) if kind=='shared' else 1
        # Identical passive loads. One has input 0, the other input 2. Neither compares.
        loads=drive-state[6:]*(1+gain*x[[0,2]])
        return np.r_[speed*(drive-x*(1+gain*(A@x))),loads]
    grid=np.linspace(0,40,801)
    y=simulate(rhs,initial,grid)
    obs={'sites':y[:,0]-y[:,2],'loads':y[:,6]-y[:,7],'mean':y[:,4]-(y[:,0]+y[:,3])/2}
    stats={k:{'max':float(max(abs(v))),'end':float(abs(v[-1]))} for k,v in obs.items()}
    return dict(metrics=stats,grid=grid.tolist(),trajectory=y.tolist())

def timing():
    # A common initial value (1/8), a common observation level (1/4) and the quadratic law.
    # Up to first passage, 1/16 <= dx_i/dt divided by speed <= 25.
    # Thus 1/(200 speed) <= T_i <= 2/speed. One proof covers every assignment of sites.
    records=[];cs=[]
    for degree in range(1,6):
        acc=0
        for j in range(degree):acc=['+',acc,'n'+str(j)]
        box={f'n{j}':['1/8',5] for j in range(degree)}
        box['x']=['1/8','1/4']
        spec=dict(box=box,expression=['-',acc,['*','x','x']],target=['1/16',25])
        cs.append(claim(f'time{degree}',spec,'Before first passage the local speed factor lies between 1/16 and 25.','interval'))
    z={f't{i}':'real' for i in range(6)}
    speeds=[512**(5-i) for i in range(6)]
    asm=[cmp({f't{i}':coeff*rate},op,v) for i,rate in enumerate(speeds) for coeff,op,v in [(200,'>=',1),(1,'<=',2)]]
    for i in range(5):
        spec=dict(variables=z,assumptions=asm,target=cmp({f't{i}':1,f't{i+1}':-1},'<'))
        cs.append(claim(f'pass{i}',spec,'The entire earlier first-passage interval precedes the next.'))
    # A one-link intervention on 1781, tested over all positive real upstream states.
    a=matrix(1781).astype(int)
    for cut in (False,True):
        if cut:a[0,3]=a[3,0]=0
        z={f'x{i}':'real' for i in range(6)}
        z.update({f'r{i}':'real' for i in (3,4,5)})
        asm=[cmp({f'x{i}':1},'>') for i in range(6)]
        for i in (3,4,5):
            asm.append(cmp({f'r{i}':1,**{f'x{j}':-1 for j in range(6) if a[i,j]}},'=='))
        spec=dict(variables=z,assumptions=asm,target=cmp({'r3':1,'r4':-1,'r5':-1},'<' if cut else '=='))
        cs.append(claim('broken' if cut else 'whole',spec,'The three currents have the predicted strict deficit after the cut.' if cut else 'The combined input equals the two others together.'))
    ev=audit(cs,records)
    assert all(e['status']=='supported' for e in ev)
    save('challenge-checks.json',records)
    return dict(assignments=len(set(itertools.permutations(speeds))),speeds=speeds)

def motion():
    matrices=[matrix(1781) for i in range(2)]
    matrices[1][0,3]=matrices[1][3,0]=0
    rng=np.random.default_rng(763021)
    cases=[]
    for cut,a in enumerate(matrices):
        for p in (2,3):
            for j in range(8):
                speed=np.exp(rng.uniform(-1.3,1.3,6))
                initial=rng.uniform(.08,4.7,6)
                y=simulate(lambda t,x:speed*(a@x-x**p),initial,[0,80])[-1]
                err=y[3]**p-y[4]**p-y[5]**p
                assert abs(err+cut*y[0])<1e-8
                cases.append(dict(cut=cut,p=p,initial=initial.tolist(),speed=speed.tolist(),final=y.tolist(),residual=float(err)))
    return cases
if __name__=='__main__':
    data={name:trial(name) for name in ('plain','shared','uneven','local_rate','wire')}
    for k,v in data.items():print(k,v['metrics'])
    for k in ('plain','shared'):assert all(m['max']<1e-10 for m in data[k]['metrics'].values())
    for k in ('uneven','local_rate'):
        assert data[k]['metrics']['loads']['max']>1e-4 and data[k]['metrics']['loads']['end']<1e-8
    assert data['wire']['metrics']['loads']['end']>1e-4
    save('challenge.json',dict(timing=timing(),experiments=data,perturbations=motion()))
