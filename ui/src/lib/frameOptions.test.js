import test from "node:test";
import assert from "node:assert/strict";
import * as THREE from "three";
import {encodeLabel,labelRows} from "./barcode.js";
import {sectionPlane,sectionCapsAt} from "../components/viewer3d/systemSection.js";
import {HOME_DIRECTION,anglesForDirection,orbitOrientation,applyViewerCamera} from "../components/viewer3d/viewerCamera.js";
import designs from "../../../profiles/wood/ontwerp.json" with {type:"json"};

test("Code 128 retains the printed mark, quiet zones and order quantities",()=>{
  const rows=[{k:{mark:"00128",name:"Hal"},production:{cutList:[{pieceId:"00128-L",quantity:2,profileName:"Stijl"}]}}];
  assert.equal(labelRows(rows,false)[0].code,"00128");
  assert.deepEqual(labelRows(rows,true),[{title:"00128 · Stijl",code:"00128-L",copies:2}]);
  const encoded=encodeLabel("00128");
  assert.match(encoded.path,/^M10 /);
  assert.notEqual(encoded.path,encodeLabel("128").path);
  for(const s of ["","A\nB","é","a".repeat(45)]) assert.equal(encodeLabel(s),null);
});

test("outside view keeps project left on screen left",()=>{
  const camera=new THREE.PerspectiveCamera();
  applyViewerCamera(camera,orbitOrientation(anglesForDirection(HOME_DIRECTION)),[0,0,0],500,1,100);
  assert.ok(camera.position.z<0);
  assert.ok(new THREE.Vector3(40,0,0).project(camera).x<0);
});

for (const axis of ["x","y","z"]) test("section "+axis+" follows nested stock under reflection",()=>{
  const frame=new THREE.Group(),parent=new THREE.Group();
  frame.scale.x=-1;
  frame.position.set(13,20,50);
  parent.position.set(25,-25,25);
  parent.rotation.z=.2;
  frame.add(parent);
  parent.add(new THREE.Mesh(new THREE.BoxGeometry(10,10,10)));
  const at=axis==="y"?-25:25;
  const caps=sectionCapsAt(THREE,frame,25,axis,true);
  assert.equal(caps.children.length,1);
  const box=new THREE.Box3().setFromObject(caps);
  assert.equal(box.min[axis],at);
  assert.equal(box.max[axis],at);
  const p=new THREE.Vector3(25,-25,25);
  p[axis]+=axis==="z"?-2:2;
  const world=frame.localToWorld(p);
  assert.ok(sectionPlane(THREE,frame,axis,at).distanceToPoint(world)<0);
  assert.ok(sectionPlane(THREE,frame,axis,at,true).distanceToPoint(world)>0);
});

test("14.01 fixed light has open drainage, shoulder offset and head groove",()=>{
  const [jamb,head,sill]=designs;
  for (const p of designs) {
    assert.equal(Math.max(...p.crossSection.map(x=>x[0])),p.width);
    assert.equal(Math.max(...p.crossSection.map(x=>x[1])),p.depth);
  }
  assert.ok(head.crossSection.some(([u,v])=>u===62&&v===8));
  const [[u1,v1],[u2,v2]]=sill.crossSection.slice(3,5);
  assert.ok(Math.atan2(u2-u1,v2-v1)*180/Math.PI>=9);
  assert.equal(sill.depth-v2,8);
  const glazingStart=jamb.depth-jamb.sponning.width;
  const glassBack=glazingStart+2+jamb.maxGlassThickness;
  const beadBack=glassBack+2+jamb.glaslatWidth;
  assert.ok(beadBack<=v2);
  assert.ok(u2<=sill.width-jamb.sponning.depth);
  assert.ok(sill.crossSection.filter(([,v])=>v===0).every(([u])=>u<u1));
});
