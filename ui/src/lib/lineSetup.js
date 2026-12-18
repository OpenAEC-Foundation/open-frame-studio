import {clampProposal,grooveFootprint} from "./trialGeometry.js";
// OFS inspection coordinates, not controller codes. U follows the member,
// V crosses its visible face and W runs through its depth. Right-handed.
const mm=v=>Number.isFinite(v)&&v>=0;
const rounded=v=>+v.toFixed(6);
export function windowStock(part,m){
  const [a,b,t]=part.size,vertical=part.suffix==="SL"||part.suffix==="SR";
  const length=vertical?b:a,height=vertical?a:b;
  const ends=part.joinery?.ends??(m.through?[0,0]:[m.tenonA,m.tenonB]);
  const headCount=part.role==="kozijn"?0:Number(!!m.headA)+Number(!!m.headB);
  const head=headCount?m.headExtra:0,bead=m.cutBead&&part.role!=="kozijn"?m.beadExtra:0;
  if((part.outline&&(!part.mitre||!m.through))||(!part.joinery&&!m.through&&!m.counter)||![...ends,m.extra,m.first,m.last,head,bead].every(mm))return null;
  const netHeight=height+headCount*head;
  return {trialStock:{length:rounded(length+ends[0]+ends[1]+m.extra),width:t,height:rounded(netHeight+m.first+m.last+bead)},
    allowance:{ends,headCount,head,bead,netHeight:rounded(netHeight),extra:m.extra,first:m.first,last:m.last}};
}
export function lineSetup(part,m,holds){
  const vertical=["SL","SR"].includes(part.suffix);
  const [a,b,t]=part.size,L=vertical?b:a,H=vertical?a:b;
  if(![L,H,t].every(n=>mm(n)&&n>0)||(part.outline&&!part.mitre)||!["SL","SR","DO","DB"].includes(part.suffix)){
    holds.add(part.id+" · alleen rechte, haakse proefdelen.");return null;
  }
  if(!["buiten onder","buiten boven"].includes(m.orientation)||!["begin","einde"].includes(m.stop)){
    holds.add("Kies aanslag en ligging van de buitenzijde.");return null;
  }
  const reverse=m.stop==="einde",flip=m.orientation==="buiten boven";
  function map([x,y,z]){
    const u=vertical?y:x,v=vertical?a-x:y;
    return [reverse?L-u:u,reverse!==flip?H-v:v,flip?t-z:z].map(rounded);
  }
  const origin=map([0,0,0]);
  const vector=axis=>map(axis).map((v,i)=>rounded(v-origin[i]));
  const zones=[];
  const inset=part.mitre?H:0;
  const contour=(part.outline??[[0,0],[a,0],[a,b],[0,b]]).map(([x,y])=>map([x,y,0]).slice(0,2));
  if(!mm(m.travel)||L>m.travel)holds.add(part.id+" · controleer lengtebereik.");
  const steps=part.ops.map((op,i)=>{
    const [x,y,z]=op.origin;
    const points=[op.origin];
    let footprint,radius=0,axis,length=op.length,openStart=op.openStart,openEnd=op.openEnd;
    switch(op.kind){
      case "handle":case "pz":
        axis=[0,0,-1];radius=op.diameter/2;
        if(op.kind==="pz")points.push([x,y-op.pitch,z]);
        break;
      case "cup":case "disc":case "lock":
        axis=op.kind==="cup"?[0,0,1]:[op.side,0,0];
        // Conservative envelope for the Ø200 disc.
        radius=op.length/2+(op.kind==="disc"?100:0);break;
      case "pilot":axis=[0,1,0];radius=op.diameter/2;break;
      case "polygon":axis=[0,1,0];points.push(...op.points.slice(1));break;
      case "groove":{
        // The sill slot is drawn in leaf coordinates across the joints.
        const first=Math.max(0,x),last=Math.min(a,x+length);
        if(!(last>first)||!mm(op.width)||op.width===0){
          holds.add(part.id+" · groef zonder geldige doorsnijding.");return null;
        }
        openStart=x<0||!!openStart;openEnd=x+length>a||!!openEnd;
        length=rounded(last-first);
        if(length<op.width*((openStart?0:.5)+(openEnd?0:.5)))
          holds.add(part.id+" · boog van groef valt over verbinding.");
        if(part.mitre){
          footprint=grooveFootprint(part.outline,first,last,y,y+op.depth).map(([u,v])=>map([u,v,z]));
          if(footprint.length<3){holds.add(part.id+" · geen groefvlak in verstek.");return null}
        }
        axis=[0,1,0];points[0]=[first,y,z];points.push([last,y,z]);break;
      }
      default:holds.add(part.id+" · onbekende bewerking.");return null;
    }
    const coords=points.map(map),dir=vector(axis);
    if(!points.every(pt=>pt.every((v,k)=>mm(v)&&v<=part.size[k]&&
      mm(v+axis[k]*op.depth)&&v+axis[k]*op.depth<=part.size[k]))||
      !dir.every(Number.isFinite)||dir.reduce((s,n)=>s+Math.abs(n),0)!==1){
      holds.add(part.id+" · buiten onderdeel of ongeldige as "+(i+1));return null;
    }
    const u=footprint?footprint.map(p=>p[0]):coords.flatMap(p=>[p[0],p[0]+dir[0]*op.depth]);
    const interval=[Math.max(0,Math.min(...u)-radius),Math.min(L,Math.max(...u)+radius)];
    if(!u.every(Number.isFinite)||!mm(op.depth)||!op.depth||interval[1]<interval[0]){
      holds.add(part.id+" · buiten onderdeel of ongeldige bewerking "+(i+1));return null;
    }

    const face=["U","V","W"][dir.findIndex(n=>n!==0)]+(dir.includes(1)?"−":"+");
    return {index:i+1,kind:op.kind,face,coords,dir,depth:op.depth,diameter:op.diameter,width:op.width,
      length,openStart,openEnd,source:op.source,interval,footprint};
  }).filter(Boolean);
  for(const op of part.joinery?.ops??[])steps.push({...op,index:steps.length+1});
  const cutting=steps.filter(s=>s.phase!=="langs");
  const proposal=clampProposal(L,inset,cutting,m.pad,m.margin);
  const [left,right]=m.autoClamps?(proposal??[]):[m.clampA,m.clampB];
  if(![left,right,m.pad,m.margin].every(mm)||!m.pad||left+m.pad>right||
    left<inset||right+m.pad>L-inset||steps.length!==part.ops.length+(part.joinery?.ops.length??0))
    holds.add(part.id+" · geen geldig paar klemzones.");
  else for(const start of [left,right])zones.push([start-m.margin,start+m.pad+m.margin]);
  for(const step of cutting){
    step.contact=zones.flatMap(([low,high],j)=>step.interval[0]<=high&&step.interval[1]>=low?[j+1]:[]);
    if(step.contact.length)holds.add(part.id+" · bewerking "+step.index+" raakt klemzone "+step.contact.join("/"));
  }
  return {id:part.id,orientation:m.orientation,stop:m.stop,size:[L,H,t],zones,steps,contour,
    bearing:[inset,L-inset],proposal,mitre:!!part.mitre,
    separateProfiling:steps.some(s=>s.phase==="langs")};
}
export function nexusGroups(item){
  const groups=[];
  for(const step of item.setup.steps){
    if(groups.at(-1)?.face!==step.face||groups.at(-1)?.phase!==step.phase)groups.push({face:step.face,phase:step.phase,indices:[]});
    groups.at(-1).indices.push(step.index);
  }
  for(const g of groups){
    g.pathIndices=(item.mill?.paths??[]).flatMap((p,i)=>p.face===g.face&&p.phase===g.phase?[i+1]:[]);
  }
  return {key:JSON.stringify(item.orderKey),copies:item.quantity,groups};
}
export function lineCsv(batch){
  const cell=v=>{
    const t=String(v??"").replace(/[\r\n]/g," ");
    return '"'+(typeof v==="string"&&/^[=+@-]/.test(t)?"'":"")+t.replaceAll('"','""')+'"';
  };
  const rows=[["OFS PROEF","Stuk","Aantal","Volgorde","Bewerking","Vlak","Punt","U","V","W","Diepte","Diameter","Breedte","Lengte","Klemzones geraakt","Open begin","Open einde","Fase","Hoekpaar","Vrijgave"]];
  for(const item of batch.billets){
    const prefix=[batch.line,item.id,item.quantity];
    if(!item.setup?.steps.length)rows.push([...prefix,"",item.setup?"Geen bewerking":"Geen opstelling",...Array(14).fill(""),"NEE"]);
    for(const s of item.setup?.steps??[])(s.footprint??s.coords).forEach((p,i)=>rows.push([...prefix,s.index,s.kind,s.face,i+1,...p,s.depth,s.diameter,s.width,s.length,s.contact.join("/"),s.openStart,s.openEnd,s.phase,s.corner,"NEE"]));
  }
  return "\ufeff"+rows.map(row=>row.map(cell).join(";")).join("\r\n");
}
