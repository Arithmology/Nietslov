"""Show which alternatives each individual state and each change can distinguish."""
from lib import base,get,json
styles=(base/'experiment.html').read_text().split('<style>')[1].split('</style>')[0]
payload=dict(T=get('compact.json'),results=get('change.json'))
doc="""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>The record is in the change · Nietslov</title><style>
STYLES
.explain{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;margin:9px 0}.explain>div{border:1px solid #dfe6dd;padding:11px 15px;border-radius:10px}.explain .answer{background:#e8f4eb;border-color:#95b9a2}
.explain b{font:23px Georgia,serif;display:block;margin:4px 0}.explain small{display:block;color:#385753}.cards{margin-bottom:13px}.history{border-top:0}.band{padding:14px 21px 16px}.band p{font-size:14px;margin:3px 0}.scene{padding-bottom:10px}#caption{min-height:0}#phase{font-size:22px;margin-top:8px}.trailtext{color:#597064;font-size:13px}
@media(max-width:680px){.explain{gap:4px}.explain>div{padding:7px}.explain b{font-size:19px}.explain small{font-size:12px}.band{padding:10px}.controls{gap:8px}.keys{gap:4px}}
</style></head>
<body><main><header><span>Nietslov &nbsp; / &nbsp; Experiment 10</span><span>16 December 2026</span></header>
<h1>The record is in the change</h1>
<p>Either part can try to update at any moment. Only one can change. Each time it does, it gives the other part the opportunity to act. There is no clock and no flag to check.</p>
<section class="dashboard">
<div class="row choices"><div class="keys"><b>Initial input</b><div class="segments" role="group" aria-label="Initial input" id="sources"><button>A</button><button>B</button><button>C</button><button>D</button></div></div>
<div class="keys"><button id="restart">From start</button><button id="first">First full change</button></div></div>
<div class="scene">
<div class="row"><span class="tag">Current pair</span><small id="meter"></small></div>
<div class="cards"><div class="token" id="card0"><span class="letter" id="v0"></span><div><b id="who0"></b><small id="msg0"></small></div></div><div class="token" id="card1"><span class="letter" id="v1"></span><div><b id="who1"></b><small id="msg1"></small></div></div></div>
<p id="caption" aria-live="polite"></p>
<div id="trail" class="trace"></div></div>
<div class="controls"><div class="keys"><button id="x" class="dark">Try X</button><button id="y" class="dark">Try Y</button><button id="both">Try both</button><button id="stall">Try X × 100</button></div><small id="idle"></small></div>
<div class="band"><div class="tag">Last change · outside analysis</div>
<h2 id="phase"></h2>
<div class="explain"><div><small>Before alone</small><b id="u"></b><small id="uOptions"></small></div><div><small>After alone</small><b id="v"></b><small id="vOptions"></small></div><div class="answer"><small>Both endpoints</small><b id="bothEnds"></b><small id="result"></small></div></div>
<p id="infer"></p></div></section>
<div class="method"><article><h2>Try delaying the next action</h2><p>Press the 100-attempt button. The part that just changed cannot change again yet. Let the other part respond. It consumes the information and makes the next change possible.</p></article><article><h2>Where timing stops mattering</h2><p>Each letter occurs in two of the four repeating patterns. Each change belongs to just one. The first move from H prepares the system. From then on, every change identifies the input.</p></article></div>
<footer><span><a href="README.md">Findings</a> &nbsp; · &nbsp; <a href="METHOD.md">Proof and reproduction</a></span><a href="experiment.html">Try breaking the larger system</a></footer>
</main><script>
const {T,results}=DATA,el=id=>document.getElementById(id);
let source='A',pair,n,total,path,last;
function step(w){
 const [x,y]=pair;
 const next=(w.includes('X')?T[x][y]:x)+(w.includes('Y')?T[y][x]:y);
 total++;
 if(next===pair)return;
 const i=next[0]!==pair[0]?0:1;
 last=['XY'[i],pair[i],next[i]];pair=next;n++;
 path.push(pair);if(path.length>9)path.shift();
}
function reset(load){
 pair='H'+source;n=total=0;last=null;path=[pair];
 if(load){step('XY');step('XY')}
 render()
}
function render(){
 Array.from(el('sources').children).forEach((q,i)=>q.setAttribute('aria-pressed',String('ABCD'[i]===source)));
 let enabled;
 for(let i=0;i<2;i++){
  const a=pair[i],b=T[a][pair[1-i]],name='XY'[i];
  el('card'+i).className='token'+(a===b?'':' stored');
  el('v'+i).textContent=a;
  el('who'+i).textContent=name+(a===b?' waits':' can change');
  el('msg'+i).textContent=a===b?'An attempt leaves '+a+' unchanged.':'An attempt changes '+a+' to '+b+'.';
  if(a!==b)enabled=i
 }
 const active='XY'[enabled],waiting='YX'[enabled];
 el('caption').textContent='Trying both has exactly the same effect as trying '+active+' alone.';
 el('stall').textContent='Try '+waiting+' × 100';el('stall').onclick=()=>{for(let i=0;i<100;i++)step(waiting);render()};
 el('trail').innerHTML=path.map(p=>'<span>'+p+'</span>').join('<i>→</i>');
 el('idle').textContent=(total-n)+' unchanged';
 el('meter').textContent=total+(total===1?' attempt':' attempts')+' · '+n+(n===1?' change':' changes');
 const [actor,u,v]=last||['','–','–'],key=[u,v].sort().join(''),answer=results.decoding[key];
 el('phase').textContent=last?actor+' changed from '+u+' to '+v:'No change yet';
 for(const [k,val] of [['u',u],['v',v]]){
  el(k).textContent=val;
  el(k+'Options').textContent=val==='H'?'All four inputs':val==='–'?'Waiting':'Input '+results.snapshot[val].join(' or ')
 }
 el('bothEnds').textContent=last?u+' ↔ '+v:'–';
 el('result').textContent=answer?'Only input '+answer[0]:last?'Input '+results.snapshot[v].join(' or '):'Waiting';
 el('infer').textContent=answer?'Only input '+answer[0]+' produces this change. Its partner must have been in '+answer[1]+'. The machine uses neither the history nor this analysis.':last?'The starting move alone is still ambiguous. Try X once more.':'The input is in Y. Try either part, or both.';
}
Array.from(el('sources').children).forEach((b,i)=>b.onclick=()=>{source='ABCD'[i];reset(true)});
for(const [id,w] of [['x','X'],['y','Y'],['both','XY']])el(id).onclick=()=>{step(w);render()};
el('restart').onclick=()=>reset(false);el('first').onclick=()=>reset(true);reset(true)
</script></body></html>
"""
(base/'change.html').write_text(doc.replace('STYLES',styles).replace('const {T,results}=DATA,','const {T,results}='+json.dumps(payload,separators=(',',':'))+','))
