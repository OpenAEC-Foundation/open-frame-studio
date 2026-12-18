import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import init from "replicad-opencascadejs";
import {planar,stepFaces} from "./hsCadReaders.js";
import {lockCadCurrent,lockCadValues,compareCase,nemefEans,orderArticle} from "./lockCad.js";

const read=p=>new Uint8Array(readFileSync(new URL(p,import.meta.url)));
const fixture=ext=>read("../../../docs/CAD-invoer/TEST-4139."+ext);
const measure=(doc,kind,options={})=>lockCadValues(doc,{kind,model:"4139",setA:true,...options});

test("Nemef EAN matches article, family and mounting sheet",()=>{
  assert.equal(Object.keys(nemefEans).length,6);
  for(const [ean,article] of Object.entries(nemefEans)){
    const model=article.slice(1,5);
    assert.equal([...ean].reduce((n,c,i)=>n+(i%2?3:1)*Number(c),0)%10,0);
    assert.equal(orderArticle({ean},model,false),article);
    assert.equal(orderArticle({ean},model==="4119"?"4139":"4119",false),null);
    assert.equal(orderArticle({ean},"4139",true),article==="9413917531"?article:null);
  }
  assert.equal(orderArticle({ean:"8713515123401"},"4139",true),null);
});
test("DXF plate and cylinder datum, units and revision",()=>{
  const d=planar(fixture("dxf"));
  assert.deepEqual(measure(d,"plate",{layer:"PLAAT"}),[13,225]);
  assert.deepEqual(measure(d,"plate",{reverse:true,origin:239}),[14,226]);
  assert.deepEqual(measure(d,"pc"),[75,17]);
  assert.throws(()=>measure(d,"pilot"),/STEP/);
  assert.throws(()=>measure(d,"pc",{setA:false}),/boorcirkels/);
  assert.throws(()=>measure(d,"pc",{model:"4119"}),/uitvoering/);
  assert.throws(()=>measure({...d,scale:null},"plate"),/eenheid/);
  d.rows.push(d.rows[0]);
  assert.throws(()=>measure(d,"plate"),/twee gelijke/);
});

test("STEP bore floors, body separation and bolt envelopes",async()=>{
  const wasmBinary=read("../../node_modules/replicad-opencascadejs/dist/replicad_single.wasm");
  const oc=await init({wasmBinary});
  const d=stepFaces(oc,fixture("step"));
  const body=stepFaces(oc,read("../../../docs/CAD-invoer/TEST-kast-81.step"));
  const l={plateTop:920,caseTop:960,height:150,width:19,depth:79};
  assert.throws(()=>compareCase(d,l),/alleen de slotkast/);
  assert.deepEqual(compareCase(body,l),{height:150,width:17,depth:81,margins:[0,0,1,-2],conflict:true});
  assert.deepEqual(compareCase(body,{...l,width:18,depth:82}).margins,[0,0,0.5,1]);
  assert.equal(compareCase(body,l,{origin:230,reverse:true}).margins[0],0);
  assert.equal(compareCase(body,{...l,depth:82},{origin:2}).conflict,true);
  assert.deepEqual(measure(d,"pilot"),[13,225,2.5,30]);
  assert.deepEqual(measure(d,"bolts"),[84,22,9,12,128,22,9,20]);
  assert.throws(()=>measure({...d,planes:[]},"pilot"),/boorbodem/);
  assert.throws(()=>measure({...d,bodies:d.bodies.slice(0,2)},"bolts"),/volumes/);
  d.bodies[0][1][2]=34;
  assert.throws(()=>measure(d,"pilot"),/doorlopende/);
});

test("Trace follows model, variant, article, hash and measured values",()=>{
  const l={model:"4139",revision:"9413917531_A",screws:{upper:13,lower:225}};
  const r={variant:"4139/9413917531_A",article:"9413917531",kind:"plate",values:[13,225],sha256:"a".repeat(64)};
  assert.ok(lockCadCurrent(l,r));
  for(const delta of [{article:"9411917531"},{article:"9413917501"},{variant:"4139/matrix"},{sha256:""},{values:[13,226]},{values:null}])
    assert.ok(!lockCadCurrent(l,{...r,...delta}));
});
