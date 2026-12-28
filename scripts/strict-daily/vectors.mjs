// Shared native and actual browser acceptance tests. Expected hashes fixed for PERM.
import {digest,seal,decode} from './strict.mjs'
const enc = s => new TextEncoder().encode(s)
export const expectedSource='c7a122e6011dea6c5c7f21e8c7b7e9dd0b1dbfe3be142f07ede3f12b3c3e7d90'
export const expectedCode='15af2257a9361880c1a0a4bec9f423f17e87b14f0453a1370b0ff77ce89c33b6'

export async function vectors(rule,csv,original,run,record=()=>{}) {
  const base={rule,csv,expectedSource,expectedCode,since:'2026-12-05',today:'2026-12-08'}
  const passed=[]
  const check=(ok,name)=>{ if (!ok) throw Error(name); passed.push(name) }
  async function reject(name,opts,reason) {
    const r=await run({...base,...opts})
    check(!r.ok && !('readings' in r) && !('sealed' in r) && r.errors.includes(reason),name+' '+JSON.stringify(r.errors))
    return r
  }
  async function input(text) {
    const csv=enc(text)
    return {csv,expectedSource:await digest(csv)}
  }
  const text=decode(csv)
  const r=await run({...base,claim:original})
  check(r.ok && r.sealed===original && r.readings.map(x=>x.value).join()==='9,23' &&
    r.manifest.rows.length===32 && r.manifest.rows.every(x=>x.reason==='counted'),'PERM original 9/23 exact')
  record('Original',r)
  const changed=await input(text.replace(/\n[^\n]+\n/,'\n'))
  const c=await run({...base,...changed})
  check(c.ok && c.readings.map(x=>x.value).join()==='9,22' && c.manifest.rows.length===31,'authorized deletion 9/22')
  record('Changed',c)
  await reject('old proof on new source',{...changed,claim:original},'claim_mismatch')
  const stale=await seal(original.split('\n').slice(6).join('\n').replace('(20794, 23)','(20794, 22)'))
  await reject('stale tally with fresh body digest',{claim:stale},'claim_mismatch')
  record('Stale',{sealed:stale})
  await reject('wrong expected digest',{expectedSource:'0'.repeat(64)},'source_digest_mismatch')
  await reject('wrong bindings',{expectedCode:'0'.repeat(64)},'binding_digest_mismatch')
  await reject('same day new time',{csv:enc(text.replace('20:21:32','20:21:33'))},'source_digest_mismatch')
  const empty=await run({...base,today:base.since})
  check(empty.ok && empty.readings.length===0 && empty.manifest.rows.every(x=>x.reason==='not_closed'),'empty range')
  const moved=await input(text.replace('20:21:32','20:21:33'))
  await reject('new digest same counts old claim',{...moved,claim:original},'claim_mismatch')
  const fake=await seal(original.split('\n').slice(6).join('\n').replace(expectedSource,'0'.repeat(64)))
  await reject('forged embedded digest',{claim:fake},'claim_mismatch')
  const bad=await reject('February 30',await input(text.replace('2026-12-07','2026-02-30')),'invalid_timestamp@2')
  check(bad.manifest.rows.length===32 && bad.manifest.rows[0].reason==='invalid_timestamp','all rejected-file rows audited')
  await reject('bad clock',await input('filingdate\n2026-12-06T25:33:00Z\n'),'invalid_timestamp@2')
  await reject('missing day',await input('filingdate\n""\n'),'invalid_timestamp@2')
  await reject('ambiguity',await input('filingdate,FILINGDATE\n1,2\n'),'missing_or_ambiguous_column')
  await reject('malformed CSV',await input('filingdate\n"2026-12-05\n'),'malformed_csv@2')
  const broken=new Uint8Array([ ...enc('filingdate\n'),255,10 ])
  await reject('invalid bytes',{csv:broken,expectedSource:await digest(broken)},'invalid_utf8')
  const bounds=await input('\uFEFFid,FilingDate\r\n"a,b",2026-12-04\r\n1,2026-12-05\r\n1,2026-12-05\r\n\r\n2,2026-12-08\r\n3,2026-12-09\r\n')
  const b=await run({...base,...bounds})
  check(b.ok && b.manifest.rows.map(x=>x.reason).join()==='before_since,counted,counted,blank,not_closed,not_closed' &&
    b.readings.length===1 && b.readings[0].value==='2','quoted field, BOM, duplicates and cutoffs')
  const limit=await run({...base,...await input('filingdate\n'+'2026-12-06\n'.repeat(512))})
  check(limit.ok && limit.readings[0].value==='512','512 dates')
  await reject('513 dates',await input('filingdate\n'+'2026-12-06\n'.repeat(513)),'replay_limit')
  await reject('padded malformed field',await input('filingdate\n'+' '.repeat(8192)+'x"\n'),'malformed_csv@2')
  return passed
}
