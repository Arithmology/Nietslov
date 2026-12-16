"""Write the local interactive panel from the simulated trajectories."""
from lib import *
source=get('challenge.json')['experiments']
arrays={k:[[round(x,11) for x in row] for row in r['trajectory']] for k,r in source.items()}
page="""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>When two different sites agree · Nietslov</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f8f8f3;color:#202e2d;font:16px/1.5 system-ui,sans-serif}main{max-width:1130px;margin:auto;padding:36px 36px}
header{display:flex;justify-content:space-between;font:600 12px monospace;letter-spacing:1.6px;color:#42726a;border-bottom:1px solid #becdc6;padding-bottom:14px}
h1{font:normal clamp(30px,5vw,47px)/1.15 Georgia,serif;margin:26px 0 10px;letter-spacing:-.7px}p{margin:5px 0 18px;max-width:840px}
nav{display:flex;flex-wrap:wrap;gap:7px;margin:24px 0 12px}button{border:1px solid #abbeba;background:#fff;color:#2e4440;font:550 14px system-ui;padding:9px 14px;border-radius:6px;cursor:pointer}button[aria-pressed=true]{background:#184e48;color:white;border-color:#184e48}
input{accent-color:#184e48;cursor:pointer;width:100%;margin:12px 0}
#note{min-height:44px;font-size:15px;color:#485950}.fig{display:grid;grid-template-columns:58% 42%;background:white;border:1px solid #d5dfd9;border-radius:10px;padding:12px;align-items:center}
svg{display:block;width:100%;overflow:visible}svg text{font:600 16px system-ui}svg .num{font:14px monospace}.measure{padding:10px 24px}h2{font-size:13px;font-weight:650;letter-spacing:.6px;text-transform:uppercase;margin:0 0 12px}
.key{display:flex;align-items:center;justify-content:space-between;font-size:15px;color:#435652}b,output{font:600 15px monospace;color:#1c3130}.details{border-top:1px solid #d5dfd9;padding:14px 0 0;margin-top:12px}#chart text{font:12px monospace;fill:#53645d}.slider{display:grid;grid-template-columns:1fr auto auto;gap:15px;align-items:center;padding:18px 0;border-bottom:1px solid #c0ccc7;margin-bottom:14px}small{color:#53645d;display:block;font-size:13px}
@media(max-width:800px){main{padding:16px}.fig{grid-template-columns:1fr}.measure{padding:12px 8px}#note{min-height:0}header{font-size:10px}.slider{grid-template-columns:1fr auto auto;gap:6px}button{padding:8px}.slider output{font-size:12px}}
</style></head>
<body><main>
<header><span>NIETSLOV</span><span>NETWORK 954 &nbsp; / &nbsp; SIMULATION</span></header>
<h1>When two different sites agree</h1>
<p>A and C connect to different neighbors. Under a shared drive, they produce the same signal. Change one condition and follow what happens to both sites.</p>
<nav id="scenarios" aria-label="Experiment"></nav>
<p id="note"></p>
<div class="fig">
<svg id="map" viewBox="0 0 590 360" role="img" aria-label="Six sites connected by seven links. Colored sites A and C are compared."></svg>
<div class="measure">
<h2>Signals over time</h2>
<div class="key"><b style="color:#006d71">A —</b><b style="color:#aa482c">C – –</b><span>Model time →</span></div>
<svg id="chart" viewBox="0 0 376 186" role="img" aria-label="A as a solid line and C as a dashed line across forty time units"></svg>
<div class="key"><span>Gap between A and C</span><b id="gap"></b></div>
<div class="key"><span>Gap one link downstream</span><b id="loads"></b></div>
<div class="details">
<div class="key"><span>Signal at E</span><b id="mean"></b></div>
<div class="key"><span>Average of A and D</span><b id="expected"></b></div>
</div></div></div>
<div class="slider"><input id="time" type="range" min="0" max="800" value="8" aria-label="Time in the simulation"><output id="out"></output><button id="end">Go to end</button></div>
<small>The readings are simulated, in dimensionless units. The time axis expands the first few units. Two identical downstream sites receive A and C separately. They do not feed back into the six sites. Values below 0.00001 appear as &lt;0.00001.</small>
</main><script>
const data=DATA;
const q=id=>document.getElementById(id);
const modes={
plain:['Shared start','All six sites begin at 0.35. The two traces overlap. E gives the average of A and D throughout, even though E has no direct link to D.'],
shared:['Vary the drive','The drive and coupling vary for the whole network. The equality and the average still hold during the motion.'],
uneven:['Different starts','C starts at twice the activity of A. The difference reaches the downstream sites and fades. Move the time slider to see the return to agreement.'],
local_rate:['Faster C','C responds twice as fast. Its signal separates briefly from A and then returns to the same level.'],
wire:['Cut one link','Sever the link from C to D in both directions. The sites no longer settle at the same value. The gap also reaches the downstream sites.']};
let mode='uneven';
const xy=[[190,52],[190,308],[355,180],[528,180],[58,180],[190,180]], edges=[[0,2],[0,4],[0,5],[1,2],[1,4],[1,5],[2,3]];
const fmt=v=>Math.abs(v)<.00001?'<0.00001':Math.abs(v).toFixed(5);
const X=i=>32+329*Math.sqrt(i/800), Y=v=>160-165*v;
const ln=(x,y,r,s,c,w=1,extra='')=>`<line x1="${x}" y1="${y}" x2="${r}" y2="${s}" stroke="${c}" stroke-width="${w}" ${extra}/>`;
function draw(){
 const i=+q('time').value, d=data[mode], v=d[i];
 q('note').textContent=modes[mode][1]; q('out').textContent='t = '+(i/20).toFixed(2);
 for(const b of q('scenarios').children)b.setAttribute('aria-pressed',String(b.id===mode));
 let graph='';
 for(const [a,b] of edges){let cut=b===3&&mode==='wire';graph+=ln(...xy[a],...xy[b],cut?'#c05939':'#b5c5c0',3,cut?'stroke-dasharray="4 10"':''); if(cut)graph+='<text x="442" y="169" fill="#aa482c" text-anchor="middle">cut</text>';}
 xy.forEach(([x,y],j)=>{
 const c=j===0?'#006d71':j===2?'#aa482c':'#384e47';
 graph+=`<g transform="translate(${x},${y})"><circle r="43" fill="white" stroke="${c}" stroke-width="${j===0||j===2?3:1.5}"/><text text-anchor="middle" fill="${c}" y="-4">${'ABCDEF'[j]}</text><text class="num" text-anchor="middle" y="17" fill="${c}">${v[j].toFixed(4)}</text></g>`;
 });
 q('map').innerHTML=graph;
 let chart='';
 for(const h of [.0,.2,.4,.6,.8]) chart+=ln(32,Y(h),361,Y(h),'#d9e3dd')+`<text x="1" y="${Y(h)+4}">${h.toFixed(1)}</text>`;
 for(const t of [0,1,5,10,20,40]) chart+=`<text x="${X(t*20)}" y="180" text-anchor="middle">${t}</text>`;
 for(const j of [0,2]) chart+=`<polyline points="${d.map((row,k)=>X(k).toFixed(2)+','+Y(row[j]).toFixed(3)).join(' ')}" fill="none" stroke="${j?'#bd502d':'#006d71'}" stroke-width="${j?2.5:3.5}" stroke-dasharray="${j?'5 5':'none'}"/>`;
 chart+=ln(X(i),10,X(i),160,'#364c44',1.5);
 q('chart').innerHTML=chart;
 q('gap').textContent=fmt(v[0]-v[2]);q('loads').textContent=fmt(v[6]-v[7]);
 q('mean').textContent=fmt(v[4]);q('expected').textContent=fmt((v[0]+v[3])/2);
}
for(const [k,[name]] of Object.entries(modes)){let b=document.createElement('button');b.textContent=name;b.id=k;b.onclick=()=>{mode=k;q('time').value=k==='wire'?800:k==='local_rate'?4:k==='shared'?264:8;draw()};q('scenarios').append(b)}
q('time').oninput=draw;q('end').onclick=()=>{q('time').value=800;draw()};draw();
</script></body></html>"""
(base/'experiment.html').write_text(page.replace('const data=DATA;', 'const data='+json.dumps(arrays,separators=(',',':'))+';'))
