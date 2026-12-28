// Browser and Node. All hashes are over bytes, before BOM removal or newline handling.
const encode = s => new TextEncoder().encode(s)
export const decode = bytes => new TextDecoder('utf-8', {fatal:true, ignoreBOM:true}).decode(bytes)
export async function digest(bytes) {
  const buf = await crypto.subtle.digest('SHA-256', bytes)
  return Array.from(new Uint8Array(buf), b => b.toString(16).padStart(2,'0')).join('')
}
function epoch(day) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) return null
  const ms = Date.parse(day+'T00:00:00Z')
  return Number.isFinite(ms) && new Date(ms).toISOString().slice(0,10) === day ? ms/86400000 : null
}
// Strict timestamp subset. The date is always the publisher's written day.
const time = /^(?:[ T](?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)?)?$/

// One physical line per record, escaped quotes allowed. Reject ambiguous quote placement.
function fields(line) {
  if (line.includes('\r')) return null
  const result = []
  const field = /(?:[ \t]*"((?:[^"]|"")*)"[ \t]*|([^",]*))(?:,|$)/y
  let i = 0
  do {
    field.lastIndex = i
    const m = field.exec(line)
    if (!m) return null
    result.push((m[1] === undefined ? m[2] : m[1].replaceAll('""','"')).trim())
    i = field.lastIndex
    if (!m[0].endsWith(',')) break
  } while (i <= line.length)
  return result
}

// src/rule.rs exact, with a bounded lexical size and no floating-point comparison.
function exact(s) {
  if (s.length > 128) return null
  const m = /^([+-]?)(\d*)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/.exec(s)
  if (!m || !(m[2] || m[3])) return null
  const e = Number(m[4] || 0)
  const shift = 18 + e - (m[3] || '').length
  if (Math.abs(e)>40 || shift>38) return null
  const n = BigInt(m[2]+(m[3] || ''))
  const d = 10n ** BigInt(Math.abs(shift))
  const scaled = shift<0 ? (n+d/2n)/d : n*d
  if (scaled >= 1n<<127n) return null
  return m[1]==='-' ? -scaled : scaled
}
function predicate(b) {
  if (!Object.hasOwn(b,'where')) return null
  const m = /^(.+) (>=|<=|==|<|>) (\S+)$/.exec(b.where)
  if (!m || m[1]!==b.value) throw Error('bad filter')
  const bar = exact(m[3])
  if (bar===null) throw Error('bad threshold')
  return n => ({'>=':n>=bar, '<=':n<=bar, '==':n===bar, '<':n<bar, '>':n>bar})[m[2]]
}
function column(header,name) {
  const i = header.indexOf(name)
  return i<0 || header.lastIndexOf(name)!==i ? -1 : i
}

function audit(text,b,since,today,errors) {
  const lines = text.replace(/^\uFEFF/,'').split(/\r?\n/)
  if (lines.at(-1)==='') lines.pop()
  const header = fields(lines.shift() ?? '')?.map(s=>s.toLowerCase()) ?? []
  const p = column(header,b.period)
  const pass = predicate(b)
  const value = pass ? column(header,b.value) : -1
  const badHeader = p<0 || (pass && value<0)
  if (badHeader) errors.push('missing_or_ambiguous_column')
  const rows = [], dates = [], totals = new Map()
  let nonempty = 0
  for (const [index,line] of lines.entries()) {
    const row = {line:index+2}
    rows.push(row)
    const skip = reason => { row.reason = reason }
    const bad = reason => { skip(reason); errors.push(reason+'@'+row.line) }
    if (!line) { skip('blank'); continue }
    nonempty++
    if (badHeader) { skip('unbound_header'); continue }
    const f = fields(line)
    if (!f || f.length!==header.length) { bad('malformed_csv'); continue }
    const day = f[p].slice(0,10), n = epoch(day)
    if (n!==null) {
      row.day = day
      dates.push(n)
      if (day<since) { skip('before_since'); continue }
      if (day>=today) { skip('not_closed'); continue }
    }
    if (pass) {
      const x = exact(f[value])
      if (x===null) { bad('invalid_figure'); continue }
      if (!pass(x)) {
        if (n!==null && !totals.has(day)) totals.set(day,0)
        skip(n===null ? 'filtered_no_day' : 'filtered')
        continue
      }
    }
    if (n===null || !time.test(f[p].slice(10))) { bad('invalid_timestamp'); continue }
    totals.set(day,(totals.get(day)??0)+1)
    skip('counted')
  }
  if (b.row_limit!==undefined && nonempty>=b.row_limit) errors.push('source_row_limit_reached')
  if (!pass && dates.length>512) errors.push('replay_limit')
  const readings = [...totals.keys()].sort().map(period=>({period,value:String(totals.get(period))}))
  return {rows, dates:dates.sort((a,b)=>a-b), readings}
}

// Reconstruct the complete program. Never execute an incoming Lean artifact.
function replay(model,m,dates,readings) {
  return model+'\nnamespace TypeshiReplay\n\n'+
    'def ruleHash : String := "'+m.ruleHash+'"\n'+
    'def codeHash : String := "'+m.codeHash+'"\n'+
    'def sourceHash : String := "'+m.sourceHash+'"\n'+
    'def datedRows : List Int := ['+dates.join(', ')+']\n'+
    'def reported : List (Int × Nat) := ['+readings.map(r=>'('+epoch(r.period)+', '+r.value+')').join(', ')+']\n\n'+
    'set_option maxRecDepth 20000 in\nset_option maxHeartbeats 5000000 in\n'+
    'theorem readingsAgree : TypeshiDailyRows.ordered datedRows = true ∧\n'+
    '    TypeshiDailyRows.replay ('+epoch(m.since)+') ('+epoch(m.today)+') datedRows = reported := by\n'+
    '  decide\n\nend TypeshiReplay\n'
}
export async function seal(body) {
  return '-- typeshi seal v1: sha256 and ML-DSA-65 (FIPS 204) over every byte after these six lines.\n'+
    '-- sha256 '+await digest(encode(body))+'\n-- context typeshi-lean-replay-v1\n'+
    '-- public_key_sha256 none\n-- public_key none\n-- signature none\n'+body
}

// engine is a trusted native or WASM adapter. Only invoke its counter after validation.
export const CSV_LIMIT = 1048576, RULE_LIMIT = 65536
export async function strictDaily({rule,csv,bindings,model,expectedSource,expectedCode,since,today,claim},engine) {
  const errors = []
  const refused = () => ({ok:false,manifest,errors})
  const manifest = {policy:'strict-daily/1',since,today,expectedSource,expectedCode}
  try {
    if (csv.byteLength>CSV_LIMIT || rule.byteLength>RULE_LIMIT) throw Error('input_too_large')
    const raw = new Uint8Array(csv), src = new Uint8Array(rule)
    if (raw.length>CSV_LIMIT || src.length>RULE_LIMIT) throw Error('input_too_large')
    manifest.sourceHash = await digest(raw)
    manifest.ruleSourceHash = await digest(src)
    manifest.codeHash = await digest(encode(bindings))
    if (manifest.sourceHash!==expectedSource) errors.push('source_digest_mismatch')
    if (manifest.codeHash!==expectedCode) errors.push('binding_digest_mismatch')
    if (typeof since!=='string' || typeof today!=='string' || epoch(since)===null || epoch(today)===null || since>today) throw Error('invalid_range')
    const b = JSON.parse(bindings)
    if (b.schema!=='typeshi-bindings/1' || b.count!=='rows' || b.cadence!=='day' ||
        b.decimals!==0 || b.still_filling!==0 || 'format' in b || 'window' in b ||
        !/^[a-f0-9]{64}$/.test(b.rule_hash)) throw Error('unsupported_rule')
    manifest.ruleHash = b.rule_hash
    let text
    try { text = decode(raw) }
    catch {
      // Invalid encoding blocks CSV interpretation. Still account for physical records.
      const lines = new TextDecoder().decode(raw).split('\n')
      if (lines.at(-1)==='') lines.pop()
      manifest.rows = lines.slice(1).map((_,i)=>({line:i+2,reason:'unreadable_encoding'}))
      throw Error('invalid_utf8')
    }
    const {rows,dates,readings} = audit(text,b,since,today,errors)
    manifest.rows = rows
    if (errors.length) return refused()
    const filtered = Object.hasOwn(b,'where')
    if (filtered && claim!==undefined) throw Error('filtered_replay_unsupported')
    const result = await engine(decode(src),text,since,today,filtered)
    if (result.codeHash!==manifest.codeHash || result.ruleHash!==b.rule_hash) throw Error('compiled_rule_mismatch')
    if (JSON.stringify(result.readings)!==JSON.stringify(readings)) throw Error('recount_mismatch')
    if (filtered) return {ok:true,manifest,readings}
    if (await digest(encode(model))!=='8613a14015d68d5f39501e570fecaa6997cbe8e868042e128ee3516b0d196802') throw Error('model_mismatch')
    const proof = replay(model,manifest,dates,readings)
    const sealed = await seal(proof)
    if (result.proof!==proof || (result.sealed!==undefined && result.sealed!==sealed)) throw Error('generated_proof_mismatch')
    if (claim!==undefined && claim!==sealed) throw Error('claim_mismatch')
    manifest.replayHash = await digest(encode(sealed))
    return {ok:true,manifest,readings,sealed}
  } catch(e) {
    errors.push(e.message)
    return refused()
  }
}

export function wasmEngine(leanReplay) {
  return (src,text,since,today,filtered) => {
    if (filtered) throw Error('filtered_replay_unsupported')
    const r = JSON.parse(leanReplay(src,text,since,today))
    if (!r.ok) throw Error(r.error || 'wasm_refused')
    return {codeHash:r.code_hash,ruleHash:r.rule_hash,readings:r.readings,proof:r.proof}
  }
}
