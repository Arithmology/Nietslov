"""Generate executable examples of a forced and an undetermined center."""
from closed import *
from itertools import product
def examples():
    # A two-row mask for each site of the displayed field.
    n=64;h=period(n,1)
    form=lambda i,j:translate(h[i%len(h)],n,j)
    def grid(u):
        a=[''.join(str((u&form(i,j)).bit_count()%2)for j in range(-17,18))for i in range(-17,18)]
        for i,j in product(range(1,34),repeat=2):
            assert sum(int(a[x][y])for x,y in [(i,j),(i+1,j),(i-1,j),(i,j-1),(i,j+1)])%2==0
        return a
    seed=0x9b58ec2cc3f71f91adfa8b1a590dbdef
    basegrid=grid(seed)
    alternate={}
    for r in range(1,17):
        cols=[form(0,0),form(-r,0),form(0,r),form(r,0),form(0,-r)]
        # Find a difference field with center 1 and four zero arms.
        image={0:0}
        for j in range(2*n):
            code=sum(((m>>j)&1)<<i for i,m in enumerate(cols))
            for k,v in list(image.items()):image.setdefault(k^code,v^(1<<j))
        assert (1 in image)==(r&(r-1)!=0)
        if 1 in image:alternate[r]=grid(seed^image[1])
    return dict(base=basegrid,alternate=alternate)
if __name__=='__main__':
    data=examples()
    data['counter']=get('implication.json')['fields'][0]['rows']
    data['profiles']=[r for r in get('closed.json')if r['n']==256 and r['width']==r['observer']==4]
    data['joint']={r['r']:r['total'] for r in get('whole.json')['groups']if r['r']<=16}
    html=(base/'viewer.html.in').read_text().replace('PAYLOAD',json.dumps(data,separators=(',',':')))
    (base/'experiment.html').write_text(html)
