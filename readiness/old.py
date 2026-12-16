"""Any old receiver-only history can occur from any of four initial partner states."""
from lib import *
# T[partner][receiver] from the previous study, access.json, four-state example.
T=[[1,0,3,2],[2,3,1,0],[1,0,3,2],[2,3,1,0]]
def seq(x,y,order):
    hist=[x]
    for s in order:
        if s=='X':x=T[y][x];hist.append(x)
        else:y=T[x][y]
    return (x,y),hist
def main():
    forced=[seq(2,y,'XYXX')[0][0]for y in range(4)]
    assert len(set(forced))==4
    witnesses={}
    for y in range(4):
        for z in (1,3):
            for v in range(4):
                opts=['Y'*i+'X'+'Y'*j for i in range(2)for j in range(4)]
                order=min((w for w in opts if seq(2,y,w)==((z,v),[2,z])),key=len)
                witnesses[str(y)+str(z)+str(v)]=order
    print(forced,len(witnesses))
    save('old.json',dict(T=T,forced=forced,witnesses=witnesses))
if __name__=='__main__':main()
