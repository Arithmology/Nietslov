"""Audit whether the damaged reconstruction actually changes another device."""
from lib import *
D=get('deployment.json')
p=D['field']
source=next(i for i,g in enumerate(graphs) if g['id']==954)
target,= [i//3 for i,(signal,_) in enumerate(D['routing']) if signal==6*source+4 and i%3==2]
assert target!=source
# Zero initialization and a unit constant mode put all sites of a given network
# at its own first bias after the first update. The changed E decoder weighs
# these values by 1/3 + 1/2 instead of 1/2 + 1/2.
u=D['routing'][3*source][1]
v=D['routing'][3*target][1]
delta=(-u*pow(6,-1,p))%p
changes=[(-delta*sum(row)*v*v)%p for row in links(graphs[target])]
assert all(changes)
save('feedback.json',dict(source=source,source_graph=954,target=target,target_graph=graphs[target]['id'],
     field=p,change_at_tick_one=delta,downstream_change_at_tick_two=changes))
print(get('feedback.json'))
