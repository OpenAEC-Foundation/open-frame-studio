import test from "node:test";
import assert from "node:assert/strict";
import {grid,pressure} from "./spanGrid.js";
import {spanCheck} from "./spanCheck.js";
import {frameAudit,centralDemand} from "./frameAudit.js";
import {models,machineFit,readFields,compareFields} from "./lineInterface.js";
import {lineSetup} from "./lineSetup.js";
import {readFileSync} from "node:fs";

const plan={outer:[5100,3200]};
const f={table:"30.1.1",adjacentA:733,adjacentB:733,memberWidth:67,memberDepth:90,wind:1,spanLength:2000,spanBasis:true,glassLoad:25};
test("All published values survive and design limits never rise with pressure",()=>{
  let cells=0,noted=0,capped=0;
  for(const [table,row] of Object.entries(grid)){
    row.values.forEach((cols,i)=>cols.forEach((value,j)=>{
      const bay=400+200*i-row.width;
      const result=spanCheck({...f,table,memberWidth:row.width,memberDepth:row.depth,wind:pressure[j],adjacentA:bay,adjacentB:bay});
      assert.equal(result.published,value);
      assert.equal(result.limit,Math.min(...cols.slice(0,j+1)));
      if(result.note)noted++;
      if(result.limit<value)capped++;
      cells++;
    }));
  }
  assert.equal(cells,7056);assert.equal(noted,8);assert.equal(capped,5);
  const x={...f,table:"30.7.6",memberWidth:90,memberDepth:102,adjacentA:310,adjacentB:310,wind:1.7,spanLength:2654};
  assert.equal(spanCheck(x).published,2655);
  assert.equal(spanCheck(x).limit,2650);
  assert.match(spanCheck(x).issue,/beoordeling/);
  assert.equal(spanCheck({...x,spanLength:2650}).issue,undefined);
});
test("KVT 30 adjacent spans, bilinear interpolation and bounds",()=>{
  assert.equal(spanCheck(f).limit,1980);
  const mid=spanCheck({...f,adjacentB:533,wind:1.1});
  assert.equal(mid.limit,(2240+2050+1980+1810)/4);
  for(const changes of [{wind:2.66},{glassLoad:25.01},{memberWidth:70},{adjacentA:4000},{spanBasis:false},{wind:undefined}])
    assert.ok(spanCheck({...f,...changes}).issue);
  assert.equal(frameAudit(true,{...f,span:true},plan).find(r=>r.name.includes("30.5")).status,"afwijking");
});
test("Natural ventilation and central peak remain distinct",()=>{
  assert.equal(centralDemand("10;1\n5;0").required,21);
  assert.equal(centralDemand("20;0\n20;0").required,25.2);
  assert.equal(centralDemand("20;0\n20;"),null);
  const r=frameAudit(false,{housing:true,vg:20,supply:"standen",low:1.8,middleA:1,middleB:3.5,high:18,transfer:true,fresh:9},plan);
  const status=s=>r.find(row=>row.name.includes(s)).status;
  assert.equal(status("rechtstreeks buiten"),"binnen grens");
  assert.equal(status("Instelstand A"),"afwijking");
  assert.equal(status("Onderling verschil"),"binnen grens");
  assert.equal(status("verdunningsfactor"),"open");
});
test("Glazing block and nose spacer checks use selected glass",()=>{
  const results=frameAudit(true,{setting:true,setW:25,setL:50,setGap:5,setT:5,setShore:90,setMaterial:"kunststof",
    side:"buiten",noseBlock:"schijf",noseBlockD:24,noseBlockT:5,noseShore:80},plan,{thicknessMm:24});
  for(const title of ["Stelblokbreedte","Schijfdiameter"])assert.equal(results.find(t=>t.name===title).status,"afwijking");
  assert.equal(results.find(t=>t.name==="Stelblokdikte").status,"binnen grens");
});
test("Machine envelopes distinguish base, double and repositioning cycles",()=>{
  const options={travel:7000,cxLength:0,cxWidth:0,cxHeight:0,toolMass:12,toolLength:290,toolDiameter:280,exchange:true};
  const item={setup:{size:[1700,90,68]},trialStock:{length:250,width:68,height:90}};
  const issues=(model,m={})=>machineFit(item,{...options,...m},models.find(v=>v.name===model)).issues;
  assert.equal(issues("WindowMaster 20 / 3600").length,1);
  assert.equal(issues("WindowMaster 30 / 3600").length,0);
  assert.equal(issues("Conturex 125 Vario",{dual:true}).length,1);
  assert.equal(issues("Conturex 126 Vario",{dual:true}).length,0);
  assert.equal(issues("Conturex 124",{toolDiameter:281}).length,1);
  assert.match(issues("Conturex 124",{cxLength:1400}).join(" "),/Overpak/);
  assert.equal(models.length,11);
});
test("Avoid ambiguous source mappings and executable XML declarations",()=>{
  const fields=readFields("[DRUCK]\nTest=00123\nMass=90,5");
  const names=[["Stuk","00123"],["Hoogte",90.5]];
  assert.deepEqual(compareFields(names,fields,fields.map(r=>r.path)).map(r=>r.status),["gelijk","gelijk"]);
  assert.deepEqual(compareFields(names,fields,["[DRUCK]/Test","[DRUCK]/Test"]).map(r=>r.status),["dubbel","dubbel"]);
  assert.throws(()=>readFields("[DRUCK]\nId=1\nId=2"));
  assert.throws(()=>readFields("<!DOCTYPE x><x/>"));
});
test("Grooves are clipped to separate members without losing length",()=>{
  for(const i of [1,2]){
    const p=JSON.parse(readFileSync(new URL("../../../docs/Werkplaats/P"+i+".json",import.meta.url)));
    for(const orientation of ["buiten boven","buiten onder"])for(const stop of ["begin","einde"]){
      let sum=0;
      for(const part of p.parts){
        const s=lineSetup(part,{orientation,stop},new Set());
        for(const op of s.steps){
          for(const pt of op.coords)assert.ok(pt.every((v,k)=>v>=0&&v<=s.size[k]));
          if(op.kind==="groove")sum+=op.length;
        }
      }
      assert.equal(sum,700);
    }
  }
});
