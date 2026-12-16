"""Generate an offline replay from the actual learned machine and independent test fixture."""
from clocks import *
m=get('clock-programs.json')['7']
machine=m['program']
test=get('clock-results.json')[0]['actual'][0]['probe']
source,permutation=make(7)
S=m['site_ids'];R=[i for i in range(4) if i not in S]
def splitraw(w):return [w[i] for i in S],[w[j] for j in R]
pairs=sorted(set(tuple(splitraw(x)[0]) for x in source))
ports=machine['settings']
def key(x):return json.dumps(x,separators=(',',':'))
reference=[[None]*len(ports) for x in pairs]
for a,b in source.items():
    i,j=splitraw(a);x,y=splitraw(b)
    reference[pairs.index(tuple(i))][ports.index(j)]=[pairs.index(tuple(x)),ports.index(y)]
view=dict(source=reference,other=[[ports.index(y) for y in row] for row in machine['external']],q=machine['successors'],p=test['index'])
page="""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>How the replacement takes over · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;color:#142e31;background:#f8f8f2;font:16px/1.5 system-ui,sans-serif}
main{max-width:1080px;margin:auto;padding:28px 30px}header{font:600 12px monospace;letter-spacing:1.55px;display:flex;justify-content:space-between;color:#306456;border-bottom:1px solid #bfccc6;padding-bottom:14px}
h1{font:normal clamp(31px,5vw,47px)/1.07 Georgia,serif;letter-spacing:-.8px;margin:26px 0 10px}p{margin:8px 0 18px;max-width:850px}
section{display:grid;grid-template-columns:1fr 1.4fr;gap:32px;padding:24px;border:1px solid #c7d4ce;border-radius:12px;background:white}
h2{font-size:13px;font-weight:650;letter-spacing:1px;text-transform:uppercase;margin:0 0 12px}small{display:block;color:#546861;font-size:13px;margin:8px 0}
#board{display:grid;grid-template-columns:repeat(7,1fr);gap:5px;width:min(100%,327px);margin-top:7px}
button{color:#16463f;border:1px solid #9db9af;background:white;border-radius:7px;cursor:pointer;font:550 14px system-ui;padding:9px 13px}button:hover{background:#e5f1ee}button:disabled{opacity:.5;cursor:default}
#board button{border:1px solid #d6e0db;border-radius:5px;font:13px monospace;color:#596e68;background:#f5f8f6;padding:0;aspect-ratio:1}
#board button[aria-pressed=true]{color:white;background:#194b45;border-color:#194b45}
#rows{display:grid;gap:4px} .line{display:grid;grid-template-columns:78px repeat(7,1fr);align-items:center;gap:5px;padding:3px 6px;border-radius:5px;background:#f1f5f1}
.line span{font:13px monospace;text-align:center}.line i{font:600 17px/23px system-ui;text-align:center;height:25px;border:1px solid #b5c6bf;border-radius:4px;color:#0f554a;background:white}
.line i.special{background:#db703f;color:white;border-color:#db703f}.line i.normal{background:#166a61;color:white;border-color:#166a61}
.line.off{opacity:.22}.line.on{background:#d6e9db}
#observed{margin:0 0 10px}.muted{color:#637b72}
#controls{margin-top:17px;display:flex;align-items:center;gap:7px;flex-wrap:wrap}
#take{background:#154f47;color:white;border-color:#154f47}
#message{font-size:16px;flex:1;min-width:170px;font-weight:600}
#result{margin:14px 0 0;border-top:1px solid #bdcfc6;padding:12px 0 4px;line-height:1.5}
@media(max-width:780px){main{padding:18px}section{grid-template-columns:1fr;gap:14px;padding:15px}#board{width:245px}#message{flex-basis:100%}.line{gap:3px;grid-template-columns:56px repeat(7,1fr)}.line span{font-size:11px}}
</style>
<main><header><span>NIETSLOV</span><span>INTERACTIVE REPLAY</span></header>
<h1>What can the machine safely forget?</h1>
<p>Choose one of 49 hidden states. The replacement can see only how another component responds. Seven observations always suffice to identify which of nine behaviors it must reproduce.</p>
<section><div><h2>Original device · 49 states</h2><div id="board" aria-label="Hidden starting state"></div>
<small>The numbers are display labels. Only the simulator receives your choice.</small></div>
<div><h2>Replacement · 9 possible behaviors</h2>
<div id="observed"></div><div id="rows"></div>
<small>Each square represents one response to the same repeated test. Dimmed rows no longer match. The two colors label two different responses.</small>
</div></section>
<div id="controls"><div id="message" aria-live="polite"></div><button id="restart">Reset</button><button id="step">Observe one</button><button id="finish">Observe all</button><button id="take">Switch to copy</button></div>
<div id="result" aria-live="polite"></div>
<small>The solver chose the repeated test. The original and the replacement are kept separate for comparison. This page replays one experiment using its saved tables.</small></main>
<script>
const data=DATA;
const q=s=>document.getElementById(s);
const other=data.other, next=data.q, probe=data.p;
function signature(u){let h=[];for(let i=0;i<7;i++){h.push(other[u][probe]);u=next[u]}return h}
const signatures=next.map((_,i)=>signature(i)), outputs=signatures.map(h=>h[0]);
const common=outputs.find(x=>outputs.filter(y=>y===x).length>4);
const order=next.map((_,i)=>i).sort((a,b)=>{for(let k=0;k<7;k++){if(signatures[a][k]!==signatures[b][k])return signatures[a][k]===common?1:-1}return 0});
let start=0,live=0,historyShown=[],done=false;
function options(){return order.filter(i=>historyShown.every((v,k)=>signatures[i][k]===v))}
function line(name,h,cls=''){let row='<div class="line '+cls+'"><span>'+name+'</span>';for(let i=0;i<7;i++)row+=i>=h.length?'<i></i>':h[i]===common?'<i class="normal">·</i>':'<i class="special">◆</i>';return row+'</div>'}
function render(){
 const n=historyShown.length, cand=options();
 q('observed').innerHTML=line('Seen',historyShown);
 q('rows').innerHTML=order.map((i,j)=>line('R'+(j+1),signatures[i],cand.includes(i)?'on':'off')).join('');
 q('message').textContent=cand.length+' possible '+(cand.length===1?'behavior':'behaviors')+' after '+n+' of 7';
 q('step').disabled=q('finish').disabled=done||n===7;q('take').disabled=done||cand.length!==1;
 for(let [k,b] of Array.from(q('board').children).entries())b.setAttribute('aria-pressed',String(k===start));
 if(!done)q('result').textContent=cand.length===1?'One behavior remains. Switch to the replacement to test it under every outside setting.':'The remaining behaviors could still disagree later. The copy waits for another observation.';
}
function reset(s){start=s;live=s;historyShown=[];done=false;render()}
function read(){const t=data.source[live][probe];live=t[0];historyShown.push(t[1])}
q('restart').onclick=()=>reset(start);
q('step').onclick=()=>{read();render()};
q('finish').onclick=()=>{while(historyShown.length<7)read();render()};
q('take').onclick=()=>{
 let state=options()[0];for(let obs of historyShown)state=next[state];
 const future=Array.from({length:49},(_,i)=>(i*13+3)%49);
 const predictions=future.map(i=>{let y=other[state][i];state=next[state];return y});
 let ok=0;for(let j of future.keys()){let [after,answer]=data.source[live][future[j]];live=after;if(predictions[j]===answer)ok++}
 done=true;render();q('result').textContent='The copy started from the observed responses alone. It matched '+ok+' of 49 subsequent responses across all outside settings.';
};
for(let i=0;i<49;i++){let b=document.createElement('button');b.textContent=String(i+1).padStart(2,'0');b.onclick=()=>reset(i);q('board').append(b)}
reset(data.source.findIndex((_,i)=>{let u=i;for(let k=0;k<6;k++){let [z,y]=data.source[u][probe];if(y!==common)return false;u=z}return data.source[u][probe][1]!==common}));
for(let i=0;i<3;i++)read();render();
</script></html>"""
(base/'experiment.html').write_text(page.replace('const data=DATA;', 'const data='+json.dumps(view,separators=(',',':'))+';'))
