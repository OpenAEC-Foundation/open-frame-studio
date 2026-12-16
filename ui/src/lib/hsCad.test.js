import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import init from "replicad-opencascadejs";
import { LibreDwg } from "@mlightcad/libredwg-web";
import create from "../../node_modules/@mlightcad/libredwg-web/wasm/libredwg-web.js";
import { planar, stepFaces } from "./hsCadReaders.js";
import { mapCad, settings } from "./hsCad.js";

const read = path => new Uint8Array(readFileSync(new URL(path, import.meta.url)));
const fixture = ext => read("../../../docs/CAD-invoer/Proefmal." + ext);
const study = {input:{fb:1538,system:"gu"},installed:{depth:68,stile:90}};
const expected = {
  axes:[125,265,1273,1413],
  pockets:[[36,350,22,32],[1152,350,22,32]],
  drills:[111,215,295,1220,1440].map(x=>[x,0,4,48])
};
const parse = (doc,opt={}) => mapCad(doc,{...settings(doc,1538),...opt},study);

test("DXF in mm, inclusief omgekeerde sluitrichting",()=>{
  const doc=planar(fixture("dxf"));
  assert.deepEqual(parse(doc),expected);
  assert.deepEqual(parse(doc,{origin:1538,reverse:true}).drills.map(b=>b[0]),[98,318,1243,1323,1427]);
  assert.throws(()=>parse(doc,{scale:null}),/eenheid/);
  assert.throws(()=>parse(doc,{origin:1000}),/buiten/);
  assert.throws(()=>mapCad(doc,settings(doc,1538),{...study,input:{fb:1538,system:"ro"},mills:[417.5,365]}),/Roto/);
});

test("Geen impliciete boordiepte of boring in de verbinding",()=>{
  const doc=planar(fixture("dxf"));
  const drill=doc.rows.find(r=>r.x===1440);
  drill.x=1450;
  assert.throws(()=>parse(doc),/verbinding/);
  drill.layer="BOOR";
  assert.throws(()=>parse(doc),/diepte/);
  drill.layer="ONBEKEND";
  assert.equal(parse(doc).drills.length,4);
});

test("Losse lijnen en halve bogen vormen alleen een groef bij gesloten contour",()=>{
  const arc=(x,a,b)=>[0,"ARC",8,"GROEF_DEPTH_32",10,x,20,0,40,11,50,a,51,b];
  const line=y=>[0,"LINE",8,"GROEF_DEPTH_32",10,47,20,y,11,375,21,y];
  const readLoop=(...entities)=>planar(new TextEncoder().encode(
    [0,"SECTION",2,"ENTITIES",...entities.flat(),0,"ENDSEC",0,"EOF"].join("\n")));
  const ends=[arc(47,90,270),arc(375,270,90)];
  assert.deepEqual(parse(readLoop(...ends,line(11),line(-11)),{scale:1,
    layers:{"GROEF_DEPTH_32 · groef":{role:"pockets",depth:32}}}).pockets,[expected.pockets[0]]);
  assert.equal(readLoop(...ends,line(11)).rows.length,0);
  assert.equal(readLoop(arc(47,270,90),ends[1],line(11),line(-11)).rows.length,0);
});

const detail=name=>planar(read("../../../docs/CAD-montage/"+name+".dxf"));
const mounted={...study,installed:{...study.installed,spindle:45,height:1005,moving:{height:2180}}};
test("Montagepunten, greephart en vrije contour van een gedraaid detail",()=>{
  const doc=detail("Montage");
  const opt=settings(doc,1538);
  const a=mapCad(doc,opt,mounted);
  assert.deepEqual(a.datum,[400,165,90]);
  assert.deepEqual(a.lock,[22,226,62,-12]);
  assert.deepEqual(a.axes,expected.axes);
  assert.deepEqual(a.drills,expected.drills);
  assert.deepEqual(a.contours[0].points[3],[590,16]);
  assert.equal(a.contours[0].depth,14);
  const polygon=doc.rows.find(r=>r.kind==="POLYGON");
  const original=polygon.pts;
  polygon.pts=[original[0],original[3],original[1],original[4]];
  assert.throws(()=>mapCad(doc,opt,mounted),/snijdt/);
  polygon.pts=original.map(([x,y])=>[x,y-300]);
  assert.throws(()=>mapCad(doc,opt,mounted),/bewerkingszone/);
  polygon.pts=original;
  doc.rows.find(r=>r.layer==="EINDPUNT").y+=3;
  assert.throws(()=>mapCad(doc,opt,mounted),/Montagepunten/);
});
test("Rekenproeven op basis van SI fig. 25 en Roto IMO 324 blad 76",()=>{
  for(const [system,pocket] of [["si",[22,100,62,-20]],["ro",[22,232,32-7.5,-2]]]){
    const doc=detail(system.toUpperCase()+"-rekenproef"),opt=settings(doc,1538);
    const h={...mounted,input:{fb:1538,system},pocket};
    assert.deepEqual(mapCad(doc,opt,h).lock,pocket);
    assert.throws(()=>mapCad(doc,opt,{...h,pocket:[22,232,18,-2]}),/slotkast/);
    if(system==="si")assert.throws(()=>mapCad(doc,opt,mounted),/Freeswijze/);
  }
});

test("DWG via LibreDWG geeft dezelfde ordermal",async()=>{
  const wasmBinary=read("../../node_modules/@mlightcad/libredwg-web/wasm/libredwg-web.wasm");
  const lib=LibreDwg.createByWasmInstance(await create({wasmBinary}));
  assert.deepEqual(parse(planar(lib.dwg_write_dxf(fixture("dwg")))),expected);
});

test("STEP vereist passend profiel en rechte groefwanden",async()=>{
  const wasmBinary=read("../../node_modules/replicad-opencascadejs/dist/replicad_single.wasm");
  const doc=stepFaces(await init({wasmBinary}),fixture("step"));
  assert.deepEqual(parse(doc),expected);
  assert.equal(settings(doc,1538,study.installed).auto,true);
  assert.deepEqual(parse(doc,{reverse:true}).drills.map(b=>b[0]),[98,318,1243,1323,1427]);
  assert.throws(()=>mapCad(doc,settings(doc,1538),{...study,installed:{depth:80,stile:90}}),/dwarsmaat/);
  assert.throws(()=>parse({...doc,planes:[]}),/zijwanden/);
});
