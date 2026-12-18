import test from "node:test";
import assert from "node:assert/strict";
import {frameAudit,evidence} from "./frameAudit.js";
import {woodTargets,checkPattern} from "./woodPost.js";
import {drillPost} from "./drillPost.js";
import {lines,linePlan} from "./linePlan.js";
import {requestFor} from "./jigRequest.js";
import {readFileSync} from "node:fs";
const fixture=i=>JSON.parse(readFileSync(new URL("../../../docs/Werkplaats/P"+i+".json",import.meta.url)));
const plan=fixture(1);
const result=(f,key)=>frameAudit(true,f,plan).find(v=>v.name.includes(key)).status;
test("KVT 63 includes boundaries without rounding off measured defects",()=>{
  assert.equal(result({actualW:3202.6},"63.5 · breedte"),"binnen grens");
  assert.equal(result({actualW:3202.601},"63.5 · breedte"),"afwijking");
  assert.equal(result({leaf:true,lw:900,lh:1400,leafTwist:3.1},"scheluwte vleugel"),"afwijking");
  assert.equal(result({d1:0,d2:0},"diagonalen"),"open");
  assert.equal(result({profileDelta:.201},"profiel"),"afwijking");
});
test("KVT 12 net air area and embedment",()=>{
  const f={side:"binnen",air:"gat",amount:6,airW:8,rebate:1000,spacing:180,first:50,last:50,bead:17,length:38,fix:"nagel"};
  assert.equal(result(f,"Vrije doorsnede"),"binnen grens");
  assert.equal(result({...f,amount:5},"Vrije doorsnede"),"afwijking");
  assert.equal(result({...f,amount:5},"Gemiddelde steek"),"afwijking");
  assert.equal(result({...f,length:37},"Hechting"),"afwijking");
  assert.equal(result(f,"Hechting"),"binnen grens");
});
test("Bbl access and better acquired level",()=>{
  assert.equal(result({housing:true,access:"hoofd",stepOut:21},"buiten zonder"),"afwijking");
  assert.equal(result({housing:true,access:"route",clearH:2300},"doorgang hoogte"),"binnen grens");
  assert.equal(result({replacement:true,u:1.9,legalU:1.6},"Beter"),"afwijking");
  assert.equal(result({replacement:true,u:1.9},"Beter"),"open");
});
test("Evidence list requires reasons and separates wood checks",()=>{
  assert.equal(evidence(true,{}).length-evidence(false,{}).length,42);
  const a={"choiceKVT 1":"n.v.t."};
  assert.equal(evidence(true,a)[0].status,"open");
  assert.equal(evidence(true,{...a,"refKVT 1":"zie rapport"})[0].status,"n.v.t.");
});
for(const target of woodTargets)test(target+" round trip both hands and reject changed dimensions",()=>{
  const m={target,x:3500,y:400,z:180,safe:8,diameter:4,feed:100,reach:55,tool:5,model:"WEEKE"};
  for(const i of [1,2]){
    const p=fixture(i);
    const bore=p.parts.flatMap(p=>p.ops).find(o=>o.kind==="pilot");
    bore.origin[2]+=3;
    const out=drillPost(p.parts,m);
    assert.deepEqual(out.errors,[]);
    const setup=out.setups[0];
    assert.equal(setup.holes.length,5);
    assert.equal(setup.holes[0].y,37);
    if(target===woodTargets[0])assert.match(setup.blocks.join("\n"),/NAME=Y,VALUE=31/);
    setup.holes[0].x+=.001;
    assert.throws(()=>checkPattern(setup,m));
    assert.equal(out.release,false);
  }
});
test("Legacy unlabelled overlaps must still trigger a warning",()=>{
  const result=drillPost(fixture(3).parts,{target:woodTargets[0],x:3500,y:400,z:180,safe:8,diameter:20,feed:100,reach:55});
  assert.match(result.warnings.join(" "),/hartafstand 16 mm/);
});
test("Nexus preserves quantity and hand, WindowMaster allowances need explicit configuration",()=>{
  const h={installed:{left:false}};
  const n=linePlan({...plan,count:4},{line:lines[1]},h);
  assert.equal(n.billets.length,plan.cuts.length);
  assert.equal(n.billets[0].quantity,4);
  assert.equal(n.direction,"R");
  const b=linePlan(plan,{line:lines[0],extra:10,through:true,first:1,last:2},h);
  assert.deepEqual(b.billets.find(v=>v.moving).trialStock,{length:2190,width:68,height:93});
  assert.equal(b.release,false);
});
test("The SI drive jig is not treated as a wheel template",()=>{
  const req=requestFor({input:{system:"si",fb:1000,fh:2100}},"A","B","Test");
  assert.match(req.text,/stelstang/);
  assert.match(req.limit,/geen wagenboringen/);
});
