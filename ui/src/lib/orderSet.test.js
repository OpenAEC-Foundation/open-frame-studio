import test from "node:test";
import assert from "node:assert/strict";
import {orderSet,recordPaths,orderColumns} from "./orderSet.js";
import {frameAudit} from "./frameAudit.js";
import {decodeOrder} from "./protocolProfile.js";
const stock={length:2000.5,width:90,height:74};
const item=id=>({id,quantity:2,fit:{stock},setup:{},allowance:{netHeight:70}});
const batch={model:{family:"bos"},version:"demo",billets:[item("A"),item("B")]};
const keys=orderColumns.map(([key])=>key);
const map=Object.fromEntries(keys.map(k=>[k,"/Order/Part[*]/@"+k]));
const rows=(i,id,barcode)=>[id,barcode,"2","2000,5","90","74","70"].map((value,j)=>({path:map[keys[j]].replace("*",i),value}));
const sample={name:"synthetic.xml",hash:"1",rows:[...rows(1,"A","0000001"),...rows(2,"B","0000002")]};
test("Bos repeated XML records retain leading zeros and distinguish gross and program height",()=>{
  assert.ok(recordPaths(sample.rows).includes(map.barcode));
  const result=orderSet(batch,[sample],{...map,originalV1:true,labels:"A;0000001\nB;0000002"});
  const swapped=orderSet(batch,[sample],{...map,labels:"A;0000002\nB;0000001"});
  assert.ok(swapped.records.every(r=>r.errors.join().includes("etikettenlijst")));
  assert.equal(result.release,false);
  assert.deepEqual(result.issues,[]);
  assert.deepEqual(result.records.flatMap(r=>r.errors),[]);
  assert.equal(result.records[0].row.barcode,"0000001");
  const wrong=orderSet(batch,[{...sample,rows:rows(1,"A","123").map(r=>r.path.endsWith("@netHeight")?{...r,value:"74"}:r)}],{...map,originalV1:true});
  assert.match(wrong.issues.join(),/Ontbrekend/);
  assert.match(wrong.records[0].errors.join(),/zeven cijfers.*machinehoogte/);
  assert.equal(orderSet(batch,[{...sample,rows:rows(1,"A","123")}],map).records[0].errors.length,0);
});
test("Split XML paths, duplicate input and missing fields are flagged",()=>{
  assert.match(orderSet(batch,[sample],{...map,article:"/Order/Part[1]/@article"}).issues.join(),/herhaalde/);
  const a=orderSet(batch,[sample,sample],map);
  assert.match(a.issues.join(),/identieke/);
  assert.match(a.records.at(-1).errors.join(),/artikelregel.*barcode/);
  const b=orderSet(batch,[{...sample,rows:sample.rows.slice(1)}],map);
  assert.match(b.records[0].errors.join(),/Artikel/);
});
test("Nexus checks declared DRUCK path and quantity across files",()=>{
  const refs=["A","B"].map(id=>({hash:id,name:id,...decodeOrder(Buffer.from("[DRUCK]\nCode=00"+id+"\n[TEST]\narticle="+id+"\ncount=2\nlength=2000.5\nwidth=90\nheight=74"))}));
  const config=Object.fromEntries(keys.map(k=>[k,k==="barcode"?"[DRUCK]/Code":"[TEST]/"+k]));
  const nx={...batch,model:{family:"nexus"}};
  config.labels="A;00A\nB;00B";
  const result=orderSet(nx,refs,config);
  assert.deepEqual(result.issues,[]);
  assert.deepEqual(result.records.flatMap(r=>r.errors),[]);
  assert.match(orderSet(nx,refs,{...config,barcode:"[TEST]/Code"}).issues.join(),/DRUCK/);
  refs[0].rows.find(r=>r.path==="[TEST]/count").value="3";
  assert.match(orderSet(nx,refs,config).records[0].errors.join(),/Aantal/);
});
const status=(f,name)=>frameAudit(false,{housing:true,...f},{}).find(c=>c.name.includes(name)).status;
test("4.218 normal housing entrance closure during fire and escape exceptions",()=>{
  const f={firePart:"ja",entrance:"ja",closing:"altijd",pressureDoor:"ja",autoEscape:"ja"};
  assert.equal(status(f,"4.218 lid 4"),"afwijking");
  assert.equal(status({...f,closing:"brand"},"4.218 lid 4"),"binnen grens");
  assert.equal(status({...f,closing:"geen"},"4.218 lid 1"),"afwijking");
  assert.equal(status(f,"4.217 lid 4"),"open");
  assert.equal(status({...f,slidingEscape:"ja"},"4.217 lid 5"),"uitgezonderd");
  assert.equal(status({...f,slidingEscape:"nee",pushSign:"nee"},"4.217 lid 5"),"afwijking");
});
test("4.120 wet area and 4.22 upper guard boundary",()=>{
  const f={wetSurface:"ja",absMean:.01,absPeak:.2,waterHeight:1200,bathZone:"ja",bathLength:3000,bathHeight:2100,barrier:"raam",drop:14000,upperOpening:200};
  for(const name of ["gemiddelde wateropname","hoogste wateropname","lengte bij bad","hoogte bij bad","grootste doorlaat"])assert.equal(status(f,name),"binnen grens");
  assert.equal(status({...f,absPeak:.201},"hoogste wateropname"),"afwijking");
  assert.equal(status({...f,bathLength:2999},"lengte bij bad"),"afwijking");
  assert.equal(status({...f,upperOpening:201},"grootste doorlaat"),"afwijking");
});

test("Bos independent measurements must agree with both reference and model",()=>{
  const a=orderSet(batch,[sample],{...map,ics:true,scanRows:"0000001;2000,5;90;74\n0000002;2000;90;74\n999;1;2;3"});
  assert.deepEqual(a.records[0].errors,[]);
  assert.match(a.records[1].errors.join(),/Maatafwijking/);
  assert.match(a.issues.join(),/zonder orderbarcode/);
});
test("Conturex-II optional repos-easy mode is checked only when selected",()=>{
  const ref={hash:"test",name:"test",...decodeOrder(Buffer.from("[DRUCK]\nCode=1\n[TEST]\narticle=A\ncount=2\nlength=2000.5\nwidth=90\nheight=74\nmode=2"))};
  const nx={...batch,model:{family:"nexus"}};
  const config=Object.fromEntries(keys.map(k=>[k,k==="barcode"?"[DRUCK]/Code":"[TEST]/"+k]));
  for(const mode of ["2","3"])assert.equal(orderSet(nx,[ref],{...config,repos:true,mode,modePath:"[TEST]/mode"}).records[0].errors.length,mode==="2"?0:1);
});

test("Order headers keep issued references verbatim and use a separate path from article records",()=>{
  const ref={...sample,rows:[{path:"/Order/@variant",value:"3"},...sample.rows]};
  const cfg={...map,checkHeader:true,headerPath:"/Order/@variant",headerValue:"3",labels:"A;0000001\nB;0000002"};
  assert.deepEqual(orderSet(batch,[ref],cfg).issues,[]);
  assert.match(orderSet(batch,[ref],{...cfg,headerValue:"1"}).issues.join(),/opstelling/);
  const nx={...batch,model:{family:"nexus"}};
  const raw={name:"test",hash:"u",rows:[{path:"[X]/id",value:"00013"}]};
  const report=orderSet(nx,[raw],{checkHeader:true,headerPath:"[X]/id",headerValue:"13"});
  assert.match(report.issues.join(),/database-uitgifte/);
  assert.match(report.issues.join(),/opdrachtnummer/);
});

test("Independent digest list and mapped Bos projection values",()=>{
  const b={...batch,billets:[{...item("A"),fit:{stock,grip:{projection:[25,45]}}}]};
  const config={...map,labels:"A;0000001",detailFields:true,startProjection:"/Order/Part[*]/@u",endProjection:"/Order/Part[*]/@v",verifyFiles:true,origin:"TEST",manifest:"a.xml;"+"a".repeat(64)};
  const ref={name:"a.xml",hash:"a".repeat(64),rows:[...rows(1,"A","0000001"),{path:"/Order/Part[1]/@u",value:"25"},{path:"/Order/Part[1]/@v",value:"45"}]};
  const a=orderSet(b,[ref],config);
  assert.deepEqual(a.issues,[]);assert.deepEqual(a.records[0].errors,[]);
  ref.hash="b".repeat(64);ref.rows.at(-1).value="46";
  const bad=orderSet(b,[ref],config);
  assert.match(bad.issues.join(),/SHA-256/);assert.match(bad.records[0].errors.join(),/Uitsteek einde/);
});
test("Nexus direction and groups must match the specific article",()=>{
  const b={...batch,direction:"L",model:{family:"nexus"},billets:[{...item("A"),nexus:{groups:[{},{}]}}]};
  const config={...Object.fromEntries(keys.map(k=>[k,"[DRUCK]/"+k])),labels:"A;0000001",detailFields:true,handing:"[TEST]/hand",groupCount:"[TEST]/groups",leftCode:"LH",rightCode:"RH"};
  const ref={name:"synthetic",hash:"1",rows:[...rows(1,"A","0000001").map(({value},i)=>({path:config[keys[i]],value})),{path:config.handing,value:"LH"},{path:config.groupCount,value:"2"}]};
  assert.deepEqual(orderSet(b,[ref],config).records[0].errors,[]);
  b.direction="R";ref.rows.at(-1).value="3";
  assert.equal(orderSet(b,[ref],config).records[0].errors.length,2);
});
test("4.17a fire resistance uses strict height thresholds and documented reduction",()=>{
  const f={fireStructure:"ja",fireFloorHeight:7000,fireMinutes:30,firePermanent:500};
  const check=()=>status(f,"4.17 tabel a");
  assert.equal(check(),"afwijking");f.fireLoadDoc="TEST";assert.equal(check(),"binnen grens");
  f.firePermanent=500.01;assert.equal(check(),"afwijking");
  f.fireFloorHeight=7001;f.fireMinutes=60;assert.equal(check(),"afwijking");
  f.fireFloorHeight=13000;f.fireMinutes=90;assert.equal(check(),"binnen grens");
  f.fireFloorHeight++;assert.equal(check(),"afwijking");
  f.fireMinutes=120;assert.equal(check(),"binnen grens");
  assert.equal(status(f,"4.18 · brandcombinaties"),"open");
});

test("Residential 4.53 and 4.54 thresholds, route exclusion and reflection",()=>{
  const f={spread:"ja",spreadTo:"compartiment",spreadHeight:7000,spreadLoad:500,spreadMinutes:30,
    mirrorPlot:"ja",mirrorAxis:"hart",plotDistance:3000,plotWidth:5000,mirrorDistance:11000,ownMinutes:20,mirrorMinutes:21};
  const get=()=>status(f,"4.53 · WBDBO");
  assert.equal(get(),"afwijking");f.spreadLoadDoc="TEST";assert.equal(get(),"binnen grens");
  f.spreadTo="veiligheid";assert.equal(get(),"afwijking");
  f.spreadHeight=7001;f.spreadTo="lift";assert.equal(get(),"afwijking");
  f.spreadTo="extra";assert.equal(get(),"binnen grens");
  assert.equal(status(f,"loodrechte spiegelafstand"),"binnen grens");
  assert.equal(status(f,"aandeel spiegelgevel"),"afwijking");
  f.mirrorAxis="grens";assert.equal(status(f,"loodrechte spiegelafstand"),"afwijking");
  f.mirrorDistance=6000;assert.equal(status(f,"loodrechte spiegelafstand"),"binnen grens");
  delete f.plotDistance;assert.equal(status(f,"loodrechte spiegelafstand"),"open");
});

import {operationAudit} from "./nativeOperations.js";
test("Installation mappings compare nested WMC pilots and ordered Nexus groups",()=>{
  const config={article:"/Order/Part[*]/@article",operationRoot:"/Order/Part[*]/Pilot[#]",opX:"@x",opY:"@y",opZ:"@z",opD:"@d"};
  const part={setup:{steps:[{kind:"pilot",face:"V−",wmc:{X:1,Y:0,Z:3,D:10}}]}};
  const data=["1","0","3","10"].map((value,i)=>({path:"/Order/Part[2]/Pilot[1]/@"+"xyzd"[i],value}));
  const run=(rows,n=2)=>operationAudit(rows,n,part,{...batch,interfaceRef:{sideMode:"wmc"}},config).errors;
  assert.deepEqual(run(data),[]);
  assert.ok(run(data,1).length);
  assert.ok(run(data.slice(0,3)).length);
  const nx={model:{family:"nexus"}},p={nexus:{groups:[{face:"V+",phase:"kop",indices:[1,2]}]}};
  const cfg={operationRoot:"[Group#]",opface:"f",opphase:"s",opcount:"n"};
  const g=decodeOrder(Buffer.from("[Group1]\nf=V+\ns=kop\nn=2")).rows;
  assert.deepEqual(operationAudit(g,0,p,nx,cfg).errors,[]);
  p.nexus.groups[0].indices.pop();
  assert.match(operationAudit(g,0,p,nx,cfg).errors.join(),/count/);
});
test("Door exception never removes the smoke test or exempts fixed frames",()=>{
  const f={insideClass:"ja",classRoute:"extra",classElement:"deurblad",innerDoorException:"ja",
    innerFire:"D",innerSmoke:"s3",outsideClass:"ja",outerFire:"D"};
  assert.equal(status(f,"brandklasse binnen"),"binnen grens");
  assert.equal(status(f,"rookklasse binnen"),"afwijking");
  assert.equal(status(f,"brandklasse buiten"),"binnen grens");
  f.classElement="overig";assert.equal(status(f,"brandklasse binnen"),"afwijking");
  f.classRoute="beschermd";assert.equal(status(f,"brandklasse binnen"),"open");
  f.apartment="ja";assert.equal(status(f,"brandklasse binnen"),"afwijking");
  f.apartment="nee";assert.equal(status(f,"brandklasse binnen"),"binnen grens");
});
