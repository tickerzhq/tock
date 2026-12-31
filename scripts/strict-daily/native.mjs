import {spawnSync} from 'node:child_process'
import {openSync,readSync,closeSync,mkdtempSync, readFileSync, writeFileSync, rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {CSV_LIMIT,RULE_LIMIT,decode,digest,strictDaily} from './strict.mjs'

function readBounded(path,limit) {
  const bytes = Buffer.alloc(limit+1)
  const fd = openSync(path,'r')
  try {
    let size = 0
    while (size <= limit) {
      const n = readSync(fd,bytes,size,bytes.length-size,null)
      if (!n) return bytes.subarray(0,size)
      size += n
    }
    throw Error('input_too_large')
  } finally {
    closeSync(fd)
  }
}

function tock(...args) {
  const env = {...process.env}
  delete env.TICKERZ_MLDSA_SEED
  const r = spawnSync(env.TOCK_BIN || 'tock',args,{env,encoding:'utf8'})
  if (r.error) throw r.error
  if (r.status!==0) throw Error(r.stderr.trim() || 'native_refused')
  return r.stdout
}
export async function native(options) {
  if (options.csv.byteLength>CSV_LIMIT || options.rule.byteLength>RULE_LIMIT) {
    return {ok:false,errors:['input_too_large']}
  }
  const dir = mkdtempSync(join(tmpdir(),'tock-strict-'))
  try {
    const rule = Buffer.from(options.rule), csv = Buffer.from(options.csv)
    const file = join(dir,'rule.tock'), data = join(dir,'source.csv')
    writeFileSync(file,rule)
    writeFileSync(data,csv)
    const bindings = tock('rule',file,'--emit','bindings').replace(/\n$/,'')
    const model = decode(readFileSync(new URL('../../lean/DailyRows.lean',import.meta.url)))
    return await strictDaily({...options,rule,csv,model,bindings},async (_,__,since,today,filtered)=>{
      const args = ['count',file,data,'--since',since,'--today',today]
      const out = tock(...args)
      const readings = out ? out.trimEnd().split('\n').map(s=>{
        const [period,value] = s.split(' ')
        if (s!==period+' '+value) throw Error('bad_native_output')
        return {period,value}
      }) : []
      const canonical = tock('rule',file,'--emit','json').replace(/\n$/,'')
      const ruleHash = await digest(new TextEncoder().encode(canonical))
      const codeHash = await digest(new TextEncoder().encode(bindings))
      if (filtered) return {readings,ruleHash,codeHash}
      const sealed = tock(...args,'--emit','lean')
      return {ruleHash,codeHash,readings,sealed,proof:sealed.split('\n').slice(6).join('\n')}
    })
  } finally {
    rmSync(dir,{recursive:true,force:true})
  }
}

if (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url)) {
  try {
    const [file,data,since,today,expectedSource,expectedCode,claim] = process.argv.slice(2)
    if (![8,9].includes(process.argv.length)) throw Error('usage: node native.mjs RULE CSV SINCE TODAY SOURCE_SHA256 CODE_HASH [SEALED_CLAIM]')
    const result = await native({rule:readBounded(file,RULE_LIMIT),csv:readBounded(data,CSV_LIMIT),since,today,
      expectedSource,expectedCode,claim:claim===undefined ? undefined : decode(readFileSync(claim))})
    console.log(JSON.stringify(result))
    if (!result.ok) process.exitCode=1
  } catch(e) {
    console.log(JSON.stringify({ok:false,errors:[e.message]}))
    process.exitCode=1
  }
}
