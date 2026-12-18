import test from "node:test";
import assert from "node:assert/strict";
import {geometryKey,fitOpening} from "./openingFit.js";
import {splitInstances,assemblyOrder,racks,swing,hardware,renovation,optimise,capacity,costs,changeOrder,offers,erp} from "./projectOps.js";
import {response,quoteDocument} from "./orderPortal.js";

const placement={x:100,y:100,z:10,orientation:90};
const k={id:"base",mark:"K01",frame:{outerWidth:900,outerHeight:2200,frameDepth:100},
 studio:{ifcInstances:["a","b"].map(guid=>({guid,placement}))}};
const items=splitInstances([k]);

test("Rotated opening, shared walls, ambiguous geometry and explicit link",()=>{
 const fit=holes=>fitOpening({placement,guid:"a"},k.frame,holes);
 const hole={id:1,points:[[120,90,5],[-10,1007,2220]]};
 assert.deepEqual(fit([hole]).gaps,[10,7,10,5]);
 const other={id:2,points:[[120,89,5],[-10,1007,2220]]};
 assert.ok(fit([hole,{...hole,id:2}]).shared);
 assert.equal(fit([hole,other]).gaps,undefined);
 assert.equal(fit([hole,{...other,guid:"a"}]).id,2);
 assert.equal(fit([{...hole,guid:"b"}]).options.length,0);
 assert.notEqual(geometryKey(items[0]),geometryKey({...items[0],placement:{...placement,z:11}}));
});
test("Rack limits, order and missing mass",()=>{
 const cfg={width:950,height:2300,depth:220,spacing:20,kg:160};
 const order=assemblyOrder(items,{a:{sequence:2,mass:80},b:{sequence:1,mass:80}});
 assert.deepEqual(racks(order,cfg).result[0].load.map(i=>i.key),["a","b"]);
 assert.equal(racks(order,{...cfg,kg:159}).result.length,2);
 assert.equal(racks(order,{...cfg,depth:219}).result.length,2);
 assert.equal(racks(items,cfg).hold.length,2);
});
test("Sweep includes intermediate angles on either hinge",()=>{
 for(const hinge of ["links","rechts"]){
  const settings={leaf:900,hinge,angle:90,obstacles:[{x:450,y:450,r:5}]};
  assert.equal(swing(settings).clashes.length,1);
  assert.equal(swing({...settings,angle:0}).clashes.length,0);
  assert.throws(()=>swing({...settings,obstacles:[{x:null,y:0,r:1}]}));
 }
});
test("Only sourced hardware within limits and requested class",()=>{
 const a={kind:"raam",source:"AB",security:"A",minW:200,maxW:700,minH:400,maxH:1800,maxKg:60};
 const select=(weight,category)=>hardware([a,{...a,source:""}],"raam",600,800,weight,category);
 assert.deepEqual(select(60,"a"),[a]);
 assert.deepEqual(select(61,"a"),[]);
 assert.deepEqual(select(60,"B"),[]);
});
test("Smallest measured size and deviation",()=>{
 assert.equal(renovation([1]),null);
 assert.deepEqual(renovation([900,905,910,2000,1998,1999,2200,2205]),{width:900,height:1998,diffW:10,diffH:2,diagonal:5});
});
test("Gross length plus kerf and paired pieces, no angled cuts",()=>{
 const cut={pieceId:"A",quantity:1,material:"hout",profileName:"P",grossLengthMm:800.1,miterLeftDeg:90,miterRightDeg:90};
 const rows=[{k,production:{cutList:[cut,{...cut,pieceId:"B",miterLeftDeg:45}]}}];
 const result=optimise(rows,1609,4,[{article:"hout · P",length:805}]);
 assert.equal(result.bars.length,2);
 assert.equal(result.bars[0].remaining,0);
 assert.deepEqual(result.hold,["B"]);
 assert.equal(optimise(rows,804,4,[]).hold.length,3);
 assert.throws(()=>optimise(rows,805,null,[]));
});
test("Shared capacity and costs per occurrence",()=>{
 const jobs=[{kozijnMark:k.mark,phases:["A","B"].map(name=>({name,estimatedHours:3}))}];
 const cfg={machine:"Z",hours:8};
 assert.equal(capacity([k],{jobs},{A:cfg,B:cfg})[0].days,2);
 assert.throws(()=>capacity([k],{jobs},{A:cfg,B:{...cfg,hours:4}}));
 const a=costs([k],[{totalCost:100}],{a:{spent:65}},{base:{extra:20}});
 assert.equal(a[0].actual,65);
 assert.equal(changeOrder([],a)[0].delta,240);
 assert.equal(changeOrder(a,[])[0].delta,-240);
 assert.equal(changeOrder(a,[{...a[0],design:"changed"}])[0].change,"Gewijzigd");
 assert.equal(offers([{supplier:"A",price:50,freight:20},{supplier:"B",price:55,freight:2}],2)[0].total,112);
});
test("Escaped ERP, customer scope and matching response",()=>{
 assert.ok(erp([{x:"=4"}],[{title:"merk",key:"x"}],";").includes("'=4"));
 const html=quoteDocument("<script>bad","test","id",[{mark:"<img>",actual:"private",parts:[],total:42}]);
 assert.ok(!html.includes("<script>bad")&&!html.includes("<img>")&&!html.includes("private"));
 const raw=JSON.stringify({name:"A",time:"t",ref:"id",decision:"Akkoord",note:""});
 assert.equal(response(raw,"id").name,"A");
 assert.throws(()=>response(raw,"other"));
});

test("Only contiguous wall openings within the frame depth control the gaps",()=>{
 const fit=holes=>fitOpening({placement:{x:0,y:0,z:0,orientation:0},guid:"a"},k.frame,holes);
 const hole=(id,y,end,top,bottom)=>({id,wall:id+10,points:[[0,y,-bottom],[900,end,2200+top]]});
 const a=hole(1,-44,87,16,46),b=hole(2,87,187,14,20),c=hole(3,-184,-84,0,0);
 const result=fit([b,c,a]);
 assert.deepEqual(result.active,[1,2]);
 assert.deepEqual(result.gaps,[0,0,14,20]);
 assert.deepEqual(result.options.map(o=>o.overlap),[13,0,87]);
 assert.equal(fit([a,hole(2,88,187,14,20)]).gaps,undefined);
 assert.equal(fit([a,hole(2,86,187,14,20)]).gaps,undefined);
 assert.equal(fit([a,{...b,wall:a.wall}]).gaps,undefined);
 assert.equal(fit([a,{...b,guid:"a"}]).id,2);
});
