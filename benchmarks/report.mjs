// Render only sealed scores. This never runs the solver or reads a solution key.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';

const [destination,...args]=process.argv.slice(2);
assert(args.length>=6&&args.length%3===0,
  'node report.mjs report.html LABEL RAW_DIR ASSISTED_DIR LABEL RAW_DIR ASSISTED_DIR ...');
const read=(dir,file)=>JSON.parse(readFileSync(join(dir,file+'.json'),'utf8'));
const labels=['Number sense','Algebra and functions','Geometry and trigonometry',
  'Discrete math and data','Calculus and series','Linear and applied mathematics','Advanced mathematics'];
const rounds=[];
let protocol;
for(let i=0;i<args.length;i+=3){
  const [name,raw,assisted]=args.slice(i,i+3);
  assert(/^[a-zA-Z0-9# ._/-]+$/.test(name));
  const a=read(raw,'identity'),b=read(assisted,'identity');
  assert.equal(a.binary,b.binary,'Different binaries in one round');
  const spec=[a.node,b.node,a.fixtures,a.protocol,b.fixtures];
  protocol??=spec;
  assert.deepEqual(spec,protocol,'Comparison requires identical protocols and inputs');
  const groups=labels.map((_,j)=>{
    const x=read(raw,'score-'+(j+1)),y=read(assisted,'score-'+(j+1));
    assert.equal(x.level,j+1);assert.equal(y.level,j+1);
    const group=[60,y.matches+y.notCredited,y.notCredited,x.raw+x.incorrect,x.incorrect,x.assisted,x.changed];
    assert(group.every(n=>Number.isInteger(n)&&n>=0&&n<=60));
    assert.equal(group[1]+y.unanswered,60);assert.equal(group[3]+x.unanswered,60);
    assert(group[2]<=group[1]&&group[4]<=group[3]);
    return group;
  });
  const total=groups.reduce((a,g)=>a.map((v,k)=>v+g[k]));
  rounds.push({name,groups:[...groups,total]});
}
const pct=(n,d)=>d?(100*n/d).toFixed(1)+'%':'—';
function cell([n,d],[a,b],error){
  if(!d)return '<td><b>—</b><small>No answers · prev '+pct(a,b)+'</small></td>';
  let change='new',style='flat';
  if(d&&b){
    const value=100*(n/d-a/b);
    if(value){
      change=(value>0?'↑ +':'↓ −')+Math.abs(value).toFixed(1)+' pp';
      style=(value>0)!==error?'good':'bad';
    }else change='= 0.0 pp';
  }
  return '<td><b>'+pct(n,d)+'</b> <span class="'+style+'">'+change+'</span><small>'+n+' / '+d+' · prev '+pct(a,b)+'</small></td>';
}
const metrics=g=>[[g[1],g[0]],[g[2],g[1]],[g[3],g[0]],[g[4],g[3]]];
function table(current,old){
  const heading=current.name+' vs '+old.name;
  const rows=current.groups.map((g,i)=>{
    const before=metrics(old.groups[i]);
    return '<tr><th>'+(labels[i]||'All questions')+'</th>'+metrics(g).map((m,k)=>cell(m,before[k],k%2===1)).join('')+'</tr>';
  }).join('');
  const g=current.groups.at(-1),o=old.groups.at(-1);
  return `<section><h2>${heading}</h2><div class="scroll"><table>
  <thead><tr><th rowspan="2">Group</th><th colspan="2">Minor assistance</th><th colspan="2">Autonomous</th></tr>
  <tr><th>Answered</th><th>Incorrect</th><th>Answered</th><th>Incorrect</th></tr></thead>
  <tbody>${rows}</tbody></table></div>
  <p>Historical control · ${g[5]} matching responses of ${g[0]} (previously ${o[5]}), ${g[6]} changed traces requiring review. Kept separate because partial operations have no independent answer verdict.</p></section>`;
}
const markup=`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Nietslov · Math in Steps</title>
<style>
*{box-sizing:border-box}body{margin:0 auto;padding:32px 3%;max-width:1220px;color:#192f3e;background:#f5f6f7;font:16px/1.5 system-ui;font-variant-numeric:tabular-nums}
header{color:#17665b;text-transform:uppercase;letter-spacing:.13em;font-weight:650;font-size:13px}h1{font-size:clamp(28px,4vw,48px);letter-spacing:-.05em;line-height:1.04;margin:12px 0}
p{font-size:14px;color:#465664;margin:12px 0 0}section{margin-top:22px;border-radius:12px;padding:20px;background:white;border:1px solid #d5dadf}h2{font-size:20px;margin:0 0 12px}
.scroll{overflow:auto}table{border-collapse:collapse;width:100%;text-align:left;white-space:nowrap}th,td{font-size:14px;border-bottom:1px solid #dde4e8;padding:9px 10px}
th{font-weight:550}th:first-child{position:sticky;left:0;background:white;white-space:normal;min-width:122px}
thead th{text-transform:uppercase;font-size:12px;letter-spacing:.06em}thead tr:first-child th:not(:first-child){color:#17665b;background:#eff6f5}td:nth-child(even),thead tr:first-child th:nth-child(n+2),thead tr+tr th:nth-child(odd){border-left:1px solid #dee5e8}
tbody tr:last-child>*{background:#edf1f4;font-weight:700;border-bottom:none}small{display:block;color:#546475;font-weight:400;font-size:12px}b{font-size:17px}span{font-size:12px;display:inline-block;margin-left:4px;padding:1px 5px;border-radius:4px;font-weight:600}
.good{color:#076239;background:#d7f6e5}.bad{color:#9e1d2c;background:#ffe5e8}.flat{color:#606873;background:#eff1f3}
@media print{body{padding:0}section{break-inside:avoid}*{print-color-adjust:exact}th,td{padding:5px}}
</style>
<header>Nietslov · 420 questions · 7 groups</header><h1>Math in Steps</h1>
<p>Answered = all answers ÷ all questions. Incorrect = uncredited answers ÷ all answers. A dash means no denominator. The total uses pooled counts.</p>
<p>Changes use percentage points (pp). <span class="good">Improved</span> more answered or fewer incorrect <span class="bad">Regressed</span> fewer answered or more incorrect <span class="flat">Unchanged</span></p>
${rounds.slice(1).map((r,j)=>table(r,rounds[j])).reverse().join('')}</html>`;
writeFileSync(destination,markup);
