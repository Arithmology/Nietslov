"""Start with the unweighted probe census. Check only transferable returns."""
from contacts import all_cycles
from census import code
from lib import *
import numpy as np
import tempfile,subprocess
def main():
    counts=collections.Counter();records=[]
    with tempfile.TemporaryDirectory() as work:
        binary=work+'/transport'
        subprocess.run(['c++','-std=c++17','-O3',str(base/'transport.cpp'),'-o',binary],check=True)
        for C,b in all_cycles():
            counts.update(total=len(C))
            C=C[C[:,3,0]!=C[:,(b+3)%18,0]];counts.update(separated=len(C))
            reply=subprocess.run([binary],input=C.astype(np.uint8).tobytes(),capture_output=True,check=True)
            assert len(reply.stdout)==len(C)
            for i,n in enumerate(reply.stdout):
                if not n:continue
                h=C[i,:9].tolist()
                records.append(dict(half=h,word=code(h),changes=n))
    print(counts,len(records),collections.Counter(r['changes']for r in records))
    print(records[:8])
    save('transport.json',dict(counts=counts,survivors=records))
if __name__=='__main__':main()
