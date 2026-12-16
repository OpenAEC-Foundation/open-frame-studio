import {motionDefaults,simulateMotion} from "./millMotion.js";
// Geometric centre lines in local UVW. No controller instructions.
export const sampleMill={...motionDefaults,millD:8,millReach:40,layer:6,stepOver:4,longPad:20,longMargin:5};
const pos=n=>Number.isFinite(n)&&n>0;
const round=n=>+n.toFixed(5);
function divide(lo,hi,max){
  const count=Math.ceil((hi-lo)/max);
  if(count>200||count<0||!Number.isFinite(count))throw Error("Ongeldige baanverdeling.");
  return Array.from({length:count+1},(_,i)=>round(count?lo+(hi-lo)*i/count:lo));
}
export function profilePaths(item,m){
  const result={release:false,paths:[],clamps:[],issues:[]};
  const fail=text=>({...result,paths:[],issues:[text]});
  const {millD:d,millReach:reach,layer,stepOver:step,longPad:pad,longMargin:margin,pad:span}=m;
  if(!item.joinery||item.geometryOnly||!item.setup)return fail("Geen houten profielstudie.");
  if(![d,reach,layer,step,pad,margin,span].every(pos)||step>d||layer>reach)
    return fail("Controleer diameter, bereik, stap en langsopspanning.");
  const [L,H,t]=item.setup.size,ops=item.setup.steps;
  const rebate=ops.find(s=>s.phase==="langs");
  if(!rebate||ops.length!==5||item.setup.zones.length!==2)return fail("Onvolledige opstelling voor kop- of langsbewerking.");
  const [lo,hi]=rebate.coords,r=d/2;
  const side=lo[1]===0?hi[1]+margin:lo[1]>=pad+2*margin?margin:null;
  if(side==null||side+pad+margin>H||2*span+4*margin>L)
    return fail("Onvoldoende vrij oplegvlak naast de sponning.");
  const v=side;
  for(const u of [L/4,3*L/4]){
    result.clamps.push({u:[u-span/2,u+span/2],v:[v,v+pad],face:rebate.face==="W+"?"W−":"W+"});
  }
  result.tool={diameter:d,reach,layer,step};
  // Each rectangle is a separate pocket. Store UVW polylines, never link
  // through uncut material. Stock remaining at inside corners is a hold.
  function pocket(op,a,b,label){
    const axis="UVW".indexOf(op.face[0]),positive=op.face[1]==="+";
    const [x,y]=[0,1,2].filter(i=>i!==axis).sort((i,j)=>(b[j]-a[j])-(b[i]-a[i]));
    const depth=round(b[axis]-a[axis]);
    if(depth>reach||depth<=0||Math.min(b[x]-a[x],b[y]-a[y])+1e-8<d)
      throw Error("Frees past niet in "+label+" of heeft onvoldoende bereik.");
    const start=a[x]+r,end=b[x]-r;
    const offsets=divide(a[y]+r,Math.max(a[y]+r,b[y]-r),step);
    const layers=divide(0,depth,layer).slice(1);
    if(layers.length*offsets.length>3000)throw Error("Te veel banen per vlak.");
    const passes=layers.map(level=>{
      const points=[];
      for(const [i,off] of offsets.entries()){
        for(const along of i%2?[end,start]:[start,end]){
          const xyz=[];
          xyz[x]=round(along);xyz[y]=off;xyz[axis]=round(positive?b[axis]-level:a[axis]+level);
          points.push(xyz);
        }
      }
      return {level,points};
    });
    result.paths.push({label,phase:op.phase,face:op.face,box:[a,b],passes});
  }
  try{
    for(const op of ops.filter(s=>s.kind==="pengat"))pocket(op,...op.coords,op.corner);
    for(const face of ["U−","U+"]){
      const keep=ops.filter(s=>s.kind==="pen behouden"&&s.face===face).sort((a,b)=>a.coords[0][2]-b.coords[0][2]);
      if(!keep.length)continue;
      if(keep.length!==2)throw Error("Onvolledig penpaar.");
      const [[a,b,c],[u,v,w]]=keep[0].coords;
      const [[,v0,z0],[,v1,z1]]=keep[1].coords;
      if(b!==v0||v!==v1||z0<=w)throw Error("Ongelijke of overlappende pennen.");
      // Five disjoint removal windows around two retained tenons.
      const windows=[[0,0,b,t],[v,0,H,t],[b,0,v,c],[b,w,v,z0],[b,z1,v,t]];
      windows.forEach(([y,z,Y,Z],i)=>pocket(keep[0],[a,y,z],[u,Y,Z],face+" wang "+(i+1)));
    }
    pocket(rebate,lo,hi,"Buitensponning");
  }catch(e){return fail(e.message)}
  if(result.paths.length!==(item.joinery.host?5:11))return fail("Onvolledige profielbanen.");
  try{result.motion=simulateMotion(item,m,result)}
  catch(e){return fail(e.message)}
  return result;
}
