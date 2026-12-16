import {glassCheck} from "./sectionAudit.js";
import {assignSections} from "./supplierSections.js";
import {frameSection} from "./trialGeometry.js";
import {hsBlanks} from "./hsBlanks.js";
import {cutRows} from "./dividerJoinery.js";
import {materialKey,libraryIssues} from "./workshop.js";

// Millimetres in the outside view, positive Z toward the room.
// All cutter coordinates below are relative to the moving leaf.
export function movingParts(h){
  const m=h?.installed;
  if(!m||h.issue)return [];
  const {width:w,height:l}=m.moving,s=m.stile,t=m.depth;
  const prefix=m.member.slice(0,-2),mitre=h.input.system==="ro";
  const parts=hsBlanks(w,l,s,t,mitre).map(blank=>({...blank,id:prefix+blank.suffix,ops:[]}));
  const lock=parts[m.left?0:1],direction=m.left?1:-1;
  if(lock.id!==m.member)throw Error("Stukcode van de sluitstijl ontbreekt.");
  const along=x=>m.left?x:w-x;
  const z=t/2,gh=m.height,gx=along(m.spindle);
  if(h.pocket){
    const [width,length,depth,offset]=h.pocket;
    const reach=depth+(h.mills?h.input.groove:0);
    lock.ops.push({kind:h.input.system==="si"?"disc":"lock",side:direction,
      origin:[along(0),gh+offset,z],width,length,depth:reach});
  }
  if(h.cup){
    const [width,length,depth,offset]=h.cup;
    lock.ops.push({kind:"cup",origin:[gx,gh+offset,0],width,length,depth});
  }
  // PZ pair, not a racetrack slot. Preserve the two intersecting circular boundaries.
  const source={si:"KH0130-01 fig. 25 p.30",ro:"IMO 324 DE v1 §9.3.3 p.78"}[h.input.system];
  const pz=source&&JSON.stringify(h.holes)===JSON.stringify([[40,12],[0,h.input.system==="si"?20:18],[-40,12],[-69,20],[-85,20]]);
  for(const [dy,d] of pz?h.holes.slice(0,3):h.holes)
    lock.ops.push({kind:"handle",origin:[gx,gh+dy,t],diameter:d,depth:z});
  if(pz)lock.ops.push({kind:"pz",origin:[gx,gh-69,t],diameter:20,depth:z,pitch:16,source});
  for(const [u,length,width,depth] of h.tooling.pockets){
    const x=Math.min(along(u),along(u+length));
    for(const part of parts.slice(0,3)){
      const a=part.start[0],b=a+part.size[0];
      const corner=mitre&&part===parts[0]?x<depth:mitre&&part===parts[1]?x+length>w-depth:true;
      if(corner&&x<b&&x+length>a)part.ops.push({kind:"groove",origin:[x,0,z],width,length,depth,
        openStart:Math.abs(x)<.00001,openEnd:Math.abs(x+length-w)<.00001});
    }
  }
  for(const [u,v,d,depth] of h.tooling.drills){
    const x=along(u),part=mitre?parts[2]:parts.slice(0,3).find(p=>x-d/2>p.start[0]&&x+d/2<p.start[0]+p.size[0]);
    if(!part)throw Error("Wagenboring raakt een verbinding.");
    part.ops.push({kind:"pilot",origin:[x,0,z+v],diameter:d,depth});
  }
  for(const c of h.tooling.contours??[]){
    const points=c.points.map(([u,v])=>[along(u),0,z+v]);
    parts[2].ops.push({kind:"polygon",points,origin:points[0],depth:c.depth});
  }
  return parts.map(part=>{
    const local=pt=>pt.map((v,i)=>+(v-part.start[i]).toFixed(6));
    return {...part,ops:part.ops.map(op=>({...op,origin:local(op.origin),
      ...(op.points?{points:op.points.map(local)}:{})}))};
  });
}

export const operations={pz:"Profielcilinder",disc:"Schijffrees Ø200",lock:"Slotkast",cup:"Greepkom",handle:"Greepboring",groove:"Wagengroef",pilot:"Wagenboring",polygon:"Vrije contour"};

export async function fileDigest(file){
  if(file.size>64*1024*1024||!file.size)throw Error("Selecteer een bestand tot 64 MiB.");
  const bytes=await crypto.subtle.digest("SHA-256",await file.arrayBuffer());
  return Array.from(new Uint8Array(bytes),b=>b.toString(16).padStart(2,"0")).join("");
}

export function processErrors(s){
  if(!s)return [];
  const num=(v,max=1e7)=>Number.isFinite(v)&&v>=0&&v<=max;
  if(typeof s.source!=="string"||!s.source.trim()||s.source.length>512||s.digest&&!/^[a-f0-9]{64}$/i.test(s.digest))return ["Vul een tekeningnummer of bron in."];
  if(!num(s.stock,100000)||s.stock<1||!num(s.kerf)||s.kerf>=s.stock||
    ![s.price,s.hourly,s.minutes].every(x=>num(x)))return ["Controleer lengte, zaagsnede en tarieven."];
  if([s.maxMass,s.glassMass,s.maxUw,s.minDay,s.minVent].some(v=>v!=null&&(!num(v)||!v))||s.otherMass!=null&&!num(s.otherMass))return ["Controleer de massawaarden en projecteisen."];
  const sourceHash=s.hs?.mount?.jig?.reference?.match(/#([a-f0-9]{16}|[a-f0-9]{64})$/i)?.[1];
  if(sourceHash&&s.digest&&!s.digest.toLowerCase().startsWith(sourceHash.toLowerCase()))return ["Het gekozen bestand wijkt af van de bron van de ordermal."];
  if(s.hs&&(!s.hs.mount?.jig||!["ro","si","gu"].includes(s.hs.system)))return ["Koppel eerst het beslag aan een pui."];
  return [];
}

export function matchOrder(row,lib){
  const actual=row.production?.hsInstallation,stored=lib?.process?.hs;
  if(processErrors(lib?.process).length)return "Controleer de bron en gegevens van de fabrieksversie.";
  if(!stored||!actual?.installed)return "Geen gekoppelde beslagset of mal.";
  if(materialKey(row.k)!==lib.material||row.k.frame.profile?.id!==lib.profile)return "Ander materiaal of basisprofiel.";
  const m=actual.installed,j=stored.mount.jig;
  if(actual.input.system!==stored.system||actual.input.fb!==stored.fb||actual.input.fh!==stored.fh||
    (j&&(j.depth!==m.depth||j.stile!==m.stile)))return "Beslagset of vleugelmaten wijken af.";
  if(!j)return "Geen ordermal in deze versie.";
  if(j.system!==stored.system||Math.abs(j.fb-stored.fb)>.001||!j.reference?.trim()||j.axes?.length!==4||!j.drills?.length)
    return "Onvolledige ordermal of afwijkende referentiematen.";
  if(stored.mount.clearance!=null&&stored.mount.clearance<1)
    return "Ongeldige tussenruimte.";
  if(stored.mount.clearance!=null&&(row.k.frame.edges?.[3]?.dtsArticle||stored.mount.clearance>row.k.frame.frameDepth-2*m.depth))
    return "Het gekozen spoor past niet in deze kozijnopbouw.";
  if(stored.mount.spindle<16||stored.mount.spindle>m.stile-16)
    return "Greepas ligt buiten de toepasbare zone.";
  return "";
}

export function planStock(cuts,s,count=1){
  if(!s||processErrors(s).length||!Number.isInteger(count)||count<1||count>10000)return null;
  const groups=new Map(),excluded=[];
  let pieces=0;
  for(const c of cuts){
    const length=c.grossLengthMm,qty=(c.quantity??1)*count;
    if(c.arc||c.unknownGross||!(length>0)||length>s.stock||!Number.isSafeInteger(qty)||qty<1){
      excluded.push(c.pieceId);continue;
    }
    if((pieces+=qty)>20000)return null;
    const key=JSON.stringify([c.material,c.profileName,c.profileId]);
    if(!groups.has(key))groups.set(key,[]);
    const a=groups.get(key);
    for(let i=0;i<qty;i++)a.push({id:c.pieceId,length,profile:c.profileName});
  }
  const bars=[];
  for(const items of groups.values()){
    const current=[];
    for(const item of items.sort((a,b)=>b.length-a.length)){
      let bar=current.find(b=>b.left>=item.length+s.kerf);
      if(!bar){bar={profile:item.profile,left:s.stock,items:[]};current.push(bar)}
      bar.left-=item.length+(bar.items.length?s.kerf:0);
      bar.items.push(item);
    }
    bars.push(...current);
  }
  const material=bars.length*s.stock*s.price/1000,labour=pieces*s.minutes*s.hourly/60;
  return {bars,material,labour,total:material+labour,excluded,pieces};
}

// Conservative occupied envelopes in the frame elevation, with depth bands
// from the interior face. An overlap is a review point, not proof of contact.
export function jointChecks(cut){
  const boxes=[],issues=[];
  for(const entry of cut.mortises){
    const t=entry.tenon;
    const points=t.tip?[...t.shoulder,...t.bottom]:t.crossRangeMm.flatMap(u=>
      [t.shoulderCenter[entry.vertical?1:0],t.bottomAxisMm].map(v=>entry.vertical?[u,v]:[v,u]));
    const [x,y]=[0,1].map(i=>points.map(p=>p[i]));
    const a=[Math.min(...x),Math.max(...x)],b=[Math.min(...y),Math.max(...y)];
    for(const z of t.zFromInsideMm){
      const extents=[a,b,z];
      for(const prev of boxes){
        if(extents.every(([lo,hi],i)=>Math.min(hi,prev.extents[i][1])-Math.max(lo,prev.extents[i][0])>.001))
          issues.push(cut.pieceId+" · controleer overlappende gatgebieden van "+prev.id+" en "+entry.id);
      }
      boxes.push({id:entry.id,extents});
    }
    if(t.mortiseDepthMm<t.tenonLengthMm||t.bottomClearanceMm<0)
      issues.push(cut.pieceId+" · onvoldoende gatdiepte voor "+entry.id);
  }
  return [...new Set(issues)];
}

export function performance(row,thermal){
  const k=row.k,h=row.production?.hsInstallation;
  const capacity=k.cells.map(c=>c.hardwareSet?.ventilation?.capacityDm3s).filter(v=>Number.isFinite(v)&&v>=0);
  const known=h?.installed&&k.cells.length===1&&row.production.glassList.length===2;
  return {uw:thermal?.uwValue>0?thermal.uwValue:null,day:known?thermal?.areaGlassM2??null:null,
    vent:capacity.length?capacity.reduce((a,b)=>a+b,0):null};
}

export function dossier(row,lib,count=1,thermal=null){
  const p=row.production,h=p.hsInstallation,s=lib?.process;
  const cuts=cutRows(p),parts=movingParts(h);
  const warnings=[...row.issues,...libraryIssues(row,lib),...processErrors(s),
    ...(h?.holds??[]),...(h?.tooling?.hold??[]),...(h?.issue?[h.issue]:[])];
  assignSections(row.k,cuts,warnings);
  const sectionChecks=glassCheck(row.k);
  for(const cut of cuts)if(cut.supplier)cut.supplier.checks=sectionChecks.filter(c=>c.side===cut.supplier.side);
  const metrics=performance(row,thermal);
  for(const [key,value,title,upper] of [["maxUw",metrics.uw,"Uw",true],["minDay",metrics.day,"Dagmaat",false],["minVent",metrics.vent,"Ventilatie",false]]){
    if(s?.[key]>0){
      if(value==null)warnings.push(title+" · geen toetsbare gegevens.");
      else if(upper?value>s[key]:value<s[key])warnings.push(title+" · "+value+" wijkt af van projecteis "+s[key]+".");
    }
  }
  if(h?.installed&&!h.tooling?.drills?.length)warnings.push("Wagenboringen ontbreken.");
  if(s?.hs&&matchOrder(row,lib))warnings.push(matchOrder(row,lib));
  if(s?.hs?.mount?.jig&&JSON.stringify(s.hs.mount)!==JSON.stringify(h?.input.mount))
    warnings.push("De actieve montage wijkt af van de bibliotheek.");
  for(const cut of cuts)warnings.push(...jointChecks(cut));
  const shaped=row.k.frame.shape?.shapeType;
  const complex=shaped&&shaped!=="rectangular";
  if(complex)warnings.push("Afwijkende buitencontour. Controleer ontwikkelde lengtes apart.");
  const invalidLibrary=!!lib&&(materialKey(row.k)!==lib.material||row.k.frame.profile?.id!==lib.profile);
  const stock=complex||invalidLibrary?null:planStock(cuts,s,count);
  if(stock&&(!s.price||!s.hourly||!s.minutes))warnings.push("Een of meer zaagtarieven zijn nul. Raming onvolledig.");
  if(stock?.excluded.length)warnings.push("Buiten zaagplan en raming: "+stock.excluded.join(", "));
  const glazing=p.glassList.find(g=>g.pieceId===h?.installed?.member.replace(/-RS[LR]$/,""));
  let mass=null;
  if(h?.installed){
    if(!invalidLibrary&&glazing?.areaM2>0&&s?.glassMass>0&&s.otherMass!=null&&s.maxMass>0){
      mass=glazing.areaM2*s.glassMass+s.otherMass;
      if(h.input.system==="ro"&&mass>300)warnings.push("Roto standaardset tot 300 kg overschreden.");
      if(mass>s.maxMass)warnings.push("Schuifdeel overschrijdt de opgegeven massagrens.");
    }else warnings.push("Massacontrole onvolledig. Controleer glas, raamwerk en beslag.");
  }
  for(const j of [...(p.dividerJoints??[]),...(p.archJoints??[])])
    if(j.issue)warnings.push(j.pieceId+" · "+j.issue);
  for(const part of parts){
    const cut=cuts.find(c=>c.pieceId===part.id);
    if(!cut||Math.abs(cut.netLengthMm-part.net)>.01)
      warnings.push(part.id+" · afwijkende zaaglengte");
  }
  return {frame:row.k.id,sectionChecks,section:frameSection(row.k.frame),mark:row.k.mark,count,cuts,parts,stock,mass,metrics,library:lib??null,
    shape:row.k.frame.shape, outer:[row.k.frame.outerWidth,row.k.frame.outerHeight],
    warnings:[...new Set(warnings)],release:false,units:"mm",
    datum:"Per deel vanaf links onder buitenzijde, X rechts, Y omhoog, Z naar binnen. Doorlopende groeven afkappen op deelgrenzen."};
}
