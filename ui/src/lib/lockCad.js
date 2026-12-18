// Orthogonal working datum: X from plate head, Y across the plate, Z into door.
// Never interpret metal clearance diameters as pilot diameters.
export const kinds={plate:"Voorplaatharten",pc:"Kruk en cilinder",pilot:"Blinde voorboringen",bolts:"Schootvolumes",case:"Slotkast toetsen (STEP)",outline:"Schootcontouren (DXF/DWG)"};
export const nemefEans=Object.freeze({
  "8713515021102":"9411917501",
  "8713515021119":"9411917502",
  "8713515021126":"9411917531",
  "8713515136981":"9413917501",
  "8713515136998":"9413917502",
  "8713515123400":"9413917531",
});
export function orderArticle(order,model,setA){
  if(!order||typeof order.ean!=="string"||!Object.hasOwn(nemefEans,order.ean))return null;
  const article=nemefEans[order.ean];
  return articles(model,setA).includes(article)?article:null;
}
export function articles(model,setA){
  if(!["4119","4139"].includes(model))return [];
  return (setA?["31"]:["01","02","31"]).map(end=>"9"+model+"175"+end);
}
const mm=v=>+v.toFixed(5);
const close=(a,b)=>Math.abs(a-b)<0.001;
function requireMatch(ok,msg){if(!ok)throw Error(msg)}
// Single isolated case without plate or projections. Its contact face is Z=4.
export function compareCase(doc,lock,{origin=0,reverse=false}={}){
  requireMatch(doc.bodies?.length===1&&doc.scale===1&&Number.isFinite(origin),
    "Kies een STEP met alleen de slotkast zonder plaat of schoten.");
  const [min,max]=doc.bodies[0];
  requireMatch(close(min[2],4)&&close(min[1]+max[1],0)&&max[2]>4,
    "Plaats de kast op Z=4 en centreer op Y=0.");
  const start=lock.caseTop-lock.plateTop;
  const x=reverse?origin-max[0]:min[0]-origin;
  const height=max[0]-min[0],width=max[1]-min[1];
  const margins=[x-start,start+lock.height-x-height,(lock.width-width)/2,lock.depth-max[2]].map(mm);
  requireMatch([...margins,height,width].every(Number.isFinite)&&height>0&&width>0,
    "Controleer kastpositie en afmetingen.");
  return {height:mm(height),width:mm(width),depth:mm(max[2]),margins,
    conflict:margins.some(v=>v<0)};
}
// Strict convex polygons only. Every other vertex must be on the same side of each edge.
export function boltOutlines(values,bolts){
  const pair=[];
  let at=0;
  for(let i=0;i<2;i++){
    const n=values[at++];
    requireMatch(Number.isInteger(n)&&n>=3&&n<=64,"Gebruik 3 tot 64 hoekpunten per schoot.");
    const pts=Array.from({length:n},()=>[values[at++],values[at++]]);
    let sign=0;
    for(const [j,[x,y]] of pts.entries()){
      const [u,v]=pts[(j+1)%n];
      for(const [k,[a,b]] of pts.entries()){
        if(k===j||k===(j+1)%n)continue;
        const cross=(u-x)*(b-y)-(v-y)*(a-x);
        requireMatch(Number.isFinite(cross)&&Math.abs(cross)>=1e-7&&sign*cross>=0,"Alleen gesloten, strikt convexe schootcontouren zonder dubbele punten.");
        sign=Math.sign(cross);
      }
    }
    const xs=pts.map(p=>p[0]),ys=pts.map(p=>p[1]),b=bolts?.[i];
    requireMatch(b&&[Math.min(...xs)-b.centre+b.height/2,Math.max(...xs)-b.centre-b.height/2,
      Math.min(...ys)+b.width/2,Math.max(...ys)-b.width/2].every(v=>Math.abs(v)<.00001),
      "Controleer eerst beide schootvolumes. Contour en omhullende maten moeten overeenkomen.");
    pair.push(pts);
  }
  requireMatch(at===values.length,"Overtollige punten in schootcontour.");
  return pair;
}
export function lockCadValues(doc,{kind,model,setA=false,origin=0,reverse=false,layer="",pocket}){
  const length=model==="4119"?174:238,pc=model==="4119"?55:72,lower=setA?18:12;
  requireMatch(articles(model,setA).length&&(!setA||model==="4139"),"Kies een ondersteunde /17-uitvoering.");
  requireMatch(Number.isFinite(origin)&&Number.isFinite(doc.scale)&&doc.scale>0,"Geef de plaatkop in mm op en gebruik CAD met bekende eenheid.");
  const x=a=>mm((a*doc.scale-origin)*(reverse?-1:1)),u=a=>mm(a*doc.scale);
  const step=!!doc.bodies;
  if(kind==="outline"){
    const rows=doc.rows.filter(r=>r.kind==="POLYGON"&&(!layer||r.layer===layer));
    requireMatch(!step&&rows.length===2,"Selecteer twee gesloten polylijnen in vooraanzicht.");
    const pts=rows.map(r=>r.pts.map(([a,b])=>[x(a),u(b)]));
    const head=p=>Math.min(...p.map(v=>v[0]));
    const values=pts.sort((a,b)=>head(a)-head(b)).flatMap(p=>[p.length,...p.flat()]);
    boltOutlines(values,pocket?.bolts);
    return values;
  }
  if(kind==="bolts"){
    requireMatch(step,"Kies een STEP met twee aparte, uitgeschoven schootvolumes.");
    const pair=doc.bodies.filter(([a,b])=>a[2]<0&&close(b[2],0)).map(([a,b])=>[
      mm((x(a[0])+x(b[0]))/2),u(b[0]-a[0]),u(b[1]-a[1]),u(-a[2]),u(a[1]+b[1])
    ]).sort((a,b)=>a[0]-b[0]);
    requireMatch(pair.length===2&&pair.every(([c,h,w,t,v])=>c>h/2&&c+h/2<length&&h>0&&w>0&&w<25&&t>0&&t<=60&&close(v,0))
      &&pair[1][0]-pair[0][0]>(pair[0][1]+pair[1][1])/2,"Verwacht twee losse, gecentreerde STEP-volumes op Z=0, uitsteek richting −Z.");
    return pair.flatMap(b=>b.slice(0,4));
  }
  const holes=[];
  for(const a of doc.rows){
    let h;
    if(step){
      if(a.axis!==2||!a.inner||!close(a.angle,2*Math.PI))continue;
      h={x:x(a.p[0]),y:u(a.p[1]),d:u(2*a.r),start:u(a.min[2]),end:u(a.max[2]),id:a.id};
    }else{
      if(a.kind!=="CIRCLE"||(layer&&layer!==a.layer))continue;
      h={x:x(a.x),y:u(a.y),d:u(a.d)};
    }
    if(![h.x,h.y,h.d].every(Number.isFinite)||h.d<=0||h.x<=0||h.x>=length)continue;
    holes.push(h);
  }
  const sorted=holes.sort((a,b)=>a.x-b.x);
  if(kind==="pc"){
    const rows=sorted.filter(h=>close(h.y,pocket?.drawing&&model==="4139"?51:50)&&(close(h.d,18)||close(h.d,lower)));
    requireMatch(rows.length===3&&close(rows[0].d,18)&&close(rows[1].d,18)&&close(rows[2].d,lower)&&
      close(rows[1].x-rows[0].x,pc)&&rows[2].x-rows[1].x>=9,"Verwacht drie boorcirkels op de gekozen doornmaat met de juiste PC en diameters.");
    return [rows[0].x,mm(rows[2].x-rows[1].x)];
  }
  const pilot=kind==="pilot";
  requireMatch(pilot||kind==="plate","Onbekende meetgroep.");
  requireMatch(!pilot||step,"Voorboordiepte vereist een STEP-houtmodel.");
  const rows=sorted.filter(h=>close(h.y,0)&&(pilot?h.d<4&&close(h.start,4):h.d>=4&&h.d<=8));
  requireMatch(rows.length===2&&close(rows[0].d,rows[1].d)&&rows[0].x<length/2&&rows[1].x>length/2,
    "Verwacht exact twee gelijke gaten op Y=0. Controleer plaatkop, laag en asrichting.");
  const [a,b]=rows;
  if(!pilot)return [a.x,b.x];
  requireMatch(a.id===b.id&&close(a.end,b.end)&&a.end>4&&a.end<=50&&
    doc.bodies[a.id][1][2]*doc.scale>a.end+0.001,"Twee gelijke blinde houtboringen vanaf Z=4 vereist. Controleer doorlopende gaten.");
  // A cylinder may also break through into a pocket inside the bounding box.
  for(const h of rows){
    const floor=doc.planes?.some(({id,min,max})=>id===h.id&&close(u(min[2]),h.end)&&close(u(max[2]),h.end)&&
      close(x((min[0]+max[0])/2),h.x)&&close(u(min[1]+max[1]),0)&&
      close(u(max[0]-min[0]),h.d)&&close(u(max[1]-min[1]),h.d));
    requireMatch(floor,"Geen vlakke boorbodem aangetoond. Controleer doorbraak en boorpunt.");
  }
  return [a.x,b.x,a.d,mm(a.end-4)];
}
export function lockCadCurrent(l,record){
  if(!record||!Array.isArray(record.values)||!Object.hasOwn(kinds,record.kind)||!Array.isArray(l.bolts??[]))return false;
  const b=l.screws,s=l.spindle;
  const fields={plate:b&&[b.upper,b.lower],pilot:b&&[b.upper,b.lower,b.diameter,b.depth],
    pc:s&&[s.y-l.plateTop,s.tail],bolts:l.bolts?.flatMap(a=>[a?.centre,a?.height,a?.width,a?.throwMm])};
  if(record.kind==="case"){
    const [x,h,w,z]=record.values;
    if(record.values.length!==4||!(x>0&&h>0&&x+h<(l.model==="4119"?174:238)&&w>0&&w<25&&z>4&&z<200))return false;
    fields.case=record.values;
  }
  if(record.kind==="outline"){
    try{boltOutlines(record.values,l.bolts)}catch{return false}
    fields.outline=record.values;
  }
  const v=fields[record.kind];
  return record.variant===l.model+"/"+(l.revision||"matrix")+(l.drawing?"/TEK":"")&&articles(l.model,l.revision==="9413917531_A").includes(record.article)&&
    /^[a-f0-9]{64}$/.test(record.sha256)&&v?.length===record.values?.length&&Array.isArray(v)&&
    v.every((x,i)=>Number.isFinite(record.values[i])&&Math.abs(x-record.values[i])<.00001);
}
