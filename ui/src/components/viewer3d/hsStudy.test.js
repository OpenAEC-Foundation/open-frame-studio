import test from "node:test";
import assert from "node:assert/strict";
import {Vector3,Raycaster} from "three";
import {parts} from "./hsStudy.js";
import {studyDxf} from "../../lib/sillCad.js";

const si={
  input:{system:"si",fb:1500,fh:2100},rows:[],holds:[],
  holes:[[40,12],[0,20],[-40,12],[-69,20],[-85,20]],
  cup:[26,92,12,0],pocket:[22,100,62,-20]
};
const ro={...si,input:{...si.input,system:"ro",groove:20,packer:5},
  holes:[[40,12],[0,18],[-40,12],[-69,20],[-85,20]],
  cup:[30,96,14,0],pocket:[22,232,27,-2],mills:[420,365,655]};
function hit(group, origin, direction) {
  group.updateMatrixWorld(true);
  return new Raycaster(new Vector3(...origin),new Vector3(...direction))
    .intersectObject(group,true)[0]?.point;
}
test("Greep en buitenkom houden hun eigen diameter en diepte",()=>{
  for(const h of [si,ro]){
    const g=parts(h,"Boringen");
    assert.ok(Math.abs(hit(g,[0,0,-80],[0,0,1]).z+46-h.cup[2])<0.01);
    for(const [dy,d] of h.holes){
      assert.ok(hit(g,[d/2-1,dy,80],[0,0,-1]).z<20);
      assert.equal(hit(g,[d/2+1,dy,80],[0,0,-1]).z,46);
    }
  }
});
test("Kastdieptes ten opzichte van lokale proefstukken",()=>{
  for(const [h,x] of [[si,16.5],[ro,-10.5]]){
    assert.ok(Math.abs(hit(parts(h,"Kast"),[-100,10,0],[1,0,0]).x-x)<0.01);
  }
});
test("Geen boorbeeld op GU of DXF bij maatafwijking",()=>{
  const gu={...si,input:{...si.input,system:"gu"},holes:[],cup:null,pocket:null};
  assert.doesNotMatch(studyDxf(gu),/CIRCLE/);
  assert.throws(()=>studyDxf({...ro,issue:"Maat"}));
  assert.equal(studyDxf(ro).match(/CIRCLE/g).length,5);
});
import {Mesh,BoxGeometry} from "three";
import {machineMember} from "./hsStudy.js";

test("Gekoppelde slotkast en kom spiegelen met de sluitstijl",()=>{
  for(const left of [true,false]){
    const sign=left?1:-1;
    const h={...si,input:{...si.input,system:"si",mount:{}},
      installed:{member:"SL",handle_x:500+sign*.5,handle_y:1100,left,depth:92,spindle:45.5}};
    const mesh=new Mesh(new BoxGeometry(90,2100,92));
    mesh.position.set(500,-1100,0);
    machineMember(mesh,h,true);
    const x=h.installed.handle_x;
    assert.ok(Math.abs(hit(mesh,[x,-1100,-100],[0,0,1]).z+34)<.01);
    assert.ok(Math.abs(hit(mesh,[500-sign*100,-1085,0],[sign,0,0]).x-(500+sign*17))<.01);
    for(const [dy] of si.holes)assert.ok(hit(mesh,[x,-1100+dy,80],[0,0,-1]).z<0);
  }
});
test("Roto onderregel houdt het tussenstuk intact bij beide looprichtingen",()=>{
  for(const left of [true,false]){
    const h={...ro,input:{...ro.input,system:"ro",mount:{roller_slot:[24,36]}},
      installed:{moving:{y:0,height:2100},left,depth:76,handle_x:left?42:1458,handle_y:1127,spindle:42}};
    const mesh=new Mesh(new BoxGeometry(1320,90,76));
    mesh.position.set(750,-2055,0);
    machineMember(mesh,h,false);
    for(const [s,d] of [[419,36],[421,0],[1074,0],[1076,36]]){
      const p=hit(mesh,[left?s:1500-s,-2150,0],[0,1,0]);
      assert.ok(Math.abs(p.y+2100-d)<.01);
    }
  }
});

test("Ordermal freest ronde einden en boort uitsluitend de ingevoerde gaten",()=>{
  for(const left of [true,false]){
    const h={...ro,input:{...ro.input,system:"ro",mount:{roller_slot:[22,36]}},
      installed:{moving:{width:1500,y:0,height:2100},left,depth:76,handle_x:left?42:1458,handle_y:1127,spindle:42},
      tooling:{pockets:[[0,420,22,36],[1075,365,22,36]],review:[150],drills:[[250,0,3.5,50]]}};
    const mesh=new Mesh(new BoxGeometry(1320,90,76));
    mesh.position.set(750,-2055,0);
    machineMember(mesh,h,false);
    for(const [x,z,d] of [[419,9,0],[419,0,36],[150,0,36],[250,0,50],[250,3,36]]){
      const p=hit(mesh,[left?x:1500-x,-2150,z],[0,1,0]);
      assert.ok(Math.abs(p.y+2100-d)<.01);
    }
    const cad=studyDxf({...h,installed:{...h.installed,moving:{x:0,y:0,width:1500,height:2100},fixed:{x:1500,y:0,width:1500,height:2100},stile:90},tooling:{...h.tooling,axes:[],hold:[]}});
    assert.equal(cad.split("AcDbEntity\r\n8\r\nORDERMAL\r\n").length-1,1);
  }
});
