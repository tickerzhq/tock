import test from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,writeFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {experiment,verify,save} from "../scripts/screen.mjs";

test("fixed screen, exact archived results and deterministic replay",()=>{
  const record=experiment(12600,16,4,true);
  const {pool,arms,results}=record.data;
  const archive=JSON.parse(readFileSync(new URL("../public/neural.json",import.meta.url)));
  for(const row of results)assert.deepEqual(row.result,archive.rows[row.result.seed-archive.start]);
  for(const arm of Object.values(arms)){
    assert.equal(new Set(arm.seeds).size,4);
    assert.equal(arm.seeds.length,4);
  }
  assert.deepEqual(arms.fixed.seeds,[...pool.filter(p=>p.flag),...pool.filter(p=>!p.flag)].slice(0,4).map(p=>p.seed));
  assert.deepEqual(experiment(12600,16,4).data.arms,{fixed:arms.fixed});
  verify(record);
});

test("reject invalid limits, corruption, duplicate selections and truncated witnesses",()=>{
  for(const args of [[0,1,1],[1,4097,1],[1,1,2],[1,2,0],[1.5,2,1],[2**31,2,1]])assert.throws(()=>experiment(...args));
  const record=experiment(12600,3,2);
  assert.throws(()=>verify({...record,id:"bad"}));
  for(const mutate of [d=>d.schema="future",d=>d.arms.fixed.seeds.fill(12600),d=>d.results[0].patterns.pop(),d=>d.pool[0].parents.reverse()]){
    const data=structuredClone(record.data);
    mutate(data);
    const id=createHash("sha256").update(JSON.stringify(data)).digest("hex");
    assert.throws(()=>verify({id,data}));
  }
});

test("runner requires explicit screen and keeps existing records immutable",t=>{
  const dir=mkdtempSync(join(tmpdir(),"labs-screen-"));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const run=(...args)=>spawnSync(process.execPath,["scripts/batch.mjs",...args],{cwd:new URL("../",import.meta.url),encoding:"utf8"});
  assert.notEqual(run("screen",dir,"1","8","2","--bad").status,0);
  assert.deepEqual(readdirSync(dir),[]);
  const result=run("screen",dir,"1","8","2");
  assert.equal(result.status,0,result.stderr);
  const {file}=JSON.parse(result.stdout),record=JSON.parse(readFileSync(file));
  assert.equal(record.data.results.length,2);
  verify(record);
  assert.equal(save(dir,record),file);
  writeFileSync(file,"conflict");
  assert.throws(()=>save(dir,record),/archive conflict/);
  assert.equal(readFileSync(file,"utf8"),"conflict");
  assert.equal(readdirSync(dir).length,1);
});
