// Supplementary single-request test. Run only on a frozen manifest.
import fs from 'node:fs';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
import assert from 'node:assert/strict';
const [binary,book,dir,arg,accepted]=process.argv.slice(2);
const level=Number(arg);
assert.equal(process.version,'v23.10.0');
assert(Number.isInteger(level)&&level>=1&&level<=7);
const text=f=>fs.readFileSync(f,'utf8');
const read=f=>JSON.parse(text(f));
const digest=f=>createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const file=f=>join(dir,f+'.json');
const write=(name,v)=>fs.writeFileSync(file(name),JSON.stringify(v,null,2)+'\n',{flag:'wx'});
for(const l of text('frozen.sha256').trim().split('\n')){
  const [hex,name]=l.split('  ');assert.equal(digest(name),hex);
}
const fingerprint={fixtures:digest('frozen.sha256'),binary:digest(binary),node:process.version};
if(level===1&&!accepted){fs.mkdirSync(dir);write('identity',fingerprint);}
assert.deepEqual(read(file('identity')),fingerprint);
if(level>1)assert(fs.existsSync(file('score-'+(level-1))));
const statements=read('statements-'+level+'.json');
const inputs=read('problems.json').filter(p=>p.level===level);
assert.equal(inputs.length,60);
for(const k of Object.keys(statements)){
  assert(inputs.some(p=>String(p.number)===k));
  assert.equal(typeof statements[k].help,'string');
  const q=statements[k].request;
  assert(Object.hasOwn(read('operations.json').operations,q.operation));
  assert(!['run','list','verify','lean_source','describe','prepare','access'].includes(q.operation));
  for (const key of ['strategy','budget','proof','certificate','answer','answers','model','output']) assert(!Object.hasOwn(q,key));
}
const name='run-'+level,seal='seal-'+level;
if(!accepted){
  assert(!fs.existsSync(file(name)));
  const records=inputs.map(({number,problem})=>{
    const help=statements[number]?.help;
    const request=statements[number]?.request??{operation:'construct',problem};
    const output=JSON.parse(execFileSync(resolve(binary),['agent','--jsonl'],{
      input:JSON.stringify(request)+'\n',encoding:'utf8',env:{},timeout:30000,maxBuffer:16000000}));
    return {number,problem,request,help,output};
  });
  write(name,records);
  write(seal,{digest:digest(file(name))});
}
assert.equal(read(file(seal)).digest,digest(file(name)));
const runs=read(file(name));
const offers=runs.filter(r=>r.output.ok&&!['unknown','unsupported'].includes(r.output.result?.status));
if(!accepted){
  assert.equal(digest(book),'57fa53c6d13e942f4f0018f3d6fdcdde1ca8933f10c36dd81401dba5cba5e032');
  const key=read(book).problems;
  for(const {number,problem,help,request,output} of offers){
    assert.equal(key[number-1].problem,problem);
    console.log(JSON.stringify({number,problem,help,request,result:output.result.answer??output.result,reference:key[number-1].solution}));
  }
  console.log(JSON.stringify({sealed:level,candidates:offers.map(r=>r.number)}));
}else{
  const ids=JSON.parse(accepted);assert(Array.isArray(ids)&&new Set(ids).size===ids.length);
  for(const id of ids)assert(offers.some(r=>r.number===id));
  const score={level,transcribed:Object.keys(statements).length,matches:ids.length,
    matchesWithEdit:runs.filter(r=>r.help&&ids.includes(r.number)).length,
    notCredited:offers.length-ids.length,unanswered:60-offers.length,ids};
  write('score-'+level,score);
  console.log(JSON.stringify(score));
}
