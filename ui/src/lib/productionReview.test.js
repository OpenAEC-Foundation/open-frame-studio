import test from "node:test";
import assert from "node:assert/strict";
import {daylight} from "./housing.js";
import {frameAudit} from "./frameAudit.js";
import {decodeOrder,saveProfile,useProfile,roundTrip} from "./protocolProfile.js";
import {expectedFields} from "./lineInterface.js";

const status=(f,name)=>frameAudit(false,{housing:true,...f},{}).find(c=>c.name.includes(name)).status;
test("4.147 only eligible vertical area, with no partial result on bad rows",()=>{
  const row="1000;400;1600;2000;20;0,8;0,5";
  const result=daylight([row,row.replace("2000","1999"),row.replace("1600","600")].join("\n"));
  assert.equal(result.value,.4);
  assert.deepEqual(result.rows.map(r=>r.ae),[.4,0,0]);
  for(const s of ["","x",row.replace(";20;",";19;"),row.replace("0,8","1,1"),row.replace("1600","399")])
    assert.equal(daylight(s?row+"\n"+s:s).value,undefined);
});
test("4.35 strict heights and scope of exemptions",()=>{
  for(const [road,roadHeight] of [["strook",4200],["auto",4200],["overig",2200]]){
    const f={road,roadHeight,roadPart:"raam",roomArea:.3};
    const check=patch=>status({...f,...patch},"4.35");
    assert.equal(check({}),"afwijking");
    assert.equal(check({roadHeight:roadHeight+.1}),"binnen grens");
    assert.equal(check({roadPart:"deur"}),"uitgezonderd");
    assert.equal(check({roadPart:"deur",roomArea:.5}),"afwijking");
    assert.equal(check({roadPart:"nooddeur",roomArea:2}),road==="overig"?"uitgezonderd":"afwijking");
    assert.equal(check({roadHeight:null}),"open");
  }
});
test("Mechanical supply, wet rooms and operable opening",()=>{
  const f={supply:"mechanisch",vg:20,low:1.8,middleM:9,high:18,wet:"bad",wetFlow:7,spuiCount:0};
  assert.equal(status(f,"dichtstand"),"open");
  assert.equal(status({...f,shut:"nee"},"dichtstand"),"afwijking");
  assert.equal(status(f,"extra regelstand"),"binnen grens");
  assert.equal(status({...f,middleM:1.8},"Extra stand"),"afwijking");
  assert.equal(status(f,"ventilatie sanitair"),"afwijking");
  assert.equal(status({...f,wet:"wc"},"ventilatie sanitair"),"binnen grens");
  assert.equal(status(f,"te openen"),"afwijking");
});
test("4.125 room thresholds and staircase door",()=>{
  const f={wasteActive:true,wasteArea:1.5,gasActive:true,gasArea:1.2,gasFlow:1.9,stair:"ja",against:"ja"};
  assert.equal(status(f,"Opslag"),"n.v.t.");
  assert.equal(status({...f,wasteArea:1.6,wasteFlow:15.9},"Opslag"),"afwijking");
  assert.equal(status(f,"gasmeter dm"),"afwijking");
  assert.equal(status({...f,gasFlow:2},"gasmeter dm"),"binnen grens");
  assert.equal(status(f,"4.216"),"afwijking");
  assert.equal(status({...f,against:"nee"},"4.216"),"binnen grens");
});
test("Declared evidence does not approve the document",()=>{
  const f={reachable:"ja",resistance:2,envelope:"ja",waterRef:"Rapport"};
  assert.equal(status(f,"5096"),"open");
  assert.equal(status({...f,reachRef:"A",resistance:1},"5096"),"afwijking");
  assert.equal(status(f,"4.118"),"bewijs beoordelen");
});
const item={id:"P1",quantity:1,profile:"A",fit:{stock:{length:900.5,width:90,height:67}},
  setup:{orientation:"buiten onder",stop:"begin",steps:[]},nexus:{groups:[]}};
const batch={line:"WEINIG Conturex / Nexus",model:{name:"Conturex 114"},version:"test",units:"mm",direction:"L"};
const fields=expectedFields(item,batch);
const text="[TEST]\r\n"+fields.map(([name,v],i)=>name+"="+(i===4?"0850,0":v)).join("\r\n");
const sample=(s,hash="a")=>({...decodeOrder(Buffer.from(s)),hash:hash.repeat(64)});
const ref=sample(text),keys=ref.rows.map(r=>r.path);
test("Reusable mapping rejects machine, setup, schema, version and order changes",()=>{
  const profile=saveProfile(item,batch,ref,[keys[0]]);
  const second=sample(text.replace("0850","0900"),"b");
  const check=useProfile(profile,item,batch,second);
  assert.equal(check.different,true);
  assert.deepEqual(check.changed,[keys[4]]);
  assert.equal(check.baselineEqual,false);
  assert.equal(useProfile(profile,item,batch,ref).different,false);
  for(const patch of [{direction:"R"},{version:"other"},{model:{name:"Conturex 124"}}])
    assert.throws(()=>useProfile(profile,item,{...batch,...patch},ref));
  assert.throws(()=>useProfile(profile,{...item,setup:{...item.setup,stop:"einde"}},batch,ref));
  assert.throws(()=>useProfile(profile,item,batch,sample(text+"\nextra=1")));
  assert.throws(()=>saveProfile(item,batch,ref,[keys[0],keys[0]]));
});
test("Offline round trip keeps comma, padding and CRLF, rejects precision loss and unmapped fields",()=>{
  const result=roundTrip(item,batch,ref,keys);
  assert.equal(result.release,false);
  assert.equal(result.preview,text.replace("0850,0","0900,5"));
  assert.throws(()=>roundTrip(item,batch,sample(text.replace("0850,0","0850")),keys));
  assert.throws(()=>roundTrip(item,batch,ref,keys.slice(1)));
  assert.throws(()=>roundTrip(item,batch,sample(text+"\nextra=1"),keys));
});
test("BOM and legacy reference encodings",()=>{
  const value="[Test]\nID=é";
  assert.equal(decodeOrder(Buffer.from("\ufeff"+value,"utf16le")).text,value);
  assert.equal(decodeOrder(Buffer.from(value,"latin1"),"windows-1252").text,value);
  assert.throws(()=>decodeOrder(Buffer.from(value,"latin1")));
});
