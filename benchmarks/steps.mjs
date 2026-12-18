// External, held-out evaluation only. Never linked into the library or binary.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { join, resolve } from 'node:path';

const [fixtures, book, binary, target, group, verdict] = process.argv.slice(2);
const level = Number(group);
assert(Number.isInteger(level) && level >= 1 && level <= 7);
const read = file => fs.readFileSync(file, 'utf8');
const digest = file => createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const put = (file, obj) => fs.writeFileSync(file, JSON.stringify(obj, null, 2) + '\n', {flag:'wx'});
const records = file => read(file).trim().split('\n').map(s => JSON.parse(s));
const manifest = new URL('./steps.sha256', import.meta.url);
assert.equal(digest(manifest), '6dfde710fd49b20abfa64170b6d0158b47cbdaf8d89bbd1d0281fb41d20edfd8');
for (const line of read(manifest).trim().split('\n')) {
  const [hex, name] = line.split('  ');
  assert.equal(digest(join(fixtures, name)), hex, name);
}
const metadata = {binary:digest(binary), node:process.version, protocol:digest(new URL(import.meta.url)), fixtures:digest(manifest)};
const path = name => join(target, name);
if (level === 1 && verdict === undefined) {
  fs.mkdirSync(target);
  put(path('identity.json'), metadata);
}
assert.deepEqual(JSON.parse(read(path('identity.json'))), metadata);
if (level > 1) assert(fs.existsSync(path('score-'+(level-1)+'.json')));
const transcript = 'run-'+level+'.jsonl';
const seal = path('seal-'+level+'.json');
const score = path('score-'+level+'.json');
if (verdict === undefined) {
  const cwd = path('batch-'+level);
  fs.mkdirSync(cwd);
  for (const name of ['replay.mjs','problems.json','plan-'+level+'.json'])
    fs.copyFileSync(join(fixtures,name),join(cwd,name));
  // The evaluator's key, previous run, grades and paths do not enter the child environment.
  execFileSync(process.execPath,['replay.mjs',group],{cwd,env:{NIETSLOV:resolve(binary)}});
  fs.renameSync(join(cwd,transcript),path(transcript));
  put(seal,{sha256:digest(path(transcript))});
}
assert.equal(JSON.parse(read(seal)).sha256,digest(path(transcript)));
const actual = records(path(transcript));
const old = records(join(fixtures,transcript));
assert.equal(actual.length,60);
const assisted = JSON.parse(read(join(fixtures,'review.json')));
const tally = {level,raw:0,unanswered:0,incorrect:0,assisted:0,changed:0,graded:[],changedIds:[]};
const offered = [];
for (const [i,r] of actual.entries()) {
  const n = (level-1)*60+i+1;
  assert.equal(r.number,n);
  assert.deepEqual(r.raw,old[i].raw);
  assert.deepEqual(r.translation,old[i].translation);
  if (r.direct.ok && !['unknown','unsupported'].includes(r.direct.result?.status)) offered.push(r);
  else tally.unanswered++;
  // Reuse a historical judgment only on an identical assisted call trace.
  if (JSON.stringify(r.log) !== JSON.stringify(old[i].log) ||
      JSON.stringify(r.result) !== JSON.stringify(old[i].result) || r.error) {
    tally.changed++;
    tally.changedIds.push(n);
  } else if (assisted[n-1].assisted === 'Matches key') tally.assisted++;
}
if (verdict === undefined) {
  assert.equal(digest(book),'57fa53c6d13e942f4f0018f3d6fdcdde1ca8933f10c36dd81401dba5cba5e032');
  const key = JSON.parse(read(book)).problems;
  for (const r of offered) {
    const k=key[r.number-1];
    assert.equal(k.problem,r.raw.problem);
    console.log(JSON.stringify({number:r.number,question:k.problem,
      answer:r.direct.result.answer??r.direct.result,reference:k.solution}));
  }
  console.log(JSON.stringify({sealed:level,grade:offered.map(r=>r.number),assistedChanges:tally.changedIds}));
} else {
  const correct = JSON.parse(verdict);
  assert(Array.isArray(correct) && new Set(correct).size===correct.length);
  for (const n of correct) assert(offered.some(r=>r.number===n));
  for (const r of offered) {
    const match = correct.includes(r.number);
    tally[match?'raw':'incorrect']++;
    tally.graded.push({number:r.number,match});
  }
  assert.equal(tally.raw+tally.incorrect+tally.unanswered,60);
  put(score,tally);
  console.log(JSON.stringify(tally));
}
