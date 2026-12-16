import networkx as nx,json,itertools
from pathlib import Path
net=json.loads(Path('learned.json').read_text())
G=nx.Graph(net)
types={};perms={}
for a,b in itertools.combinations(sorted(G),2):
 S=sorted(set(net[a])&set(net[b]))
 H=G.subgraph(S).copy()
 deg=tuple(sorted(dict(H.degree()).values()))
 for key,U in types.items():
  if key[0]!=deg: continue
  gm=nx.isomorphism.GraphMatcher(H,U)
  if gm.is_isomorphic():
   image=gm.mapping
   assert set(image.values())==set(U)
   assert all((v in net[u])==(image[v] in net[image[u]]) for u,v in itertools.combinations(S,2))
   perms[a+' '+b]=[key[1],image]
   break
 else:
  print(len(types),len(S),deg,flush=True)
  i=len(types)
  types[deg,i]=H
  perms[a+' '+b]=[i,{s:s for s in S}]
Path('orbits.json').write_text(json.dumps(perms))
