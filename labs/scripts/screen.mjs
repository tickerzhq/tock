// Offline only. No Worker bindings or changes to published batch files.
import assert from "node:assert/strict";
import {createHash,randomUUID} from "node:crypto";
import {readFileSync,writeFileSync,linkSync,unlinkSync} from "node:fs";
import {join} from "node:path";
import {train,encode,decode,TRAIN,TEST,latentExchange} from "../engine/signals.ts";
import {selectMessages,shuffledTraining,learnTranslation} from "../engine/translate.ts";
import {neural} from "../engine/neural.ts";

const hash=x=>createHash("sha256").update(x).digest("hex");
const sources=["screen.mjs","batch.mjs","../engine/signals.ts","../engine/neural.ts","../engine/translate.ts"];
const lineage=Object.fromEntries(sources.map(p=>[p,hash(readFileSync(new URL(p,import.meta.url)))]));
const id=data=>hash(JSON.stringify(data));

function candidate(seed){
  const parents=[2*seed,2*seed+1];
  const a=train(parents[0]),b=train(parents[1]);
  let margin=Infinity;
  for(const weights of [a.sender,b.sender,b.receiver]){
    for(let i=0;i<64;i+=8){
      const row=weights.slice(i,i+8).map(Math.abs);
      margin=Math.min(margin,2*Math.max(...row)-row.reduce((x,y)=>x+y,0));
    }
  }
  return {seed,parents,margin,flag:margin<=0};
}

// Persist the existing engine's complete result plus pattern-level witnesses.
function evaluate(seed){
  const result=neural(seed);
  const a=train(2*seed),b=train(2*seed+1);
  const pool=shuffledTraining(TRAIN,seed);
  const calibration=selectMessages(pool.map(x=>encode(a.sender,x)),4).map(i=>pool[i]);
  const translate=learnTranslation(calibration.map(x=>[encode(a.sender,x),encode(b.sender,x)]));
  const latent=latentExchange(a.sender,b.sender,b.receiver,pool.slice(0,16),TEST);
  const patterns=TEST.map((x,i)=>{
    const send=encode(a.sender,x),translated=translate(send);
    return {x,send,translated,partnerA:decode(a.receiver,send),partnerB:decode(b.receiver,encode(b.sender,x)),
      chosen4:decode(b.receiver,translated),latent16:latent.predictions[i],message:latent.messages[i]};
  });
  for(const [key,field] of [["partners","partnerA"],["chosen4","chosen4"],["latent16","latent16"]]){
    assert.equal(result[key],patterns.filter(p=>p.x===p[field]).length);
  }
  const excess=patterns.filter(p=>p.partnerA===p.x&&p.partnerB===p.x&&p.chosen4!==p.x).length;
  return {result,calibration,latentCalibration:pool.slice(0,16),patterns,excess};
}

export function experiment(start,n,budget,compare=false){
  assert([start,n,budget].every(Number.isSafeInteger)&&start>=1&&start+n<=2**31&&
    budget>=1&&budget<=n&&n<=4096&&typeof compare==="boolean","invalid screen limits");
  const pool=Array.from({length:n},(_,i)=>candidate(start+i));
  const rank=[...pool].sort((a,b)=>Number(b.flag)-Number(a.flag)||a.seed-b.seed);
  const results=new Map(),arms={};
  function query({seed}){
    if(!results.has(seed))results.set(seed,evaluate(seed));
    return results.get(seed);
  }
  function score(rows){
    const selected=rows.slice(0,budget);
    const observations=selected.map(query);
    return {seeds:selected.map(x=>x.seed),
      failures:observations.filter(x=>x.result.chosen4<x.result.total).length,
      excessFailures:observations.filter(x=>x.excess>0).length};
  }
  arms.fixed=score(rank);
  const steps=[];
  if(compare){
    arms.ascending=score(pool);
    arms.random=score(shuffledTraining(pool,0));
    const groups=[pool.filter(x=>!x.flag),pool.filter(x=>x.flag)];
    const prior=[[1,1],[1,1]],adaptive=[];
    for(let i=0;i<budget;i++){
      const upper=prior.map(([a,b],k)=>groups[k].length?a/(a+b)+Math.sqrt(a*b/((a+b)**2*(a+b+1))):-1);
      const k=Number(upper[1]>=upper[0]),row=groups[k].shift();
      const {result}=query(row);
      const failed=result.chosen4<result.total;
      prior[k][failed?0:1]++;
      steps.push({seed:row.seed,upper,failed});
      adaptive.push(row);
    }
    arms.adaptive=score(adaptive);
  }
  const data={schema:"labs.screen.v1",lineage,start,n,budget,compare,pool,arms,steps,results:[...results.values()]};
  return {id:id(data),data};
}

// Strict replay checks every field, including selected and skipped seeds.
export function verify(record){
  const {start,n,budget,compare}=record.data;
  assert.equal(record.id,id(record.data));
  assert.deepEqual(record,experiment(start,n,budget,compare));
}

export function save(dir,record){
  const file=join(dir,record.id+".json"),tmp=join(dir,randomUUID()+".tmp");
  const bytes=JSON.stringify(record)+"\n";
  writeFileSync(tmp,bytes,{flag:"wx",mode:0o600,flush:true});
  try{
    linkSync(tmp,file);
  }catch(e){
    if(e.code!=="EEXIST")throw e;
    assert.equal(readFileSync(file,"utf8"),bytes,"archive conflict");
  }finally{unlinkSync(tmp);}
  return file;
}

export function runScreen(args){
  const [dir,start,n,budget,option]=args;
  assert(args.length===4||(args.length===5&&option==="--compare"),
    "screen EXISTING_DIRECTORY START POOL BUDGET [--compare]");
  const record=experiment(Number(start),Number(n),Number(budget),option==="--compare");
  const file=save(dir,record);
  console.log(JSON.stringify({file,id:record.id,arms:record.data.arms}));
}
