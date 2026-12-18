import test from "node:test";
import assert from "node:assert/strict";
import { capture,differences,changed,emptyWorkshop,addBatch,allocated,libraryIssues,materialKey,discrepancies,measurements } from "./workshop.js";
import { aansluitDoorsnede, edgeFields, aansluitSvg } from "./aansluitDoorsnede.js";
import profiles from "../../../profiles/wood/meranti.json" with { type:"json" };

const frame={profile:{id:"wood-meranti-67x114"},material:{wood:"meranti"},outerWidth:1200,outerHeight:1400,frameWidth:67};
const k={id:"test",mark:"A",name:"Test",frame,partIds:{cells:["cell-1"]}};
const row={k,panes:1,area:1.12345,cuts:1,panels:0,production:{
  glassList:[{pieceId:"A-V1",widthMm:800,cellIndex:0}],
  cutList:[{pieceId:"A-SL",grossLengthMm:1300,arc:{}}],hardwareList:[]}};
test("renaming keeps production identity, changes in glass and wall invalidate the baseline",()=>{
  const original=capture([row]);
  const next=structuredClone(row);
  next.k.mark="B";next.production.glassList[0].pieceId="B-V1";next.production.cutList[0].pieceId="B-SL";
  const compare=()=>changed({revisions:[{id:"r",frames:original}]},{baseline:"r"},k.id,capture([next])[k.id]);
  assert.equal(compare(),false);
  next.production.glassList[0].widthMm=801;
  assert.equal(compare(),true);
  assert.match(differences(original,capture([next]))[1].key,/Breedte/);
  next.k.frame.edges=[{randsponningWidth:63}];
  assert.ok(differences(original,capture([next])).some(d=>d.key==="Links rand · Sponningbreedte"));
});
test("12 units split over two buildings with unique IDs, no over-allocation",()=>{
  const w=emptyWorkshop();
  w.revisions.push({id:"r",frames:capture([row])});
  const add=(building,n)=>addBatch(w,k.id,"r","D1",building,"",12,n,building==="B");
  add("A",5);add("B",7);
  assert.throws(()=>add("C",1));
  assert.equal(allocated(w,k.id),12);
  assert.equal(new Set(w.batches.flatMap(b=>b.units.map(u=>u.id))).size,12);
  assert.equal(w.batches[1].units[0].mirrored,true);
});
test("library and workshop drawing checks use production values",()=>{
  const lib={material:materialKey(k),profile:frame.profile.id,hardware:"sluitplaat",limit:1200,curved:false};
  assert.equal(libraryIssues(row,lib).length,3);
  assert.deepEqual(discrepancies(row,measurements(row)),[]);
  assert.equal(discrepancies(row,{...measurements(row),ruiten:2}).length,1);
});
test("wall and fixed glazing dimensions on all sides and SVG",()=>{
  const field={cellIndex:0,rect:{x:67,y:67,width:1066,height:1266},
    fit:{day:{x:67,y:67,width:1066,height:1266},glass:{x:55,y:55,width:1090,height:1290},
      glassThickness:24,beadWidth:17,beadHeight:17,sealThickness:2,beadPosition:"binnen",rebateDepth:51}};
  const edge={customRebate:true,randsponningType:"kalksponning",randsponningWidth:60,randsponningDepth:8};
  for(let side=0;side<4;side++){
    assert.equal(edgeFields(frame,[field],side).length,1);
    const section=aansluitDoorsnede(k,side,{profiles,edge,field});
    assert.equal(section.rebate.margin,27);
    assert.deepEqual(section.dimensions.map(d=>d.label),[67,114,60,8,17,51]);
    assert.ok(section.shapes.some(s=>s.kind==="pane"));
    assert.doesNotMatch(aansluitSvg(section),/NaN|undefined/);
  }
  assert.ok(aansluitDoorsnede(k,0,{profiles,edge:{...edge,randsponningDepth:51}}).notes.includes("rebateConflict"));
  field.fit.glassThickness=55;
  assert.ok(aansluitDoorsnede(k,0,{profiles,edge,field}).notes.includes("glassConflict"));
});
