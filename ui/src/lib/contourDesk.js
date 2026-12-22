import {holesOf,pathsOf} from "./partPaths.js";
// Elevation in mm, clockwise screen coordinates. Keep all quantities unrounded until display.
export const count=k=>k.studio?.ifcInstances?.length||1;
export const roles={FrameMember:"Kozijnhout",Divider:"Tussenhout",Sash:"Raamhout",DoorLeaf:"Deurhout",Glazing:"Glas",Panel:"Paneel",GlazingBar:"Roede"};
export const mm=n=>Number(n.toFixed(2));
export function metrics(path){
 let area=0,length=0;
 for(let i=0;i<path.length;i++){
  const [x,y]=path[i],[u,v]=path[(i+1)%path.length];
  area+=x*v-u*y;length+=Math.hypot(u-x,v-y);
 }
 return {area:Math.abs(area)/2,length};
}
export function measures(p){
 const a=metrics(p.path),holes=holesOf(p).map(metrics),sum=key=>holes.reduce((n,h)=>n+h[key],0);
 return {area:(a.area-sum("area"))/1e6,edge:(a.length+sum("length"))/1000};
}
export function section(parts,vertical,offset){
 const axis=vertical?0:1,other=1-axis;
 const result=[];
 for(const [index,p] of parts.entries()){
  const hits=[];
  for(const path of pathsOf(p))for(let i=0;i<path.length;i++){
   const a=path[i],b=path[(i+1)%path.length];
   if((a[axis]>offset)===(b[axis]>offset))continue;
   hits.push(a[other]+(b[other]-a[other])*(offset-a[axis])/(b[axis]-a[axis]));
  }
  hits.sort((a,b)=>a-b);
  for(let i=1;i<hits.length;i+=2)if(hits[i]-hits[i-1]>.001)
   result.push({index,start:hits[i-1],end:hits[i],front:p.offset,back:p.offset+p.depth,role:p.role});
 }
 return result.sort((a,b)=>a.start-b.start);
}
export function collisions(runs){
 const pairs=[];
 for(let i=0;i<runs.length;i++)for(let j=i+1;j<runs.length&&runs[j].start<runs[i].end;j++){
  const a=runs[i],b=runs[j];
  if(Math.min(a.end,b.end)-b.start>.1&&Math.min(a.back,b.back)-Math.max(a.front,b.front)>.1)
   pairs.push([a.index+1,b.index+1]);
 }
 return pairs;
}
export function contourIssues(k,parts){
 const f=k.frame, issues=[];
 if(!parts?.length)return ["Geen onderdelen beschikbaar"];
 for(const [i,p] of parts.entries()){
  const fail=text=>issues.push((i+1)+" · "+text);
  if(!(measures(p).area>0)||p.depth<=0)fail("Geen positieve oppervlakte of diepte");
  if(p.offset<-.1||p.offset+p.depth>f.frameDepth+.1)fail("Buiten profielvlak");
  if(pathsOf(p).some(path=>path.some(([x,y])=>!Number.isFinite(x+y)||x<-.1||y<-.1||x>f.outerWidth+.1||y>f.outerHeight+.1)))fail("Buiten kozijnmaat");
 }
 return issues;
}
// Cubic Bézier crown with independent shoulders, always monotonic in x.
export function crown(f,rise,left,right){
 const w=f.outerWidth,h=f.outerHeight;
 if(![rise,left,right].every(Number.isFinite)||rise<1||rise>=h-2*f.frameWidth||
    Math.min(left,right)<0||Math.max(left,right)>50)throw Error("Controleer tooghoogte en schouders (0–50%)");
 const top=[];
 for(let i=0;i<=64;i++){
  const t=i/64,u=1-t;
  top.push([w*(3*u*u*t*left/100+3*u*t*t*(1-right/100)+t**3),rise*(1-4*u*t)]);
 }
 return [[0,h],[w,h],...top.reverse()];
}
// Match the origin correction in ifc_marks.rs before comparing placements.
export function origin(row){
 const {x,y,z,orientation}=row.placement;
 const angle=row.m?.orientation??orientation;
 const [dx,dy,dz]=row.m?.offset??[0,0,0];
 const a=angle*Math.PI/180;
 return [x+Math.cos(a)*dx-Math.sin(a)*dy,y+Math.sin(a)*dx+Math.cos(a)*dy,z+dz,angle];
}
export function revision(before,after){
 const index=rows=>{
  const map=new Map();
  for(const r of rows){
   if(!r.guid||map.has(r.guid))throw Error("Ontbrekende of dubbele IFC-identiteit");
   map.set(r.guid,r);
  }
  return map;
 };
 const old=index(before),next=index(after);
 return [...new Set([...old.keys(),...next.keys()])].map(guid=>{
  const a=old.get(guid),b=next.get(guid),changes=[];
  if(a&&b){
   if(a.width!==b.width||a.height!==b.height)changes.push("maat");
   if(a.m?.signature!==b.m?.signature)changes.push("geometrie");
   if(a.operation!==b.operation||JSON.stringify(a.m?.panels)!==JSON.stringify(b.m?.panels))changes.push("draairichting / vakken");
   if(a.typeName!==b.typeName||a.material!==b.material)changes.push("type / materiaal");
   const x=origin(a),y=origin(b);
   if(x.some((v,i)=>!Number.isFinite(v+y[i])))changes.push("plaatsing onbekend");
   else if(x.slice(0,3).some((v,i)=>Math.abs(v-y[i])>.5)||Math.abs((x[3]-y[3])%360)>.01&&Math.abs((x[3]-y[3])%360)<359.99)changes.push("plaatsing");
   if(!a.m||!b.m)changes.push("geometrie niet verifieerbaar");
  }
  return {guid,tag:(b||a).tag,status:!a?"Nieuw":!b?"Vervallen":changes.length?"Controleren":"Gelijk",changes,
    old:a?a.width+" × "+a.height:"",now:b?b.width+" × "+b.height:""};
 });
}
function csvCells(line){
 const cells=[];
 let value="",quoted=false;
 for(let i=0;i<line.length;i++){
  const c=line[i];
  if(c==='"'&&quoted&&line[i+1]==='"'){value+='"';i++}
  else if(c==='"')quoted=!quoted;
  else if(c===";"&&!quoted){cells.push(value.trim());value=""}
  else value+=c;
 }
 if(quoted)throw Error("Onvolledige aanhalingstekens in CSV");
 return [...cells,value.trim()];
}
export function parseRates(text){
 const lines=text.replace(/^\uFEFF/,"").trim().split(/\r?\n/);
 if(csvCells(lines.shift()).join(";")!=="Rol;Artikel;Leverancier;Eenheid;Prijs")throw Error("Gebruik de kolommen van het CSV-voorbeeld");
 const rates=[];
 for(const line of lines){
  if(!line.trim())continue;
  const [role,article,supplier,unit,value,...rest]=csvCells(line);
  if(article==="INVULLEN"&&supplier==="INVULLEN"&&!value)continue;
  if(rest.length||!Object.hasOwn(roles,role)||!article||!supplier||!["m²","m","st"].includes(unit)||
     !/^\d{1,8}([.,]\d{1,4})?$/.test(value??"")||rates.some(r=>r.role===role))throw Error("Controleer artikelregel "+(rates.length+2));
  rates.push({role,article,supplier,unit,price:Number(value.replace(",","."))});
 }
 if(!rates.length)throw Error("Lege prijslijst");
 return rates;
}
export function bill(parts,rates,amount){
 const items=new Map();
 for(const p of parts){
  const rate=rates.find(r=>r.role===p.role);
  const row=items.get(p.role)??{role:p.role,rate,qty:0};
  const m=measures(p);
  row.qty+=amount*(rate?.unit==="m²"?m.area:rate?.unit==="m"?m.edge:1);
  items.set(p.role,row);
 }
 return [...items.values()].map(r=>({...r,total:r.rate?mm(r.qty*r.rate.price*(1-(r.rate.discountPct??0)/100)):null}));
}
export function fingerprint(k){
 const {frame,grid,cells,layout,ornaments,studio}=k;
 const {floorLog,...rest}=studio??{};
 return JSON.stringify({frame,grid,cells,layout,ornaments,rest},(_,value)=>
  value&&typeof value==="object"&&!Array.isArray(value)?Object.fromEntries(Object.keys(value).sort().map(key=>[key,value[key]])):value);
}
export function scan(frames,code){
 const q=code.trim().toLowerCase();
 if(!q)return [];
 return frames.filter(k=>k.mark?.toLowerCase()===q||k.studio?.ifcInstances?.some(i=>i.guid===code.trim()));
}
