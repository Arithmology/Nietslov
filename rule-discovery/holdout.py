"""No training data used. Load the short program into a fresh Python process."""
from kernel import *
import hashlib
def evaluate(worlds):
    learned=load('transplant.json')
    policies={'learned':learned,'no_edit':'stop','breadth':'breadth','all_suffixes':['XV','all'],'longest_first':['XV','front']}
    outcomes={name:[run(w,p,True) for w in worlds] for name,p in policies.items()}
    for name,runs in outcomes.items():save('blind-'+name+'.json',runs)
    summary={}
    for name,runs in outcomes.items():
        summary[name]={'passed':sum(r['ok'] for r in runs),'probes':sum(r['probes'] for r in runs),
          'judgments':sum(r['judgments'] for r in runs),'presses':sum(r['press_cost'] for r in runs)}
    save('blind-summary.json',summary)
    print(summary)
    for i,w in enumerate(worlds):print(i,[r[i]['reason'] for r in outcomes.values()])
if __name__=='__main__':
    check={'worlds.json':'e61e70827558d212c438587f1da91aece7719ac08bb5829a94c77b765ccf6b94','labels.json':'2d55ef63710dce844e20042c59e9cb6361e394cfaeb8197067be9f53069ad5fe'}
    for path,sha in check.items():assert hashlib.sha256((base/path).read_bytes()).hexdigest()==sha
    evaluate(load('worlds.json'))
