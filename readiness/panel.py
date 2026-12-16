"""A local interactive view of the same table. All names and counts are diagnostics."""
from lib import base,get,json
data=dict(table=get('extended.json'),entries=get('entry.json')['entry'])
html="""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>When the record can be used · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;color:#153332;background:#f6f5f0;font:16px/1.49 -apple-system,BlinkMacSystemFont,"Helvetica Neue",Arial,sans-serif}
main{width:min(980px,94%);margin:26px auto 42px}header,.row,.keys,.segments,.cards,.controls,.token,.trace,footer,.method{display:flex;align-items:center}header,footer,.row,.controls{justify-content:space-between;gap:14px}
header{color:#43645f;border-bottom:1px solid #c8d1c9;padding:5px 0 13px}header,.tag{font-size:12px;letter-spacing:1.55px;font-weight:600;text-transform:uppercase}
h1{font:normal clamp(31px,5.2vw,50px)/1.08 Georgia,serif;letter-spacing:-1.6px;margin:27px 0 10px}p{margin:8px 0}main>p{max-width:855px;color:#425b56}.dashboard{margin:20px 0 16px;border:1px solid #cdd6ca;background:white;border-radius:16px;box-shadow:0 10px 24px #143b3110;overflow:hidden}
.choices,.controls{padding:15px 20px}.choices,.controls{flex-wrap:wrap;border-bottom:1px solid #dfe6dd}.row b,.controls b{font-size:14px}.segments{background:#eff2ed;border-radius:9px;padding:3px;gap:2px;flex-wrap:wrap}
button{color:#22403c;font:600 14px/1.25 -apple-system,BlinkMacSystemFont,Arial,sans-serif;white-space:nowrap;border-radius:7px;cursor:pointer;background:transparent;border:0;padding:9px 13px}button:hover{background:#deebe4}button[aria-pressed=true],button.dark{background:#134a43;color:white}button.dark:hover{background:#246256}
.keys{gap:7px;flex-wrap:wrap}.keys button{border:1px solid #cdd6ca}.scene{padding:18px 22px 14px;background:#fcfcf8;border-bottom:1px solid #dfe6dd}
.cards{align-items:stretch;gap:15px;margin-top:8px}.token{flex:1;background:white;border:1px solid #cfdcd5;gap:17px;padding:15px;border-radius:11px}.token.stored{border-color:#bd9261;background:#fffbf3}
.letter{display:block;color:white;text-align:center;width:61px;height:63px;font:38px/63px ui-monospace,Menlo,monospace;background:#16614f;border-radius:10px;flex-shrink:0}.stored .letter{background:#a4421e}.token div b{display:block;margin-bottom:3px;font-size:15px}.token small{display:block}
small,.fine{color:#526960;font-size:13px}.tag{color:#47706a}#phase{font:normal 26px/1.15 Georgia,serif;margin:17px 0 6px}#caption{font-size:15px;min-height:44px;margin:0}.trace{gap:7px;flex-wrap:wrap;margin:11px 0 3px}.trace span{letter-spacing:3px;background:#eff2ed;padding:6px 9px 6px 12px;border-radius:7px;font:16px ui-monospace,Menlo,monospace}
.trace span:last-child{background:#175f52;color:white}.trace i{font-style:normal;color:#82948a}.history{padding:13px 22px 18px}.method{align-items:stretch;gap:22px;margin-top:24px}.method article{border-top:2px solid #497a6a;flex:1;padding-top:12px}h2{font-size:17px;margin:0 0 5px}article p{font-size:14px;color:#425b56;margin:5px 0}
a{color:#155d4d}footer{margin-top:19px;flex-wrap:wrap;border-top:1px solid #cdd6ca;padding-top:14px;font-size:14px}.responses{display:flex;gap:9px;justify-content:space-between;flex-wrap:wrap;margin:9px 0}.responses span{font:14px ui-monospace,monospace;border-radius:5px;padding:6px 9px;background:#e6ebe4}.responses .on{background:#175f52;color:white}
@media(max-width:720px){.choices,.controls,.scene,.history{padding:13px}.cards{gap:8px}.token{flex-direction:column;align-items:start;padding:11px;gap:9px}.letter{height:46px;width:46px;font-size:29px;line-height:46px}.token div b{font-size:14px}.token small{font-size:12px}button{padding:9px 10px;font-size:12px}.segments{gap:0}.choices{gap:10px}header,.tag{font-size:10px}.method{flex-direction:column;gap:13px}.trace{gap:5px}.trace span{font-size:14px;padding:5px 6px}.history .row{flex-wrap:wrap;gap:7px}#phase{font-size:23px}#caption{min-height:90px}footer{gap:6px}}
</style></head>
<body><main><header><span>Nietslov &nbsp; / &nbsp; Experiment 10</span><span>16 December 2026</span></header>
<h1>When the record can be used</h1>
<p>Two identical parts share one rule table. Either may attempt an update at any moment. Try updating the part that holds the record 100 times before allowing its partner to respond.</p>
<section class="dashboard">
<div class="row choices"><div class="keys"><b>Input</b><div class="segments" role="group" aria-label="Initial input" id="sources"><button>A</button><button>B</button><button>C</button><button>D</button></div></div>
<div class="segments" role="group" aria-label="Rule variant" id="variants"><button>Intact</button><button>Block use</button><button>Allow early release</button></div></div>
<div class="scene">
<div class="row"><span class="tag">Current pair</span><small id="meter"></small></div>
<div class="cards"><div class="token" id="card0"><span class="letter" id="v0"></span><div><b id="who0"></b><small id="msg0"></small></div></div><div class="token" id="card1"><span class="letter" id="v1"></span><div><b id="who1"></b><small id="msg1"></small></div></div></div>
<h2 id="phase" aria-live="polite"></h2><p id="caption"></p></div>
<div class="controls"><div class="keys"><button id="x" class="dark">Try X</button><button id="y" class="dark">Try Y</button><button id="both">Try both</button><button id="many">Try X × 100</button></div>
<div class="keys"><button id="reset">From start</button><button id="first">First record</button></div></div>
<div class="history"><div class="row"><b>Changes only</b><small id="log"></small></div><div id="trail" class="trace"></div></div>
</section>
<div class="method"><article><h2>Which input did the action use?</h2>
<p>Each input produces a different change in the receiving part. Its final letter alone leaves two inputs possible.</p>
<div class="responses" id="receipts"></div><p id="evidence"></p></article>
<article><h2>Try to lose the record</h2><p>Choose <b>Allow early release</b> and try X before Y. The record can disappear unused. Choose <b>Block use</b> and neither part can move past the handoff.</p><p>Only the rule table drives the parts. The names, counts and explanations here are measurements we make from outside.</p></article></div>
<footer><span><a href="README.md">Findings</a> &nbsp; · &nbsp; <a href="METHOD.md">Proof and reproduction</a></span><a href="extended.json">Inspect the ten-state rule table</a></footer>
</main><script>
const data=DATA,el=id=>document.getElementById(id);
let input='A',mode=0,T,pair,attempts,used,lost,path,last,changes;
const names=['X','Y'],codes='KLMN',has=p=>[...p].some(v=>codes.includes(v));
function configure(){
 T=JSON.parse(JSON.stringify(data.table));
 for(const {record:r,arrival:[a,b]} of Object.values(data.entries)){
  if(mode===1)T[b][r]=b;
  if(mode===2)T[r][b]=a;
 }
}
function init(full=true){
 configure();pair='H'+input;path=[pair];attempts=changes=used=lost=0;last='No use yet';
 if(full){for(let i=0;i<8&&!has(pair);i++)attempt('XY')}
 draw()
}
function attempt(which){
 const [x,y]=pair;
 const next=(which.includes('X')?T[x][y]:x)+(which.includes('Y')?T[y][x]:y);
 attempts++;
 if(next===pair)return;
 changes++;
 const changed=[0,1].filter(j=>next[j]!==pair[j]);
 const j=changed.find(i=>'CD'.includes(pair[i])&&codes.includes(pair[1-i]));
 if(j!==undefined){used++;last=names[j]+' changed from '+pair[j]+' to '+next[j]}
 if(has(pair)&&!has(next)&&j===undefined&&[...pair].some(u=>'CD'.includes(u)))lost++;
 pair=next;path.push(pair);if(path.length>9)path.shift()
}
function draw(){
 const {record:r,arrival:[a,b]}=data.entries[input];
 for(const [id,index] of [['sources','ABCD'.indexOf(input)],['variants',mode]])
  Array.from(el(id).children).forEach((q,i)=>q.setAttribute('aria-pressed',String(i===index)));
 const holder=pair.indexOf(r);
 let title='The parts are assembling the record';
 let desc='Only one update can change this pair. Trying both together produces exactly the same change.';
 if(holder>=0){
  const h=names[holder],p=names[1-holder],fresh=pair[1-holder]===b;
  title=fresh?'The record is waiting for '+p:'The receiving part has acted';
  desc=fresh?h+' holds '+r+'. Only '+p+' can move, changing '+b+' to '+a+'. Until then, '+h+' keeps '+r+' through any number of attempts.':p+' has used '+r+'. Its change from '+b+' to '+a+' lets '+h+' release the record. Trying '+p+' again has no effect.';
  if(mode===1&&fresh){title='Both parts are stuck';desc='The one response that could use '+r+' has been disabled. The record remains present, but the exchange cannot continue.'}
  if(mode===2&&fresh){title='The two updates now compete';desc='Try '+h+' to lose this copy, or '+p+' to use it. Premature release can now happen before the receiving part responds.'}
 }
 if(lost&&holder<0){title='A copy was lost before use';desc='The pair can produce another copy. Repeating the early release can prevent delivery forever.'}
 if(pair[0]===pair[1]){title='The two parts have stalled';desc='The faulty rule allowed use and release on the same update. Both parts reached '+pair[0]+'. No further change is possible. Restart to try another order.'}
 for(let i=0;i<2;i++){
  const u=pair[i],v=T[u][pair[1-i]];
  el('card'+i).className='token'+(i===holder?' stored':'');
  el('v'+i).textContent=u;el('who'+i).textContent=names[i]+(i===holder?' holds the record':'');
  el('msg'+i).textContent=u===v?'An attempt leaves '+u+' unchanged.':'An attempt changes '+u+' to '+v+'.'
 }
 el('many').textContent='Try '+names[holder<0?0:holder]+' × 100';
 el('phase').textContent=title;el('caption').textContent=desc;
 el('meter').textContent=attempts+(attempts===1?' attempt · ':' attempts · ')+changes+(changes===1?' change':' changes');
 el('log').textContent=used+(used===1?' use · ':' uses · ')+lost+' lost · '+last;
 el('trail').innerHTML=path.map(p=>'<span>'+p+'</span>').join('<i>→</i>');
 el('receipts').innerHTML=Object.entries(data.entries).map(([v,d])=>'<span class="'+(v===input?'on':'')+'">'+v+' · '+d.arrival[1]+'→'+d.arrival[0]+'</span>').join('');
 el('evidence').textContent='For input '+input+', the record is '+r+' and the receiving action is '+b+' → '+a+'.';
}
Array.from(el('sources').children).forEach((z,i)=>z.onclick=()=>{input='ABCD'[i];init()});
Array.from(el('variants').children).forEach((z,i)=>z.onclick=()=>{mode=i;init()});
for(const [id,who]of [['x','X'],['y','Y'],['both','XY']])el(id).onclick=()=>{attempt(who);draw()};
el('many').onclick=()=>{const name=names[Math.max(0,pair.indexOf(data.entries[input].record))];for(let i=0;i<100;i++)attempt(name);draw()};
el('reset').onclick=()=>init(false);el('first').onclick=()=>init(true);init()
</script></body></html>
"""
(base/'experiment.html').write_text(html.replace('const data=DATA,','const data='+json.dumps(data,separators=(',',':'))+','))
