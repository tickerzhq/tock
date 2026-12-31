import {readFileSync,writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import assert from 'node:assert/strict'
import {digest,strictDaily,wasmEngine} from './strict.mjs'
import {native} from './native.mjs'
import {vectors,expectedSource,expectedCode} from './vectors.mjs'
import {initSync,lean_replay} from '../../site/src/wasm/tock_wasm.js'

const read=p=>readFileSync(new URL('../../'+p,import.meta.url))
const rule=read('site/fixtures/lean/perm.tock'),csv=read('site/fixtures/lean/perm.csv')
const original=read('replays/perm.lean').toString()
const model=read('lean/DailyRows.lean').toString()
const bindings=execFileSync(process.env.TOCK_BIN||'tock',['rule',fileURLToPath(new URL('../../site/fixtures/lean/perm.tock',import.meta.url)),'--emit','bindings'],{encoding:'utf8'}).trimEnd()
initSync({module:read('site/public/tock.wasm')})
const wasm=opts=>strictDaily({...opts,model,bindings},wasmEngine(lean_replay))
const record=(name,r)=>{
  if (!process.env.OUT) return
  writeFileSync(process.env.OUT+'/'+name+'.lean',r.sealed)
  if (r.ok) writeFileSync(process.env.OUT+'/'+name+'.json',JSON.stringify(r.manifest,null,2)+'\n')
}
const checks=await vectors(rule,csv,original,native,record)
console.log('Native',checks.length,checks)
assert.deepEqual(await vectors(rule,csv,original,wasm),checks)
console.log('WASM under Node',checks.length,'matched native')
const filtered=Buffer.from(rule.toString().replace('Rows of Permits','Rows with score at least 70 of Permits')
  .replace('period day = filingdate;', 'period day = filingdate; value "score" = score;')
  .replace('count rows;', 'count rows where "score" >= 70;'))
async function count(rows,opts={}) {
  const data=Buffer.from('filingdate,score\n'+rows)
  return native({rule:filtered,csv:data,since:'2026-12-05',today:'2026-12-08',expectedSource:await digest(data),
    expectedCode:'0b34e19f2f97e98afe744d1baf7756f09ce5a75cfe641868bfd264949a963236',...opts})
}
const f=await count('2026-12-04,x\n2026-12-05,69.999999999999999999\n2026-12-06,7e1\n2026-12-06,69.9999999999999999995\n2026-02-30,50\n2026-12-08,x\n')
assert.deepEqual(f.readings,[{period:'2026-12-05',value:'0'},{period:'2026-12-06',value:'2'}])
assert.deepEqual(f.manifest.rows.map(x=>x.reason),['before_since','filtered','counted','counted','filtered_no_day','not_closed'])
assert.ok(!('sealed' in f))
for (const [row,opts,error] of [
  ['2026-02-30,70',{},'invalid_timestamp@2'],
  ['2026-12-05,x',{},'invalid_figure@2'],
  ['2026-12-05,70',{claim:original},'filtered_replay_unsupported']
]) {
  const r=await count(row,opts)
  assert.ok(!r.ok && r.errors.includes(error) && !('readings' in r) && !('sealed' in r))
}
console.log('Native filtered recount, zero period, exact thresholds, filtered missing date and 3 refusal tests passed')

const options={rule,csv,model,bindings,expectedSource,expectedCode,since:'2026-12-05',today:'2026-12-08'}
const real=wasmEngine(lean_replay)
for (const [mutate,reason] of [
  [r=>{r.proof+='\n'},'generated_proof_mismatch'],
  [r=>{r.readings[0].value='8'},'recount_mismatch'],
  [r=>{r.codeHash='0'.repeat(64)},'compiled_rule_mismatch']
]) {
  const r=await strictDaily(options,(...args)=>{const response=real(...args); mutate(response); return response})
  assert.deepEqual(r.errors,[reason])
  assert.ok(!r.ok && !('sealed' in r) && !('readings' in r))
}
let called=false
const refusal=await strictDaily({...options,expectedSource:'0'.repeat(64)},()=>{called=true})
assert.ok(!refusal.ok && !called && refusal.manifest.rows.length===32)
const different=await native({...options,rule:filtered})
assert.ok(!different.ok && different.errors.includes('binding_digest_mismatch'))
console.log('Rejected divergent proof, count, compiled binding, changed rule and digest before counter')

for (const run of [native,wasm]) {
  for (const input of [{rule,csv:Buffer.alloc(1048577)},{rule:Buffer.alloc(65537),csv}]) {
    const rejected = await run(input)
    assert.equal(rejected.ok,false)
    assert.deepEqual(rejected.errors,['input_too_large'])
  }
}
console.log('Native and WASM rejected oversized CSV and rule inputs')
