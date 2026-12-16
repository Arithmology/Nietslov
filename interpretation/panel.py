"""Generate a network-free view from the study artifacts."""
from lib import get,base,json
q=get('learned.json')['loop']
tests=get('probes.json')['assembly']
rows=get('joint.json')['factors'][0]['positive']
keys=[[0,4],[5,24],[7,10]]
from itertools import product
assert sum(sorted([6,*p]) in rows for p in product(*keys))==7
content=dict(questions=q['questions'],systems=q['systems'],trials=[dict(pair=p['query'],result=p['answer'],left=p['remaining'])for p in tests],
             records=get('observations.json')['loop'],positive=rows,keys=keys)
html="""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>How does a machine discover a variable? · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f6f5f0;color:#153332;font:16px/1.49 -apple-system,BlinkMacSystemFont,"Helvetica Neue",Arial,sans-serif}
main{width:min(980px,94%);margin:26px auto 50px}header,.row,.actions,.segments,.pair,.rail,.cell,.opts{display:flex;align-items:center}header,.row,.actions{justify-content:space-between;gap:14px}header{font-weight:600;letter-spacing:1.55px;font-size:12px;text-transform:uppercase;color:#43645f;border-bottom:1px solid #c8d1c9;padding:5px 0 13px}
h1{font:normal clamp(31px,5.2vw,50px)/1.08 Georgia,serif;letter-spacing:-1.6px;margin:27px 0 10px}p{margin:8px 0}main>p{max-width:850px;color:#425b56}.dashboard{margin:21px 0 18px;border:1px solid #cdd6ca;background:white;border-radius:16px;box-shadow:0 10px 24px #143b3110;overflow:hidden}
.choices{padding:16px 21px;border-bottom:1px solid #dfE6dd}.row b{font-size:14px}.segments{background:#eff2ed;border-radius:9px;padding:3px;gap:2px;flex-wrap:wrap}
button{color:#22403c;font:600 14px/1.25 -apple-system,BlinkMacSystemFont,Arial,sans-serif;white-space:nowrap;border-radius:7px;cursor:pointer;background:transparent;border:0;padding:9px 13px}button:hover{background:#deebe4}button[aria-pressed=true],button#run{background:#134a43;color:white}button:disabled{opacity:.42;cursor:default}
.scene{padding:16px 22px 19px;background:#fcfcf8}.rail{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin:14px 0 10px}.cell{flex-direction:column;justify-content:center;gap:5px;border:1px solid #cfdcd5;flex:1;background:white;padding:10px 0;border-radius:10px}
.cell b{font:16px ui-monospace,Menlo,monospace;background:#16614f;width:30px;text-align:center;padding:5px 0;border-radius:6px;color:white}.cell small{font-size:11px}.row .tokens{display:flex;gap:4px;justify-content:center;flex-wrap:wrap}
.tokens span{font:14px ui-monospace,Menlo,monospace;width:25px;padding:4px 0;text-align:center;color:#59736d;border:1px solid #dfe6dd;border-radius:6px}
.tokens span.on{background:#16614f;border-color:#16614f;color:white}.tokens span.test{box-shadow:0 0 0 2px #db8534}
#caption{margin:11px 0 0;min-height:24px;font-size:14px}.actions{padding:13px 22px;border-top:1px solid #e1e6dd;flex-wrap:wrap}.actions button{border:1px solid #cdd6ca;margin-right:5px}.actions small,small{color:#526960}.pair{align-items:stretch;gap:20px}.pair article{flex:1;border-top:2px solid #497a6a;padding:13px 8px 10px 0}h2{font-size:17px;margin:0 0 6px}article p,.fine{font-size:14px;color:#425b56}.fine{margin-top:13px}a{color:#155d4d}
.second{padding:20px 24px}.opts{gap:16px;flex-wrap:wrap;margin:15px 0}.bad{color:#944220}.good{color:#16614f}#outcome{font-weight:600;font-size:15px}.atoms{font:16px ui-monospace,Menlo,monospace;color:#145545}
@media(max-width:720px){.row{align-items:flex-start;flex-direction:column;gap:8px}.choices,.actions,.second{padding:13px}.segments button,.actions button{padding:8px 10px;font-size:12px}.scene{padding:14px 3%}.rail{grid-template-columns:repeat(2,1fr);gap:7px}.tokens span{font-size:12px;width:20px}.cell strong{font-size:12px}.cell.row{align-items:center}.cell small{font-size:10px}header{font-size:10px}h1{letter-spacing:-.7px}.opts{gap:7px}.pair{flex-direction:column;gap:4px}}
</style></head>
<body><main><header><span>Nietslov &nbsp; / &nbsp; Experiment 08</span><span>16 December 2026</span></header>
<h1>Which symbols belong together?</h1>
<p>Each working machine appears as an unordered collection of eight symbols. The numbers are anonymous labels. Four different ways of grouping them put exactly one green symbol in every group, for every working machine.</p>
<section class="dashboard">
<div class="choices row"><div class="segments" role="group" aria-label="Possible grouping" id="schemes"><button>Grouping A</button><button>Grouping B</button><button>Grouping C</button><button>Grouping D</button></div><button id="sample">Next example →</button></div>
<div class="scene">
<div class="row"><small id="source"></small><span class="atoms" id="record"></span></div>
<div class="rail" id="rail"></div>
<div id="caption" aria-live="polite"></div></div>
<div class="actions"><div><button id="run">Test coexistence</button><button id="reset">Reset</button></div><small id="left"></small></div>
</section>
<div class="pair"><article><h2>Why observation stalls</h2><p>All four groupings fit even the 1,024 working machines in the complete population. The smallest grouping by number of combinations gives the wrong physical layout.</p></article>
<article><h2>How to break the tie</h2><p>Orange outlines mark a pair chosen by Milfoil. Test whether both symbols can be installed before checking if the machine works. A yes rules out every grouping that puts them in one slot.</p></article></div>
<section class="dashboard second"><h2>When pairs stop being enough</h2>
<p class="fine">Now test behavior. Each switch sets one symbol in a four-symbol part. Symbol 6 stays fixed. Every individual option and every pair appears in a working part. Only one of the eight combinations fails.</p>
<div class="opts" id="options"></div><div id="outcome" aria-live="polite"></div>
<p class="fine">The machine needed a new question. Are 0, 5 and 7 all present at once? The answer separates the failed combination from all seven working alternatives.</p></section>
<p class="fine"><a href="README.md">Findings</a> · <a href="METHOD.md">Proof and reproduction</a> · <a href="probes.json">Probe record</a></p>
</main><script>
const data=DATA,el=id=>document.getElementById(id);
let scheme=0,row=0,n=0,choice=[0,0,0];
const names='ABCD',pretty=xs=>xs.join('  ·  ');
function paint(){
 const live=n?data.trials[n-1].left:[0,1,2,3],rec=data.records[row],next=data.trials[n];
 Array.from(el('schemes').children).forEach((b,i)=>{b.setAttribute('aria-pressed',String(i===scheme));b.disabled=!live.includes(i)});
 el('source').textContent='Example '+(row+1)+' of '+data.records.length;el('record').textContent=pretty(rec);
 el('rail').innerHTML=data.systems[scheme].map((j,i)=>'<div class="cell row"><small>Group '+(i+1)+'</small><div class="tokens">'+data.questions[j].map(k=>'<span class="'+(rec.includes(k)?'on ':'')+(next?.pair.includes(k)?'test':'')+'">'+k+'</span>').join('')+'</div></div>').join('');
 const last=n?data.trials[n-1]:null;
 el('caption').textContent=(last?'Yes. '+last.pair.join(' and ')+' can coexist. ':'')+(next?'Can '+next.pair.join(' and ')+' occupy different slots in the same machine?':'Grouping D recovers the original slots for the 28 observed symbols.');
 el('run').disabled=!next;
 el('run').textContent=next?'Test '+next.pair.join(' and '):'Tests complete';
 el('left').textContent=live.length+(live.length===1?' grouping remains':' groupings remain')+' · '+live.map(k=>names[k]).join(', ');
}
function triple(){
 const values=data.keys.map((a,i)=>a[choice[i]]).concat(6).sort((a,b)=>a-b);
 const valid=data.positive.some(p=>p.join()==values.join());
 el('options').innerHTML=data.keys.map((pair,i)=>'<div class="segments" role="group" aria-label="Choice '+(i+1)+'">'+pair.map((v,k)=>'<button aria-pressed="'+(k===choice[i])+'" onclick="setOption('+i+','+k+')">'+v+'</button>').join('')+'</div>').join('')+'<small>+ 6</small>';
 el('outcome').textContent=pretty(values)+'   '+(valid?'works':'fails');
 el('outcome').className=valid?'good':'bad'
}
function setOption(i,k){choice[i]=k;triple()}
Array.from(el('schemes').children).forEach((b,i)=>b.onclick=()=>{scheme=i;paint()});
el('sample').onclick=()=>{row=(row+1)%data.records.length;paint()};
el('run').onclick=()=>{const p=data.trials[n++];if(!p.left.includes(scheme))scheme=p.left[0];paint()};
el('reset').onclick=()=>{scheme=row=n=0;paint()};paint();triple()
</script></body></html>
"""
(base/'experiment.html').write_text(html.replace('const data=DATA,','const data='+json.dumps(content,separators=(',',':'))+','))
