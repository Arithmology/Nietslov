"""Render the two observed phases and the causal controls from the device table."""
from lib import base,get,json
data=dict(table=get('stable.json'),obs=dict(experiment=get('returns.json')['trials'],h=get('readout.json')['h']))
html="""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>How contact becomes a probe · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f6f5f0;color:#153332;font:16px/1.49 -apple-system,BlinkMacSystemFont,"Helvetica Neue",Arial,sans-serif}
main{width:min(980px,94%);margin:26px auto 50px}header,.row,.actions,.segments,.pair,.rail,.cell,.opts{display:flex;align-items:center}header,.row,.actions{justify-content:space-between;gap:14px}header{font-weight:600;letter-spacing:1.55px;font-size:12px;text-transform:uppercase;color:#43645f;border-bottom:1px solid #c8d1c9;padding:5px 0 13px}
h1{font:normal clamp(31px,5.2vw,50px)/1.08 Georgia,serif;letter-spacing:-1.6px;margin:27px 0 10px}p{margin:8px 0}main>p{max-width:870px;color:#425b56}.dashboard{margin:21px 0 18px;border:1px solid #cdd6ca;background:white;border-radius:16px;box-shadow:0 10px 24px #143b3110;overflow:hidden}
.choices{padding:16px 21px;border-bottom:1px solid #dfE6dd}.row b{font-size:14px}.segments{background:#eff2ed;border-radius:9px;padding:3px;gap:2px;flex-wrap:wrap}
button{color:#22403c;font:600 14px/1.25 -apple-system,BlinkMacSystemFont,Arial,sans-serif;white-space:nowrap;border-radius:7px;cursor:pointer;background:transparent;border:0;padding:9px 13px}button:hover{background:#deebe4}button[aria-pressed=true],button#next{background:#134a43;color:white}button:disabled{opacity:.42;cursor:default}
.scene{padding:16px 22px 19px;background:#fcfcf8}.rail{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin:7px 0 3px}.cell{flex-direction:column;justify-content:center;gap:5px;border:1px solid #cfdcd5;flex:1;background:white;padding:10px 0;border-radius:10px}.cell.active{border:2px solid #248464;background:#f2fbf6;padding:9px 0}
.cell b{font:22px ui-monospace,Menlo,monospace;background:#16614f;width:41px;text-align:center;padding:7px 0;border-radius:7px;color:white}.cell b.partner{background:#dce7e1;color:#154238}.cell b.change{background:#a4421e;color:white}.cell small{font-size:12px}.tokens{display:flex;gap:8px;align-items:center;justify-content:center}
#caption{margin:15px 0 0;min-height:44px;font-size:15px}.actions{padding:13px 22px;border-top:1px solid #e1e6dd;flex-wrap:wrap}.actions button{border:1px solid #cdd6ca;margin-right:5px}.actions small,small{color:#526960}.pair{align-items:stretch;gap:20px}.pair article{flex:1;border-top:2px solid #497a6a;padding:13px 8px 10px 0}h2{font-size:17px;margin:0 0 6px}article p,.fine{font-size:14px;color:#425b56}.fine{margin-top:13px}a{color:#155d4d}
.second{padding:20px 24px}.opts{gap:16px;flex-wrap:wrap;margin:15px 0}.lane{margin-top:15px;color:#42615b;font-size:13px;font-weight:600}#scale{display:grid;grid-template-columns:repeat(7,1fr);gap:6px;margin:11px 0}.level{background:#edf1eb;border-radius:8px;padding:6px 0;text-align:center;display:grid;gap:1px}.level strong{font:20px ui-monospace,Menlo,monospace}.level.hit{background:#16614f;color:white}.level.hit small{color:white}.level[aria-pressed=true]{outline:2px solid #16614f;outline-offset:2px}.level:hover{box-shadow:inset 0 0 0 2px #c38939}#arithmetic{font:17px ui-monospace,Menlo,monospace;color:#145545}.legend{display:flex;gap:16px;font-size:13px}.legend b:before{content:'';display:inline-block;width:10px;height:10px;background:#16614f;margin-right:6px}.legend b:nth-child(2):before{background:#dce7e1}.legend b:nth-child(3):before{background:#a4421e}
@media(max-width:720px){.row{align-items:flex-start;flex-direction:column;gap:7px}.choices,.actions,.second{padding:12px}.segments button,.actions button{padding:8px 9px;font-size:12px}.scene{padding:13px 3%}.rail{gap:4px}.cell b{width:24px;padding:5px 0;font-size:17px}.tokens{gap:3px;font-size:11px}.cell small{font-size:10px}.legend{gap:8px;font-size:11px;flex-wrap:wrap}header{font-size:10px}h1{letter-spacing:-.7px}.opts{gap:7px}.pair{flex-direction:column;gap:4px}#arithmetic{font-size:14px}}
</style></head>
<body><main><header><span>Nietslov &nbsp; / &nbsp; Experiment 09</span><span>16 December 2026</span></header>
<h1>How contact becomes a probe</h1>
<p>Two identical parts update each other. These are two moments in the same 18-step cycle. The first part starts at A both times. Its partner starts at E or G. Initially, it cannot tell them apart.</p>
<section class="dashboard">
<div class="choices row"><b>Signal from the first part</b><div class="segments" role="group" aria-label="Connection control" id="modes"><button>Intact</button><button>Block step 2</button><button>Hold at A</button></div></div>
<div class="scene">
<div class="legend"><b>First part</b><b>Partner</b><b>Different replies</b></div>
<div id="traces"></div><div id="caption" aria-live="polite"></div></div>
<div class="actions"><div><button id="restart">Restart</button><button id="prev">Back</button><button id="next">Next step</button></div><small id="meter"></small></div>
</section>
<div class="pair"><article><h2>The first contact prepares the next one</h2><p>E and G have exactly the same immediate effect. Both turn A into D. D acts back on its partner and turns E into B or G into C. On the following update B and C produce distinct replies.</p></article>
<article><h2>Break the return path</h2><p>Hold the first part’s outgoing signal at A and its partner stays at E or G. Both situations now produce the same history for the first part forever. This control is an external intervention.</p></article></div>
<section class="dashboard second"><h2>Where addition appears</h2>
<p class="fine">The rule table contains only letters. Repeated contact with B visits every state and returns to the start. C moves two places around that same circle. Select any starting state to test the two paths.</p>
<div id="scale"></div><div class="opts"><div class="segments" role="group" aria-label="Combination" id="comb"><button>Two contacts with B</button><button>One contact with C</button></div><div id="arithmetic"></div></div>
<p class="fine">Both paths reach the same local state. Their partners can differ. The two paths from F occur in the cycle. Other starts test the reconstructed table under the assumption that a sequence restoring one state restores them all.</p></section>
<p class="fine"><a href="README.md">Findings</a> · <a href="METHOD.md">Proof and reproduction</a> · <a href="stable.json">Run table</a></p>
</main><script>
const data=DATA,el=id=>document.getElementById(id);
let mode=0,n=3,combination=0,start='F';
function fill(id,k){Array.from(el(id).children).forEach((b,i)=>b.setAttribute('aria-pressed',String(i===k)))}
function paint(){
 fill('modes',mode);
 const trials=data.obs.experiment[['normal','delay','cut'][mode]];
 el('traces').innerHTML=trials.map((trace,i)=>'<div class="lane">Partner starts at '+trace[0][1]+'</div><div class="rail">'+trace.slice(0,4).map((w,j)=>'<div class="cell '+(j===n?'active':'')+'"><small>'+(j?'Step '+j:'Start')+'</small><div class="tokens">'+(j<=n?'<b class="'+(j===3&&!mode?'change':'')+'">'+w[0]+'</b>↔<b class="partner">'+w[1]+'</b>':'<b class="partner">·</b>↔<b class="partner">·</b>')+'</div></div>').join('')+'</div>').join('');
 const text=['The first part is in exactly the same state in both situations.','Both partners give the same response. The first part is now in D, so the next outgoing signal changes.',mode?'A is transmitted instead of D. The two partners stay at E and G.':'D has changed the partners to B and C. The first part is still at F in both situations.',mode?'Both replies take the first part to E. The distinction has been lost at this step.':'The first part now reaches D in one case and A in the other. The difference changes what it sends next.'];
 el('caption').textContent=text[n];el('meter').textContent='Step '+n+' of 3';
 el('prev').disabled=n===0;el('next').disabled=n===3;
}
function scale(){
 fill('comb',combination);const h=data.obs.h;let a=[start];for(const s of combination?'C':'BB')a.push(data.table[a.at(-1)][s]);
 el('scale').innerHTML=Object.keys(h).sort((a,b)=>h[a]-h[b]).map(s=>'<button aria-label="Start at '+s+'" aria-pressed="'+(s===start)+'" class="level '+(a.includes(s)?'hit':'')+'"><strong>'+s+'</strong><small>'+h[s]+'</small></button>').join('');
 Array.from(el('scale').children).forEach((b,i)=>b.onclick=()=>{start=Object.keys(h).find(k=>h[k]===i);scale()});
 el('arithmetic').textContent=a.join(' → ')+'   ('+a.map(s=>h[s]).join(' → ')+')'
}
Array.from(el('modes').children).forEach((b,i)=>b.onclick=()=>{mode=i;paint()});
Array.from(el('comb').children).forEach((b,i)=>b.onclick=()=>{combination=i;scale()});
el('next').onclick=()=>{n++;paint()};el('prev').onclick=()=>{n--;paint()};el('restart').onclick=()=>{n=0;paint()};paint();scale();
</script></body></html>
"""
(base/'experiment.html').write_text(html.replace('const data=DATA,','const data='+json.dumps(data,separators=(',',':'))+','))
