"""Equal microscopic rates and varying numbers of internal states."""
from local_trials import trials
from lib import *
import subprocess,tempfile
if __name__=='__main__':
    report=[]
    with tempfile.TemporaryDirectory()as work:
        exe=work+'/micro'
        subprocess.run(['c++','-O3','-std=c++17',str(base/'micro.cpp'),'-o',exe],check=True)
        for m in (1,16,64,256):
            row=trials(exe,256,m)
            row['m']=row.pop('d');report.append(row)
            print(m,row['summary'],flush=True)
    save('micro-trials.json',report)
