import test from "node:test";
import assert from "node:assert/strict";
import { aansluitDoorsnede, aansluitSvg, edgeFields } from "./aansluitDoorsnede.js";
import { detailDefaults, ventPlan } from "./timberSection.js";
import wood from "../../../profiles/wood/meranti.json" with {type:"json"};
import sashes from "../../../profiles/wood/raamhout.json" with {type:"json"};

const profiles=[...wood,...sashes];
function model() {
  const frame={profile:{id:"wood-meranti-67x114"},material:{wood:"meranti"},frameWidth:67,outerWidth:1050,outerHeight:1500};
  const cell={panelType:"turn",openingDirection:"inward",sashDepth:90,sashProfile:{id:"raamhout-69x90"},
    glazing:{panes:[{thicknessMm:4},{thicknessMm:4}]}};
  const fit={sashOuter:{x:53,y:53,width:944,height:1394},day:{x:122,y:122,width:806,height:1256},
    rebate:{x:105,y:105,width:840,height:1290},glass:{x:110,y:110,width:830,height:1280},
    glassThickness:24,beadWidth:17,beadHeight:17,beadPosition:"binnen",sealThickness:2,rebateDepth:51};
  const field={cellIndex:0,rect:{x:67,y:67,width:916,height:1366},fit};
  const draw=(options={},side=3)=>aansluitDoorsnede({frame,cells:[cell],partIds:{cells:["leaf"]}},side,{
    field,profiles,edge:{timberDetail:{...detailDefaults,aboveWater:360,...options}}});
  return {draw,frame,cell,field,fit};
}
const has=(s,kind)=>s.shapes.some(p=>p.kind===kind);
test("inward opening is independent from inside or outside glazing",()=>{
  const {draw,cell,fit}=model();
  for(let side=0;side<4;side++){
    const s=draw({},side);
    for(const part of ["sash","gasket","pane","bead","heel","spacer"]) assert.ok(has(s,part));
    assert.doesNotMatch(aansluitSvg(s),/undefined|NaN|Infinity/);
    assert.ok(s.legend.some(l=>l.kind==="inward"));
  }
  cell.openingDirection="outward";
  assert.ok(draw().legend.some(l=>l.kind==="outward"));
  assert.ok(has(draw(),"heel"));
  fit.beadPosition="buiten";
  assert.ok(!has(draw(),"heel"));
  assert.ok(!has(draw(),"drain"));
});
test("KVT checks are scoped to the side and opening type",()=>{
  const {draw,cell}=model();
  const bad={gap:1.5,stops:12,slope:6,aboveWater:30,ventilation:"none",channel:"none"};
  for(const key of ["freeGap","stops","slope","lowWood","vent","drainage"])assert.ok(draw(bad).notes.includes(key));
  assert.ok(!draw(bad,0).notes.includes("slope"));
  assert.ok(!draw({gap:0.5,stops:15,slope:9,aboveWater:300}).notes.includes("stops"));
  assert.ok(has(draw({},2),"deflector"));
  assert.ok(!has(draw({protectedHead:true},2),"deflector"));
  cell.openingDirection="outward";
  assert.ok(!draw(bad).notes.includes("stops"));
});
test("low threshold, projecting channel and closed door panel use no glass data for the fill",()=>{
  const {draw,cell}=model();
  Object.assign(cell,{panelType:"door",sashDepth:114,panelFilling:{thicknessMm:24,material:"multiplex"}});
  const section=draw({sill:"stone",channel:"large",aboveWater:5});
  for(const part of ["doorLeaf","threshold","tray","leafPanel","panelBead"])assert.ok(has(section,part));
  for(const part of ["pane","heel","spacer"])assert.ok(!has(section,part));
  assert.equal(section.glazingRebate,null);
  assert.ok(!section.notes.includes("lowWood"));
  assert.ok(draw({sill:"wood",channel:"large"}).notes.includes("channelSpace"));
  cell.panelFilling.thicknessMm=60;
  assert.ok(draw().notes.includes("panelConflict"));
});
test("opdek uses catalog contour and does not change the supplied profile",()=>{
  const {draw,cell}=model();
  cell.sashProfile.id="raamhout-69x90-opdek";
  const points=profiles.find(p=>p.id===cell.sashProfile.id).crossSection;
  const s=draw({},0);
  assert.equal(s.opdek,true);
  assert.deepEqual(s.shapes.find(p=>p.kind==="sash").points,points.map(([x,y])=>[53+x,32+y]));
});
test("system sections and sliders never receive a timber approximation",()=>{
  const {draw,cell,frame}=model();
  cell.panelType="sliding";
  assert.ok(draw().notes.includes("otherSystem"));
  cell.panelType="turn";frame.material="pvc";
  assert.ok(!has(draw(),"sash"));
});
test("ventilation proposals meet spacing and area for each pane",()=>{
  for (const width of [250,800,1000,1900,3000]) {
    const plan=ventPlan(width,"holes");
    assert.ok(plan.count>=2 && plan.pitch<=180 && plan.area>=width*0.3);
    assert.ok(plan.inset>=50 && plan.inset<=100);
    assert.ok(ventPlan(width,"slots").area>=width*0.3);
  }
  assert.equal(ventPlan(95,"holes"),null);
  assert.equal(ventPlan(900,"none"),null);
});
test("right side of a pair follows the second fit",()=>{
  const {frame,field}=model();
  field.secondFit={...field.fit,beadPosition:"buiten"};
  assert.equal(edgeFields(frame,[field],1)[0].fit,field.secondFit);
  assert.equal(edgeFields(frame,[field],0)[0].fit,field.fit);
});

test("measured hanging gaps are independent from rebate clearance",()=>{
  const {draw,cell}=model();
  cell.hardwareSet={hinges:{side:"left"}};
  assert.equal(draw({},0).joint.nominal,2);
  assert.equal(draw({},1).joint.nominal,3);
  assert.equal(draw({},2).joint.nominal,2);
  const measuredGaps={leaf:5};
  assert.ok(draw({measuredGaps}).notes.includes("hangingGap"));
  cell.openingDirection="outward";
  assert.equal(draw({},3).joint.nominal,6);
  assert.ok(!draw({measuredGaps}).notes.includes("hangingGap"));
  cell.panelType="turn_tilt";
  assert.equal(draw().joint.kind,"hardwareGap");
  assert.ok(!draw({measuredGaps}).notes.includes("hangingGap"));
});

test("glaslatdetails en folie worden per zijde uit de set gelezen",()=>{
 const {frame,cell,field}=model();
 const k={frame,cells:[cell],studio:{details:[{bead:"cover",folieBuiten:{length:170,offset:8}}, {},{},{}]}};
 const draw=i=>aansluitDoorsnede(k,i,{field,profiles,edge:{folieBuiten:"dampopen"}});
 const section=draw(0);
 assert.ok(section.legend.some(x=>x.detail?.includes("Opdeklat 9-4")));
 assert.ok(!draw(1).legend.some(x=>x.detail?.includes("Opdeklat")));
 const points=section.shapes.find(x=>x.kind==="folie").points;
 assert.equal(points[2][1]-points[1][1],170);
 assert.equal(points[0][1],6);
});
test("renovatieprofielen hebben een afzonderlijke diepte en sponning",()=>{
 for(const depth of [57,67]){
 const p=sashes.find(v=>v.id==="raamhout-studie-"+depth+"x80");
 assert.equal(p.width,80);assert.equal(p.depth,depth);
 assert.equal(p.sponning.width,depth-14);
 assert.equal(p.sponning.depth,17);
 assert.equal(p.glaslatWidth,15);
 }
});

test("door stile is wider than its depth and a catalogue groove survives the stop",()=>{
 const {cell,fit,draw}=model();
 const p=profiles.find(p=>p.id==="deurhout-studie-114x67");
 Object.assign(cell,{panelType:"door",sashDepth:p.depth,sashProfile:{id:p.id}});
 fit.day.width=fit.sashOuter.width-2*p.width;
 fit.rebate.width=fit.day.width+34;
 fit.glass.width=fit.day.width+24;
 for(const direction of ["inward","outward"]){
   cell.openingDirection=direction;
   for(let i=0;i<4;i++){
     const section=draw({},i);
     const points=section.shapes.find(s=>s.kind==="doorLeaf").points;
     const span=axis=>Math.max(...points.map(p=>p[axis]))-Math.min(...points.map(p=>p[axis]));
     assert.equal(span(i<2?0:1),114);
     assert.equal(span(i<2?1:0),67);
     assert.ok(has(section,"pane")&&has(section,"bead"));
   }
 }
 const extra={...p,id:"custom-groove",crossSection:[[0,0],[20,0],[20,4],[25,4],[25,0],...p.crossSection.slice(1)]};
 profiles.push(extra);
 try{
   cell.sashProfile.id=extra.id;
   cell.openingDirection="inward";
   assert.ok(draw({},0).shapes.find(s=>s.kind==="doorLeaf").points.some(([x,z])=>x===73&&z===59));
 }finally{profiles.pop()}
});

test("door studies retain backing and bead bearing with 24 mm glass and 2 mm seals",()=>{
 for(const id of ["deurhout-studie-114x67","deurhout-studie-118x54"]){
   const p=profiles.find(v=>v.id===id);
   const {draw,cell,fit}=model();
   Object.assign(cell,{panelType:"door",sashDepth:p.depth,sashProfile:{id}});
   fit.day.width=fit.sashOuter.width-2*p.width;
   fit.rebate.width=fit.day.width+34;
   fit.glass.width=fit.day.width+24;
   fit.rebateDepth=p.sponning.width;
   fit.beadWidth=p.glaslatWidth;
   const section=draw({},0);
   assert.ok(has(section,"doorLeaf")&&has(section,"bead"));
   assert.ok(!section.notes.includes("glazingSize"));
   assert.equal(p.depth-p.sponning.width,p.achterhout);
 }
});

test("Renoraam 40 mm seal seat, tilt-turn groove and bottom rails survive the assembled section",()=>{
  for(const depth of [57,67]){
    const {draw,cell,fit}=model();
    const p=profiles.find(v=>v.id==="raamhout-studie-"+depth+"x80");
    Object.assign(cell,{sashProfile:{id:p.id},sashDepth:depth,openingDirection:depth===57?"outward":"inward"});
    fit.day.width=fit.sashOuter.width-160;
    fit.rebate.width=fit.day.width+34;
    fit.glass.width=fit.day.width+24;
    fit.rebateDepth=depth-14;fit.beadWidth=15;
    const points=side=>draw({},side).shapes.find(s=>s.kind==="sash").points;
    const pts=points(0);
    assert.ok(pts.some(([x,z])=>depth===57?x===79&&z===32:x===82.8&&z===111));
    assert.ok(points(3).length>pts.length);
    assert.ok(draw({},0).legend.some(v=>v.detail?.includes("referentiedetail")));
  }
});
