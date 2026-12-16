"""A local counterfactual viewer. Each choice reuses one observed micro-model snapshot."""
from lib import base,get,json
r=next(row for row in get('direct.json')if row['m']==16)
assert r['triples'][0]==[0,1,4] and r['trial']==0 and r['epoch']==56000
series=[dict(m=row['m'],n=row['total']['samples'],structure=row['total'].get('structure',0),
             prior=row['total'].get('prior',0),runs=sum('prior'in t for t in row['trials'])) for row in get('response.json')]
doc=r'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Where a response comes from · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f4f4ed;color:#172e2e;font:16px/1.49 system-ui,sans-serif}
main{width:min(980px,94%);margin:28px auto 44px}header,.row,.foot,.key{display:flex;align-items:center;justify-content:space-between;gap:14px;flex-wrap:wrap}
header,.small{font:600 11px/1.4 ui-monospace,monospace;text-transform:uppercase;letter-spacing:1.45px;color:#49635e}
header{padding-bottom:12px;border-bottom:1px solid #becdc4}
h1,h2,.num{font-family:Georgia,serif;font-weight:400;line-height:1.1}h1{font-size:clamp(34px,5vw,55px);letter-spacing:-.04em;margin:23px 0 10px}
h2{font-size:27px;margin:6px 0 10px}p{margin:6px 0 13px}.intro{max-width:790px;color:#415454;font-size:17px}
.card{background:#fffefa;border:1px solid #d5dad1;border-radius:16px;margin-top:19px;overflow:hidden}
.grid{display:grid;grid-template-columns:1.04fr 1fr}.pane{padding:21px 24px}.scene{background:#e8eee8;padding:20px;display:flex;flex-direction:column;justify-content:space-between}
button,select{font:inherit;color:inherit;background:#fffefa;border:1px solid #c6d1c9;border-radius:7px;padding:7px 10px;cursor:pointer}
button:hover,select:hover{border-color:#12665a}button[aria-pressed=true]{color:white;background:#154c45;border-color:#154c45}
#keys{display:grid;grid-template-columns:repeat(3,1fr);gap:5px;margin:12px 0 16px}
#keys button{font:500 15px ui-monospace,monospace;padding:7px 0}
.key,.hint,.foot{font-size:13px;color:#48615c}.key{justify-content:center;gap:20px}.key b{display:inline-block;width:17px;height:4px;vertical-align:middle;border-radius:4px;margin-right:5px}
#map{display:block;width:100%;margin:auto;max-height:348px}.rule{border-top:1px solid #dbe1da;padding-top:12px}
#answer{font-size:16px;min-height:84px}#answer strong{color:#006953}code,select{font:14px ui-monospace,monospace}code{color:#175449}
#equation{background:#edf4ee;padding:10px 12px;border-radius:7px;font:15px/1.55 ui-monospace,monospace}
#equation small{font:13px system-ui;display:block;margin-top:3px}
#result{padding:14px 23px;background:#1a403b;color:#f5fff7;font-size:14px}#result strong{color:#c4efc6}
.bar{margin:15px 0;display:grid;gap:15px;grid-template-columns:1fr 1fr 1fr}
.num{font-size:32px;margin:4px 0}progress{appearance:none;display:block;width:100%;height:6px;border:none;border-radius:5px;overflow:hidden;color:#137460;background:#e8ede7;margin-top:9px}
progress::-webkit-progress-bar{background:#e8ede7}progress::-webkit-progress-value{background:#137460}
progress::-moz-progress-bar{background:#137460}
.foot{margin-top:16px}a{color:#006653}label{font-size:14px}
@media(max-width:740px){.grid{grid-template-columns:1fr}.scene{padding:14px}.pane{padding:16px}#map{height:275px}.num{font-size:24px}.bar{gap:9px}.bar .hint{font-size:12px}.small{font-size:10px}h2{font-size:24px}.key{gap:10px}.intro{font-size:16px}#answer{min-height:0}#keys button{font-size:14px}}
</style></head>
<body><main>
<header><span>Nietslov &nbsp; / &nbsp; Experiment 11</span><span>16 December 2026</span></header>
<h1>Where a response comes from</h1>
<p class="intro">Six sites began with empty connections. A transfer left a trace that only its reverse could erase. When we tried each possible transfer in the same snapshot, four groups of three revealed themselves.</p>
<section class="card"><div class="grid">
<div class="scene"><div class="row"><span class="small">Run 1 &nbsp; / &nbsp; Step 56,000</span><label>Labels <select id="labels"><option value="number">Sites</option><option value="bits">Binary</option><option value="prior">Earlier table</option></select></label></div>
<svg id="map" viewBox="0 0 400 346" role="img" aria-label="Six sites with the selected transfer and the other affected connections"></svg>
<div class="key"><span><b style="background:#bf5624"></b>Transfer tried</span><span><b style="background:#087562"></b>Rate increased</span></div></div>
<div class="pane"><div class="small">15 possible transfers</div><h2>Choose one move</h2>
<div class="hint">Each choice starts from the same observed state. The first four rows show the four groups. The last row shows three isolated links.</div>
<div id="keys"></div>
<div class="rule" aria-live="polite"><div id="answer"></div><div id="equation"></div></div>
</div></div>
<div id="result"></div></section>
<section class="card pane"><div class="row"><div><div class="small">Independent simulation runs</div><h2>How often does this happen?</h2></div>
<label>States per half-full bin &nbsp;<select id="marks"></select></label></div>
<div class="bar" id="stats" aria-live="polite"></div>
<div class="hint rule">Each setting has 48 runs with 250 regularly spaced observations per run. Nearby observations can be correlated. The earlier table matches up to renaming its six recurring states. Its startup step is excluded.</div></section>
<div class="foot"><span>Model results · 256 material types · All allowed microscopic moves have equal rates</span><span><a href="README.md">Findings</a> &nbsp; <a href="METHOD.md">Method</a> &nbsp; <a href="direct.json">Data</a></span></div>
</main><script>
const data=DATA, series=SERIES, $=id=>document.getElementById(id);
const E=data.events, order=[...data.components.filter(g=>g.length===3).flat(),...data.components.filter(g=>g.length===1).flat()];
const coords=[[200,28],[28,317],[148,178],[200,268],[372,317],[252,178]];
let sel=0;
const bits=i=>data.addresses[i].toString(2).padStart(3,"0");
const nameOf=i=>$("labels").value==="bits"?bits(i):$("labels").value==="prior"?"ABCDUV"[data.relabel.indexOf(i)]:i;
const move=(a,b)=>nameOf(a)+" → "+nameOf(b);
function arrow(i,ink,width){
 const e=E[i],[x,y]=coords[e.src],[a,b]=coords[e.dst],l=Math.hypot(a-x,b-y),ux=(a-x)/l,uy=(b-y)/l;
 const t=a-26*ux,v=b-26*uy;
 return '<path d="M'+(x+26*ux)+' '+(y+26*uy)+' L'+(t-8*ux)+' '+(v-8*uy)+'" stroke="'+ink+'" stroke-width="'+width+'"/>'+
 '<path d="M'+t+' '+v+' l'+(-12*ux-6*uy)+' '+(-12*uy+6*ux)+' l'+(12*uy)+' '+(-12*ux)+' Z" fill="'+ink+'"/>';
}
function draw(){
 const e=E[sel],j=e.dst,i=e.src,group=data.components.find(t=>t.includes(sel)),active=group.length===3;
 let svg="";
 for(let k of order.slice(0,12))if(!group.includes(k))svg+=arrow(k,"#bfcdc4",1.7);
 for(let k of group)if(k!==sel)svg+=arrow(k,"#087562",4);
 svg+=arrow(sel,"#bf5624",4);
 coords.forEach(([x,y],v)=>{
  const fill=v===j||v===i?"#fee4cc":data.table[j][i]===v?"#a8e1cd":"#fffefa";
  svg+='<circle cx="'+x+'" cy="'+y+'" r="23" fill="'+fill+'" stroke="#54796d" stroke-width="1.5"/><text x="'+x+'" y="'+(y+5)+'" text-anchor="middle" font-family="monospace" font-size="16" fill="#133b33">'+nameOf(v)+'</text>';
 });
 $("map").innerHTML=svg;
 $("keys").innerHTML=order.map(k=>'<button aria-pressed="'+(k===sel)+'" data-k="'+k+'" title="'+move(E[k].src,E[k].dst)+'">'+nameOf(E[k].src)+'→'+nameOf(E[k].dst)+'</button>').join("");
 const z=data.table[j][i];
 $("answer").innerHTML=active?'<b>'+move(i,j)+'</b> raises the rate of both <strong>'+move(j,z)+'</strong> and <strong>'+move(z,i)+'</strong> from 1 to 16. No other connection changes its rates.':'<b>'+move(i,j)+'</b> changes no rate on another connection. Its own reverse becomes possible.';
 $("equation").innerHTML=bits(i)+' XOR '+bits(j)+' = '+(data.addresses[i]^data.addresses[j]).toString(2).padStart(3,"0")+'<small>'+(active?'The third site is '+nameOf(z)+'. Binary addresses were assigned after the run.':'No site has address 111. All three isolated pairs give this result.')+'</small>';
 $("result").innerHTML=active?'The earlier rule replaces <strong>'+nameOf(j)+'</strong> with <strong>'+nameOf(z)+'</strong> when paired with <strong>'+nameOf(i)+'</strong>. Here the same third site appears in both responses. The reverse move has rate 256, so a response is possible without being guaranteed.':'The earlier rule leaves this pair unchanged. Each site belongs to two triples, but these two sites share none.';
}
function stats(){
 const t=series.find(t=>t.m===Number($("marks").value));
 $("stats").innerHTML=[[t.structure,t.n,"Samples with four triples"],[t.prior,t.n,"Samples matching earlier table"],[t.runs,48,"Runs with at least one match"]].map(([x,y,l])=>'<div><div class="num">'+x.toLocaleString("en-US")+' <span class="hint">/ '+y.toLocaleString("en-US")+'</span></div><div class="hint">'+l+'</div><progress aria-label="'+l+'" value="'+x+'" max="'+y+'"></progress></div>').join("");
}
$("keys").addEventListener("click",event=>{const b=event.target.closest("button");if(b){sel=Number(b.dataset.k);draw();$("keys").querySelector('[aria-pressed="true"]').focus({preventScroll:true});}});
$("labels").onchange=draw;
$("marks").innerHTML=series.map(t=>'<option>'+t.m+'</option>').join("");
$("marks").value="16";$("marks").onchange=stats;
draw();stats();
</script></body></html>'''
(base/'experiment.html').write_text(doc.replace('DATA',json.dumps(r,separators=(',',':'))).replace('SERIES',json.dumps(series,separators=(',',':'))))
