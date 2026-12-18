// Run from the repository root after building ofs-wasm.
// Supplier references and edition limits are in docs/Profielcontrole/Validatie.md.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import * as T from '../ui/node_modules/three/build/three.module.js';
import * as w from '../ui/public/wasm/ofs_wasm.js';
import {buildFrameGroup} from '../ui/src/components/viewer3d/frameGroup.js';
import {studyDxf} from '../ui/src/lib/sillCad.js';

const dir='docs/Profielcontrole/';
w.initSync({module:fs.readFileSync('ui/public/wasm/ofs_wasm_bg.wasm')});
const json=fs.readFileSync(dir+'Wagenmallen.ofs','utf8');
const frames=JSON.parse(json).kozijnen;
w.open_project_json(json);
const production=JSON.parse(w.get_production_data_project());
assert.equal(frames.length,6);
assert.equal(production.length,6);
const rows=[['Pui','Systeem','Schuift','Controle','Model mm','Referentie mm','Uitkomst','Bron']];
for(const [i,k] of frames.entries()){
  const g=JSON.parse(w.get_kozijn_geometry(k.id)),h=g.hsStudy,m=h.installed;
  assert.deepEqual(production[i].hsInstallation,h);
  const {system,groove,packer}=h.input;
  assert.equal(system,['gu','gu','si','si','ro','ro'][i]);
  assert.equal(m.left,i%2===0);
  const label={gu:'GU-934 H',si:'HS 300 92/30',ro:'Patio Lift 840245'}[system];
  const add=(...fields)=>rows.push([k.mark,label,m.left?'links':'rechts',...fields]);
  const check=(name,value,ref,source,knownDifference=false)=>{
    const delta=value-ref;
    const match=Math.abs(delta)<.01;
    assert.equal(match,!knownDifference,k.mark+' '+name+' '+value+' / '+ref);
    add(name,+value.toFixed(3),ref,match?'Conform maat':'Afwijking '+(delta>0?'+':'')+delta,source);
  };
  const group=buildFrameGroup(T,k,g,[]);
  group.updateMatrixWorld(true);
  const lock=group.children.find(c=>c.userData.hsMember===m.member);
  assert(lock);
  const s=m.left?1:-1,z=m.axis-k.frame.frameDepth/2;
  const edge=m.left?m.moving.x:m.moving.x+m.moving.width;
  const hit=(x,y,v,dx,dz)=>new T.Raycaster(new T.Vector3(x,y,v),new T.Vector3(dx,0,dz)).intersectObject(lock)[0]?.point;
  const reach=s*(hit(edge-10*s,-m.handle_y-6,z-4,s,0).x-edge);
  const gap=m.axis-m.fixed_axis-m.depth;
  const gh=m.moving.y+m.moving.height-m.handle_y;
  if(system==='gu'){
    const ref='Schachermayer 1-2 / FERCO 05.1.7';
    check('Vleugeldiepte',m.depth,68,ref);
    check('Tussenruimte',gap,28,ref,true);
    check('Greephoogte vanaf onderkant',gh,1010,'FERCO 05.1.7',true);
    assert(h.tooling.hold.some(t=>t.includes('34.00')));
    assert(h.tooling.hold.some(t=>t.includes('1005.00')));
    add('Kastdiepte in 3D',+reach.toFixed(3),'','Proefmaat','Geen ordertekening');
  }else{
    const si=system==='si';
    const src=si?'KH0130-01 afb. 25 / DBT HSde1053 blz. 17':'IMO 324 EN v2 blz. 81-83';
    if(si){
      check('Vleugeldiepte',m.depth,92,'KH0130-01');
      check('Tussenruimte',gap,30,'KH0130-01');
      check('Greephoogte',gh,1010,src);
      check('Greepas vanaf sluitkant',s*(m.handle_x-edge),45.5,src);
      add('Aandrijflengte',h.input.fh-115,h.input.fh-120,'Bronconflict','KH0130-01 blz. 6 en 23');
    }else{
      assert(h.tooling.notes.some(t=>t.includes('840245')));
      check('Achtergroef lengte',h.tooling.pockets[1][1],365,'DE v1 s20a1287-900');
      check('Afstand tot einde',h.input.fb-h.tooling.pockets[1][0]-h.tooling.pockets[1][1],60,'DE v1 s20a1287-900');
      add('Wagenfreesdiepte',h.tooling.pockets[0][3],'','Proefmaat','Profiel niet vastgesteld');
    }
    const pocket=si?[22,100,62,-20]:[22,232,32-packer,-2];
    ['Kastbreedte','Freestraject of kastlengte','Kastdiepte vanaf oplegging','Hart t.o.v. greep'].forEach((name,j)=>check(name,h.pocket[j],pocket[j],src));
    check('3D kastdiepte vanaf profielrand',reach,si?62:groove+32-packer,src+' en profielinvoer');
    check('3D komdiepte',hit(m.handle_x,-m.handle_y,z-200,0,1).z-z+m.depth/2,si?12:14,si?'KH0130-01 afb. 26':src);
    const holes=[[40,12],[0,si?20:18],[-40,12],[-69,20],[-85,20]];
    assert.equal(h.holes.length,holes.length);
    for(const [j,[dy,d]] of holes.entries()){
      check('B'+(j+1)+' t.o.v. greep',h.holes[j][0],dy,src);
      check('B'+(j+1)+' diameter',h.holes[j][1],d,src);
      const probe=u=>hit(m.handle_x+u,-m.handle_y+dy,z+200,0,-1).z-z;
      assert(probe(d/2-.15)<m.depth/2-1 && probe(d/2+.15)>m.depth/2-.01);
    }
  }
  assert.equal(h.tooling.drills.length,0);
  add('Wielassen en wagenboringen','','','Open','Geen gevalideerde ordermal');
  fs.writeFileSync(dir+k.mark+'.dxf',studyDxf(h));
}
fs.writeFileSync(dir+'Maatcontrole.csv','\ufeff'+rows.map(line=>line.map(v=>typeof v==='number'?String(v).replace('.',','):v).join(';')).join('\r\n'));
console.log(rows.length-1,'controles op zes puien');
