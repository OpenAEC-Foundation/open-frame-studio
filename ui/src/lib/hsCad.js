// A jig always uses mm from the closing end, Z from the centre of the member.
const near=(x,y)=>Math.abs(x-y)<1e-5;
const clean=v=>Math.round(v*1e6)/1e6+0;
const byX=(a,b)=>a[0]-b[0];
export function layerRole(name){
  if(/control|controle|review|ref(erence)?\b|hilfe|maat|dimens/i.test(name))return "";
  if(/^(nulpunt|montagepunt|origin|anschlagpunkt|datum)$/i.test(name))return "origin";
  if(/^(eindpunt|endpunkt|end_point)$/i.test(name))return "end";
  if(/^(greephart|griffmitte|handle_center|gh)$/i.test(name))return "gh";
  if(/slotkast|lockcase|schlosskasten|getriebekasten/i.test(name))return "lock";
  if(/contour|kontur|freiform|freeform/i.test(name))return "contours";
  if(/axle|wheel|wiel|laufroll|achsen|asgat|assen|roller/i.test(name))return "axes";
  if(/boor|boring|drill|bore|bohr|hole|per[cç]age/i.test(name))return "drills";
  if(/groef|groove|frees|slot|pocket|fr[aä]s|nut\b|mill/i.test(name))return "pockets";
  return "";
}
const groupName=r=>r.layer+" · "+(r.kind==="CIRCLE"?"Ø"+clean(r.d):r.kind==="POINT"?"punt":r.kind==="POLYGON"?"contour":"groef");
export function settings(doc,fb,member){
  const layers={};
  if(!doc.bodies)for(const row of doc.rows){
    const {layer}=row;
    const value=layer.match(/(?:depth|diepte|tief[e]?|prof)[ _=:-]*(\d+(?:[.,]\d+)?)/i);
    const key=groupName(row);
    if(!layers[key])layers[key]={role:row.kind==="POLYGON"&&layerRole(layer)==="pockets"?"contours":layerRole(layer),count:0,depth:value?Number(value[1].replace(",","."))*doc.scale||null:null};
    layers[key].count++;
  }
  let body=0;
  if(doc.bodies){
    const match=doc.bodies.findIndex(([lo,hi])=>near(hi[0]-lo[0],fb));
    if(match>=0)body=match;
  }
  let orientation="012",auto=false,top=false;
  if(doc.bodies&&member){
    const choices=[];
    doc.bodies.forEach(([lo,hi],i)=>{
      for(const order of ["012","021","102","120","201","210"]){
        const [x,y,z]=order.split("").map(Number);
        if(!near(hi[x]-lo[x],fb)||!near(hi[y]-lo[y],member.depth)||!near(hi[z]-lo[z],member.stile))continue;
        const ends=doc.rows.filter(r=>r.id===i&&r.inner&&r.axis===z&&near(r.angle,Math.PI));
        const first=ends.some(r=>near(r.min[z],lo[z])),last=ends.some(r=>near(r.max[z],hi[z]));
        if(first!==last)choices.push({body:i,orientation:order,top:last});
      }
    });
    if(choices.length===1){({body,orientation,top}=choices[0]);auto=true}
  }
  return {scale:doc.scale,origin:0,center:0,angle:0,reverse:false,flip:false,layers,body,orientation,auto,top,wheel:0};
}

function slotFromPolyline(r,xy){
  const pts=r.pts.map(([x,y])=>xy(x,y));
  const ys=pts.map(p=>p[1]),xs=pts.map(p=>p[0]);
  const w=Math.max(...ys)-Math.min(...ys);
  let u=Math.min(...xs),v=Math.max(...xs);
  if(!near(Math.min(...ys)+Math.max(...ys),0)||!w)throw Error("Groef niet gecentreerd. Controleer hartlijn en draaihoek.");
  for(const i of r.arcs){
    if(!near(xs[i],xs[(i+1)%4]))throw Error("Groef loopt niet in de lengterichting.");
    if(near(xs[i],Math.min(...xs)))u-=w/2;else v+=w/2;
  }
  const leftArc=u<Math.min(...xs),rightArc=v>Math.max(...xs);
  return [u,v-u,w,leftArc,rightArc];
}
function collect2d(doc,opt,out,fb){
  const marks={};
  for(const r of doc.rows){
    const {role}=opt.layers[groupName(r)];
    if(!["origin","end","gh"].includes(role))continue;
    if(marks[role]||!["POINT","CIRCLE"].includes(r.kind))throw Error("Kies één punt per montagereferentie.");
    marks[role]=r;
  }
  if(marks.end&&!marks.origin)throw Error("Eindpunt vereist een montagepunt.");
  if(marks.origin){
    const {x,y}=marks.origin;
    opt={...opt,origin:x,center:y};
    if(marks.end){
      const dx=marks.end.x-x,dy=marks.end.y-y;
      if(Math.abs(Math.hypot(dx,dy)*opt.scale-fb)>.001)throw Error("Montagepunten komen niet overeen met FB.");
      opt.angle=Math.atan2(dy,dx)*180/Math.PI;
      opt.reverse=false;
    }
    out.datum=[x,y,clean(opt.angle)];
  }
  const c=Math.cos(opt.angle*Math.PI/180),s=Math.sin(opt.angle*Math.PI/180);
  const xy=(x,y)=>[(opt.reverse?-1:1)*((x-opt.origin)*c+(y-opt.center)*s)*opt.scale,
    (opt.flip?-1:1)*((y-opt.center)*c-(x-opt.origin)*s)*opt.scale];
  for(const r of doc.rows){
    const {role,depth}=opt.layers[groupName(r)];
    if(!role||["origin","end","gh"].includes(role))continue;
    if(role==="contours"&&r.kind==="POLYGON"){
      (out.contours??=[]).push({depth,points:r.pts.map(p=>xy(...p).map(clean))});
      continue;
    }
    if(role==="lock"&&r.kind==="POLYGON"){
      if(out.lock||!marks.gh||r.pts.length!==4||!/(?:D|Ø)200(?:\D|$)/i.test(r.layer))
        throw Error("Rechthoekige kast vereist het greephart en de expliciete schijffrees D200.");
      const [u,v]=xy(marks.gh.x,marks.gh.y);
      const pts=r.pts.map(p=>xy(...p));
      const w=Math.max(...pts.map(p=>p[0]))-u;
      const ys=pts.map(p=>p[1]-v),low=Math.min(...ys),high=Math.max(...ys);
      if(!pts.every(([x,y],i)=>near(Math.abs(x-u),w)&&
          (near(y-v,low)||near(y-v,high))&&
          (near(x,pts[(i+1)%4][0])!==near(y,pts[(i+1)%4][1])))||!(depth>0))
        throw Error("Controleer het rechthoekige freespad van de schijffrees.");
      out.disc=200;
      out.lock=[w*2,high-low,depth,(low+high)/2].map(clean);
      continue;
    }
    if(role==="lock"&&r.kind==="SLOT"){
      if(out.lock||!marks.gh||r.arcs.length!==2)throw Error("Selecteer één ronde slotkastfrezing en één greephart.");
      const [u,v]=xy(marks.gh.x,marks.gh.y);
      const [y,l,w]=slotFromPolyline(r,(x,z)=>{
        const [a,b]=xy(x,z);
        return [b-v,a-u];
      });
      if(!(depth>0))throw Error("Slotkastdiepte ontbreekt.");
      out.lock=[w,l,depth,y+l/2].map(clean);
      continue;
    }
    if(role==="pockets"&&r.kind==="SLOT"){
      const [x,l,w,leftArc,rightArc]=slotFromPolyline(r,xy);
      if(leftArc===near(x,0)||rightArc===near(x+l,fb))throw Error("Recht groefeinde ligt niet op een vleugelrand.");
      out.pockets.push([x,l,w,depth]);
    }else if(role==="axes"&&["CIRCLE","POINT"].includes(r.kind))out.axes.push(xy(r.x,r.y)[0]);
    else if(role==="drills"&&r.kind==="CIRCLE")out.drills.push([...xy(r.x,r.y),r.d*opt.scale,depth]);
    else throw Error("Object en laagfunctie verschillen op "+r.layer+". Kies een andere laag.");
  }
}

function collect3d(doc,opt,out,fb,member){
  if(!doc.bodies[opt.body])throw Error("Geen geldig onderdeel geselecteerd.");
  const [x,y,z]=opt.orientation.split("").map(Number);
  const [lo,hi]=doc.bodies[opt.body];
  const along=v=>opt.reverse?hi[x]-v:v-lo[x];
  const across=v=>(opt.flip?-1:1)*(v-(lo[y]+hi[y])/2);
  const deep=r=>opt.top?hi[z]-r.min[z]:r.max[z]-lo[z];
  const start=r=>opt.top?hi[z]-r.max[z]:r.min[z]-lo[z];
  const ends=[];
  for(const r of doc.rows){
    if(!r.inner&&r.axis===y&&near(r.angle,Math.PI*2)&&(!opt.wheel||near(r.r*2,opt.wheel))){
      out.axes.push(along(r.p[x]));continue;
    }
    if(!r.inner||r.id!==opt.body||r.axis!==z)continue;
    if(near(r.angle,Math.PI*2)){
      out.drills.push([along(r.p[x]),across(r.p[y]),2*r.r,deep(r),start(r)]);
    }else if(near(r.angle,Math.PI)&&near(start(r),0)&&near(across(r.p[y]),0)){
      const u=along(r.p[x]),a=along(r.min[x]),b=along(r.max[x]);
      if(!near(Math.abs(a-b),r.r))throw Error("Schuin groefeinde in STEP.");
      ends.push({u,r:r.r,d:deep(r),left:near(u,Math.max(a,b))});
    }
  }
  ends.sort((a,b)=>a.u-b.u);
  let first;
  for(const e of ends){
    if(e.left){
      if(first)throw Error("Onduidelijke groefparen in STEP.");
      first=e;
    }else{
      if(first&&(!near(first.d,e.d)||!near(first.r,e.r)))throw Error("Ongelijke groefeinden in STEP.");
      if((first&&near(first.u,first.r))||near(e.u+e.r,fb))throw Error("Rond groefeinde raakt de vleugelrand.");
      const x0=first?first.u-first.r:0;
      out.pockets.push([x0,e.u+e.r-x0,2*e.r,e.d]);first=null;
    }
  }
  if(first&&near(first.u,first.r))throw Error('Rond groefeinde raakt de vleugelrand.');
  if(first)out.pockets.push([first.u-first.r,hi[x]-lo[x]-first.u+first.r,2*first.r,first.d]);
  if(out.pockets.length||out.drills.length){
    if(!near(hi[y]-lo[y],member.depth))throw Error("STEP-dwarsmaat wijkt af van de vleugeldiepte.");
    const planes=doc.planes.filter(f=>f.id===opt.body);
    for(const [u,l,w,d] of out.pockets){
      // A semicylinder alone can also belong to a recess or a fillet.
      for(const side of [-w/2,w/2]){
        const supported=planes.some(f=>{
          const ends=[along(f.min[x]),along(f.max[x])].sort((a,b)=>a-b);
          return near(across(f.min[y]),side)&&near(across(f.max[y]),side)&&near(start(f),0)&&near(deep(f),d)
            &&near(ends[0],near(u,0)?0:u+w/2)&&near(ends[1],near(u+l,fb)?fb:u+l-w/2);
        });
        if(!supported)throw Error("Geen rechte zijwanden voor de STEP-groef gevonden. Controleer het onderdeel.");
      }
    }
    if(!near(hi[x]-lo[x],fb))throw Error("Lengte van STEP-onderdeel wijkt af van FB. Kies het juiste onderdeel en assenstelsel.");
    for(const v of out.drills){
      const offset=v.pop();
      if(!out.pockets.some(([a,l,,d])=>v[0]>=a&&v[0]<=a+l&&near(offset,d)))throw Error("Cilinder begint niet op de groefbodem. Controleer het bewerkingsvlak.");
    }
  }
}

// Same conservative clearance limits as validate_reliefs in hs_tooling.rs.
function checkOutline(points,occupied){
  const n=points.length;
  const cross=([x,y],[u,v],[s,t])=>(u-x)*(t-y)-(v-y)*(s-x);
  const box=pts=>[0,1].map(i=>{
    const values=pts.map(p=>p[i]);
    return [Math.min(...values),Math.max(...values)];
  });
  const overlaps=(a,b)=>a.every(([lo,hi],i)=>lo<=b[i][1]&&hi>=b[i][0]);
  const bounds=box(points);
  if(occupied.some(b=>overlaps(bounds,b)))throw Error("Contour raakt een andere bewerkingszone.");
  let area=0;
  for(let i=0;i<n;i++){
    const a=points[i],b=points[(i+1)%n];
    area+=a[0]*b[1]-a[1]*b[0];
    if(Math.hypot(a[0]-b[0],a[1]-b[1])<.01||Math.abs(cross(a,b,points[(i+2)%n]))<1e-8)
      throw Error("Contour bevat een te korte zijde of overbodig hoekpunt.");
    for(let j=i+2;j<n;j++){
      if(!i&&j===n-1)continue;
      const c=points[j],d=points[(j+1)%n];
      if(cross(a,b,c)*cross(a,b,d)<=0&&cross(c,d,a)*cross(c,d,b)<=0&&overlaps(box([a,b]),box([c,d])))
        throw Error("Contour snijdt zichzelf.");
    }
  }
  if(Math.abs(area)<.02)throw Error("Contour te klein.");
  occupied.push(bounds);
}

export function mapCad(doc,opt,study){
  const out={axes:[],pockets:[],drills:[]};
  const fb=study.input.fb;
  if(doc.bodies)collect3d(doc,opt,out,fb,study.installed);
  else{
    if(!(opt.scale>0)||![opt.angle,opt.center,opt.origin].every(Number.isFinite))throw Error("Kies tekeneenheid, nulpunt en hoek.");
    collect2d(doc,opt,out,fb);
  }
  const m=study.installed;
  if(out.lock){
    const [w,l,d,dy]=out.lock;
    if(!out.lock.every(Number.isFinite)||w<1||l<w||w>=m.depth-4||d>=m.stile||
      m.height+dy-l/2<m.stile||m.height+dy+l/2>m.moving.height-m.stile)
      throw Error("Slotkast valt buiten de sluitstijl.");
    if((study.input.system==="si")!==!!out.disc)throw Error("Freeswijze past niet bij het beslag.");
    if(study.input.system==="gu"){
      if(d<m.spindle)throw Error("Slotkast bereikt greepas niet.");
    }else if(!study.pocket||out.lock.some((v,i)=>!near(v,study.pocket[i])))
      throw Error("Andere slotkast of freeswijze. Controleer beslag, doornmaat en onderlegger.");
  }
  if(out.contours?.length>8)throw Error("Maximaal acht vrije contouren.");
  const occupied=out.pockets.map(([x,l,w])=>[[x,x+l],[-w/2,w/2]]);
  for(const {points,depth} of out.contours??[]){
    if(!(depth>=.1&&depth<m.stile-2)||points.length<3||points.length>128||
       points.some(([x,z])=>!(x>=m.stile+1&&x<fb-m.stile-1&&Math.abs(z)<m.depth/2-1)))
       throw Error("Controleer contour, diepte en afstand tot de stijlen.");
    checkOutline(points,occupied);
  }
  out.axes=[...new Set(out.axes.map(clean))].sort((a,b)=>a-b);
  for(const key of ["drills","pockets"]){
    out[key]=out[key].map(row=>row.map(n=>Number.isFinite(n)?clean(n):null)).sort(byX);
    if(out[key].some(row=>row.some(v=>v==null)))throw Error("Vul per laag de ontbrekende totale diepte in mm in.");
  }
  if(out.axes.length&&out.axes.length!==4)throw Error(out.axes.length+" asposities gevonden. Selecteer vier unieke wielassen.");
  if(out.axes.some(x=>!(x>0&&x<fb)))throw Error("Wielassen buiten de vleugel. Controleer eenheid en nulpunt.");
  if(out.drills.length>10||out.pockets.length>2)throw Error("Meer dan 10 boringen of 2 groeven. Selecteer het juiste detail.");
  if(out.drills.some(([x,z,d,b])=>x<=0||x>=fb||d<=0||b<=0||Math.abs(z)+d/2>=study.installed.depth/2)||
    out.pockets.some(([x,l,w,d])=>x<0||l<w||x+l>fb+1e-6||d<=0||w<=0))throw Error("Bewerkingen buiten het profiel. Controleer de ligging.");
  if(!out.axes.length&&!out.pockets.length&&!out.drills.length&&!out.lock&&!out.contours)throw Error("Geen passende geometrie. Wijs lagen toe of kies een andere oriëntatie.");
  if(study.input.system==="ro"&&out.pockets.length){
    const [a,b]=study.mills;
    const [p,q]=out.pockets;
    if(!q||![p[0],p[1]-a,p[2]-22,q[0]-(fb-425),q[1]-b,q[2]-22,q[3]-p[3]].every(v=>near(v,0)))
      throw Error("De groeven komen niet overeen met Roto s20a1287-900.");
  }
  const {stile,depth}=study.installed;
  const ro=study.input.system==="ro";
  let end=0;
  for(const [x,l,w,d] of out.pockets){
    if(x<end||w<1||w>=depth-2||d<1||d>=stile-2)throw Error("Groeven overlappen of overschrijden de profielmaat.");
    end=x+l;
  }
  if(out.pockets.length&&out.axes.some((v,i)=>{
    const [x,l]=i<2?out.pockets[0]:out.pockets.at(-1);
    return v<=x||v>=x+l;
  }))throw Error("De asposities liggen buiten de bijbehorende groef.");
  for(const [i,[x,z,d,b]] of out.drills.entries()){
    if(ro&&d!==3.5)throw Error("Roto vereist Ø3,5 mm. Controleer het type boring.");
    const fits=out.pockets.some(([u,l,w,deep])=>{
      const r=w/2,dx=u===0&&x<r?0:x-Math.max(u+r,Math.min(x,u+l-r));
      return Math.hypot(dx,z)+d/2<r&&b>deep;
    });
    if(x<=d/2||x>=fb-d/2||b>=stile||(ro?Math.min(x,fb-x)<=b+d/2:Math.abs(x-stile)<=d/2||Math.abs(fb-stile-x)<=d/2)||
       out.drills.slice(0,i).some(([a,c,e])=>Math.hypot(a-x,c-z)<=(d+e)/2)||
       (out.pockets.length&&!fits))throw Error("Boring "+(i+1)+" raakt een rand, verbinding of andere boring. Controleer de diepte.");
  }
  if(ro&&out.drills.length&&out.drills.length!==5)throw Error("Roto vereist vijf boringen. Controleer de laagkeuze.");
  return out;
}