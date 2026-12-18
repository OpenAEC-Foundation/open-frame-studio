import test from "node:test";
import assert from "node:assert/strict";
import { linkLoose } from "./ifcLoose.js";
import { selectionRows } from "./ifcScene.js";

const row=(expressId,name,orientation=0,kind="Raam")=>({
 expressId,name,kind,children:[],placement:{x:500,y:50,z:67,orientation}
});
function solid(id,xs,zs,depth=114,y=0){
 const xyz=[];
 for(const x of xs)for(const z of zs)for(const v of [y,y+depth])xyz.push(x/1000,z/1000,-v/1000);
 return [{id,xyz,idx:[]}];
}
const frame=row(1,"Kozijn");
const sash=row(2,"Raam");
const marker={...row(3,"draairichting_kantelend_left"),width:866};
const single=()=>new Map([
 [1,solid(1,[0,67,933,1000],[0,67,1433,1500])],
 [2,solid(2,[67,933],[67,1433],54,20)]
]);

test("Independent leaf and marker belong to their exact opening, regardless of entity order",()=>{
 const groups=linkLoose([marker,sash,frame],single());
 assert.deepEqual(groups.get(1).componentIds,[2,3]);
 assert.deepEqual(groups.get(1).panels,["tilt:left:inward"]);
 assert.equal(selectionRows([marker],()=>true).length,0);
});
test("Do not absorb a second depth, an ambiguous opening or an explicitly nested leaf",()=>{
 const behind=single();
 behind.set(2,solid(2,[67,933],[67,1433],54,250));
 assert.equal(linkLoose([frame,sash,marker],behind).size,0);
 const duplicate=single();
 duplicate.set(4,duplicate.get(1));
 assert.equal(linkLoose([frame,sash,marker,row(4,"Kozijn")],duplicate).size,0);
 assert.equal(linkLoose([{...frame,children:[2]},sash,marker],single()).size,0);
});
test("Measure the divider from two adjacent clear openings",()=>{
 const meshes=new Map([
  [1,solid(1,[0,60,780,860,1740,1800],[0,60,1440,1500])],
  [2,solid(2,[60,780],[60,1440],24,33)],
  [3,solid(3,[860,1740],[60,1440],24,33)]
 ]);
 const g=linkLoose([frame,row(3,"WI_glas"),row(2,"WI_glas")],meshes).get(1);
 assert.deepEqual([g.columns,g.columnWidths,g.face],[[820],[80],60]);
 assert.deepEqual(g.panels,["fixed:","fixed:"]);
});
test("Door overlap and reversed local axes preserve the source swing",()=>{
 const door=row(2,"deur",180,"Deur");
 const swing={...row(3,"draairichting_rechts_exterieur",180),width:900};
 swing.placement.z=10;
 const meshes=new Map([
  [1,solid(1,[0,67,933,1000],[0,2333,2400])],
  [2,solid(2,[50,950],[10,2350],54,44)]
 ]);
 const g=linkLoose([row(1,"Buitendeur",0,"Deur"),door,swing],meshes).get(1);
 assert.deepEqual(g.panels,["door:right:outward"]);
});
