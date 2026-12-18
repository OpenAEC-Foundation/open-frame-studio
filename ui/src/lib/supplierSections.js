import {nemefAudit} from "./nemefAudit.js";
import {lockCadCurrent,boltOutlines,orderArticle} from "./lockCad.js";
import {boltFit} from "./boltFit.js";
import catalogue from "../../../profiles/wood/leveranciers.json" with {type:"json"};
export const sections=new Map(catalogue.map(p=>[p.id,p]));
export const jigs={
  "5146000":{length:89,radius:10,cutter:18,ring:24,back:9,leafBack:8,url:"https://www.urlings.nl/wp-content/uploads/2022/08/5146000-frm-scharnier-89-6.pdf"},
  "5141010":{length:76,radius:10,cutter:20,ring:30,url:"https://www.urlings.nl/wp-content/uploads/2022/08/5141010-frm-scharnier-76-80.pdf"}
};
export function memberRef(f,side){
  return f[side+"Profile"] || (side==="bottom" ? f.sillProfile : null) || f.profile;
}
export function berduLeaf(k){
  const f=k.frame;
  if(k.studio?.base||k.studio?.doorFit||!k.interior||!sections.has(f.profile?.id)||!f.profile.id.startsWith("berdu-")||
    f.sill||f.sillProfile||f.bottomProfile||f.jointsConfigured||k.layout||k.cells?.length!==1||
    k.cells[0].panelType!=="door"||f.shape?.shapeType!=="rectangular")return null;
  const h=f.outerHeight,w=f.outerWidth;
  const gaps=[35,22,10];
  const gap=gaps.find(g=>[2015,2115,2315].includes(h-53-g));
  const standard=gap!=null&&w>=732&&w<=1132&&(w-732)%50===0;
  return {standard,gap,width:w-106,height:gap==null?null:h-53-gap,thickness:sections.get(f.profile.id).sponning.width>=59?54:40};
}
export function provixDoorStudy(k){
  const f=k.frame;
  return !k.interior&&f.profile?.id==="provix-bu-6"&&f.frameDepth===114&&f.frameWidth===67&&
    !k.layout&&k.cells?.length===1&&k.cells[0].panelType==="door"&&f.shape?.shapeType==="rectangular";
}
export function machiningLeaf(k){
  if(provixDoorStudy(k))return {standard:true,study:true,top:70,width:k.frame.outerWidth-106,
    height:k.frame.outerHeight-140,thickness:64};
  const b=berduLeaf(k);
  return b&&{...b,top:53};
}
export const lockCases={
  "4109":[122,81.3,16,174],"4119":[116.5,80,16,174],
  "4139":[150,77,17,238],"4219":[170,96,19.5,260]
};
export const ivanaPattern=[[-34,22],[-18,10],[18,10],[34,22]];
// Nemef D000088056/4, pp. 2–3. D is the body length. The Y/Z transition
// is not dimensioned. zEnd is the order allowance per end, never inferred.
export const vs4000={width:25,length:192,body:150,diameter:22,deep:26,shallow:10,offset:21};
export function strikeStages(s){
  const first=[0,192,25,s.lip];
  if(s.zEnd==null)return [first,[s.offset,s.length,s.width,24]];
  const v=vs4000;
  return [first,[s.offset,s.length,v.diameter,v.shallow],
    [s.offset+s.zEnd,s.length-2*s.zEnd,v.diameter,v.deep]];
}
export function routingCheck(k,job=k.hingeRouting){
  if(!job)return {};
  const f=k.frame,p=sections.get(memberRef(f,job.side)?.id),spec=jigs[job.jig];
  const fail=issue=>({issue:"Scharniermal · "+issue});
  if(!p||!Object.hasOwn(jigs,job.jig)||p.id!==job.profileId||p.supplierSection.usage!=="door"||
     !["left","right"].includes(job.side)||!!k.interior!==p.id.startsWith("berdu-")||
     f.frameDepth!==p.depth||f.frameWidth!==p.width||!f.material?.wood||f.sill||f.jointsConfigured||
     f.shape?.shapeType!=="rectangular"||k.layout||k.cells?.length!==1||k.cells[0].panelType!=="door")
    return fail("Controleer het deurvak, profiel en de gekozen stijl.");
  if(!Array.isArray(job.centres)||!job.centres.length||job.centres.length>4||
    job.centres.some((c,i)=>!Number.isFinite(c)||c-spec.length/2<67||c+spec.length/2>f.outerHeight-67||
      i>0&&c-job.centres[i-1]<=spec.length))return fail("Geef 1–4 oplopende, vrije hartmaten vanaf boven op.");
  if(!Number.isFinite(job.width)||job.width<spec.radius||job.width>p.sponning.width-1||
     !Number.isFinite(job.depth)||job.depth<=0||job.depth>=17)return fail("Controleer de bladbreedte en freesdiepte.");
  const leaf=machiningLeaf(k);
  if((leaf?.height??f.outerHeight-100)>2600)return fail("Deurhoogte boven het malbereik van 2600 mm.");
  const outside=p.sponning.type==="buitensponning";
  const route={outside,...job,...spec,offset:(spec.ring-spec.cutter)/2,seat:p.width-p.sponning.depth,
    v0:outside?0:p.depth-job.width,v1:outside?job.width:p.depth,remaining:p.sponning.width-job.width};
  if(job.leafPocket||job.nemef||job.ivana){
    if(!leaf?.standard||p.id!==f.profile.id||f.outerWidth<=306||leaf.height<=0)
      return fail("Controleer het deurtype en de bladmaat.");
  }
  if(job.nemef!=null){
    const {model,caseTop,plateTop,axis}=job.nemef;
    if(typeof model!=="string"||!Object.hasOwn(lockCases,model))return fail("Onbekend slot.");
    const drawing=job.nemef.drawing??false;
    if(typeof drawing!=="boolean"||drawing&&!["4119","4139"].includes(model))return fail("Onbekende artikeltekening.");
    const [height,b,c,length]=drawing&&model==="4119"?[122,81.3,16,174]:lockCases[model];
    if(![caseTop,plateTop,axis].every(Number.isFinite)||plateTop<=0||plateTop+length>=leaf.height||
       caseTop<=plateTop||caseTop+height>=plateTop+length||axis<=12.5||axis>=leaf.thickness-12.5)
      return fail("Controleer bovenkanten van slotkast en voorplaat en de asmaat.");
    const {spindle,screws,strike,template,revision,bolts}=job.nemef;
    const setA=revision==="9413917531_A";
    const kit=setA||revision==="4139-17-12";
    if(revision!=null&&(!kit||model!=="4139"))return fail("Montageblad hoort niet bij dit slot.");
    const lower=setA?18:12;
    if(template!=null&&(typeof template!=="string"||!template.trim()||template.length>40||/[\x00-\x1f\x7f]/.test(template)))
      return fail("Controleer het ordermalnummer.");
    const pc=model==="4119"?55:model==="4139"?72:null;
    if(spindle){
      const {y,tail}=spindle;
      if(!pc||![y,tail].every(Number.isFinite)||y-9<=caseTop||tail<9||y+pc+tail+lower/2>=caseTop+height)
        return fail("Controleer krukhoogte en onderste cilinderhart. PC-mal alleen voor 4119 en 4139.");
    }
    if(screws){
      const {upper,lower,diameter,depth}=screws,r=diameter/2;
      if(![upper,lower,diameter,depth].every(Number.isFinite)||r<=0||r>=2||depth<=0||depth>46||
        upper<=r||lower>=length-r||plateTop+upper+r>=caseTop||plateTop+lower-r<=caseTop+height)
        return fail("Voorplaatboring buiten plaat of overlappend met kastgat.");
    }
    if(strike){
      const {start,lip,offset,width,length:len}=strike;
      if(kit){
        if(strike.zEnd!==19.5||width!==22||lip!==1.5||len<=61)
          return fail("4139/17 · controleer schroefharten en zone C van 19,5 mm.");
      }else if(strike.zEnd!=null&&(!Number.isFinite(strike.zEnd)||strike.zEnd<11||strike.zEnd>=64||
        offset!==21||width!==22||len!==150||lip>=10))
        return fail("D000088056/4 · controleer Ø22, lengte 150, start 21, randdiepte en eindzones.");
      if(!pc||memberRef(f,job.side==="left"?"right":"left")?.id!==p.id||
        ![start,lip,offset,width,len].every(Number.isFinite)||axis+12.5>=p.sponning.width||
        start<=0||start+192>=leaf.height||(!kit&&(start>=caseTop||start+192<=caseTop+height))||
        lip<=0||lip>=24||width<=0||width>=25||offset<12.5||len<=width||offset+len>179.5)
        return fail("Controleer de VS4000-II, komcontour en positie op de sluitstijl.");
    }
    route.nemef={revision,setA,kit,drawing,bolts,template,spindle:spindle?{...spindle,lower,pc,dm:drawing&&model==="4139"?51:50,jig:drawing&&model==="4139"?null:pc===55?"5664001":"5664011"}:null,screws,strike,model,axis,thickness:leaf.thickness,top:leaf.top,caseTop,plateTop,height,length,width:kit?18:c+2,depth:kit?82:b+2};
    const records=job.nemef.cad??[];
    if(!Array.isArray(records)||records.length>6||new Set(records.map(c=>c?.kind)).size!==records.length||
      records.some(c=>!c||c.article!==records[0].article||!lockCadCurrent(job.nemef,c)||
        ![c.source,c.revision].every(t=>typeof t==="string"&&t.trim()&&new TextEncoder().encode(t).length<=256&&!/[\x00-\x1f\x7f]/.test(t))))
      return fail("CAD-bronnen en beslagmaten komen niet overeen. Controleer het artikel en verwijder afwijkende koppelingen.");
    const order=job.nemef.order;
    if(order!=null){
      const article=orderArticle(order,model,setA);
      if(!article||records.some(c=>c.article!==article))
        return fail("EAN, montageblad en CAD-artikelen horen niet bij dezelfde uitvoering.");
      if(![order.lot,order.revision].every(t=>typeof t==="string"&&t.trim()&&[...t].length<=32&&!/[\p{Cc}]/u.test(t)))
        return fail("Voer lot en productierevisie van de levering in of laat alle drie ordergegevens leeg.");
      route.nemef.order={...order,article};
    }
    if(records.length)route.nemef.cad=records;
    const outline=records.find(c=>c.kind==="outline");
    if(outline)route.nemef.outlines=boltOutlines(outline.values,bolts);
    if(bolts!=null){
      route.nemef.fit=boltFit(route.nemef);
      if(!route.nemef.fit)return fail("Controleer schootmaten, beide komopeningen en hun volgorde.");
    }
  }
  if(job.ivana!=null){
    const {diameter,depth}=job.ivana;
    if(job.jig!=="5146000"||job.width<25||job.depth!==3||job.leafPocket?.depth!==3||job.leafPocket.width<25||
      ![diameter,depth].every(Number.isFinite)||diameter<=0||diameter>=4.5||depth<=0||depth>=42)
      return fail("Ivana 89 vereist twee 3 mm diepe uitnames, breedte ≥ 25 mm en geldige voorboormaten.");
    const {receiverDepth}=job.ivana;
    const delta=+(job.width-job.leafPocket.width+0.95).toFixed(3);
    if(receiverDepth!=null&&(!Number.isFinite(receiverDepth)||receiverDepth<=11.7||receiverDepth>=42||Math.abs(delta)>=4))
      return fail("Dievenklauw past niet in de opname. Controleer asverschil en boordiepte.");
    route.ivana={diameter,depth,receiverDepth,delta};
  }
  if(job.leafPocket!=null){
    const {width,depth}=job.leafPocket;
    if(!leaf?.standard||p.id!==f.profile.id||!Number.isFinite(width)||width<spec.radius||
      width>leaf.thickness-1||!Number.isFinite(depth)||depth<=0||depth>=17||
      job.centres.some(y=>y-leaf.top-spec.length/2<=0||y-leaf.top+spec.length/2>=leaf.height))
      return fail("Controleer de tabelmaat, freesmaat en vrije ruimte op de deur.");
    route.leafPocket={width,depth,remaining:+(leaf.thickness-width).toFixed(3),
      localCentres:job.centres.map(y=>+(y-leaf.top).toFixed(3))};
  }
  const notes=["Hartmaten, breedte en diepte uit order. Controleer proefpassing."];
  if(spec.back&&spec.back!==route.remaining)notes.push("Achterhout "+route.remaining+" mm wijkt af van Urlings 9 mm.");
  if(route.leafPocket&&spec.leafBack&&route.leafPocket.remaining!==spec.leafBack)
    notes.push("Achterhout deur "+route.leafPocket.remaining+" mm wijkt af van Urlings 8 mm.");
  if(leaf?.study)notes.push("Provix · pasmodel met proefmaten. Aanslag, draairichting en malpassing controleren.");
  else if(leaf)notes.push("Malspeling boven/zij 2/1 mm · Berdu 3/3 mm. Controleer aanslag.");
  if(route.nemef){
    const l=route.nemef;
    l.holds=[];
    l.audit=nemefAudit(l);
    if(l.audit){
      const a=l.audit;
      l.holds.push(...a.errors,a.depthText,a.jigText,a.nightText,
        "Nog te verifiëren op ordermal · "+a.open.join(", ")+".");
    }
    if(!l.template)l.holds.push("Ordermal en revisie ontbreken.");
    if(l.strike&&!l.fit)l.holds.push("Schootpassing nog niet gemeten.");
    if(l.fit)l.holds.push(...l.fit.map(v=>v.text));
    if(l.strike)l.holds.push(l.kit?"4139/17 · 19,5 mm per eindzone. Controleer komharten en meegeleverde kom.":l.strike.zEnd==null?"Oude proefcontour · kies Nemef D000088056/4.":"Kom · controleer eindzones, randdiepte en positie op de mal.");
    if(l.spindle){
      const h=+(l.spindle.tail+9+l.spindle.lower/2).toFixed(3);
      l.holds.push("Cilinderopening "+h+" mm hoog · controleer onderhart op de mal.");
      if(h<33.5)l.holds.push("Bij Ø17 × 33 mm reikt de cilinder onder het boorgat.");
    }
    if(l.screws)l.holds.push("Controleer voorplaatharten en voorboordiepte afzonderlijk op de mal en in het hout.");
  }
  return {route,notes};
}

export function assignSections(k,cuts,warnings){
  const f=k.frame,leaf=berduLeaf(k),{route,notes,issue}=routingCheck(k);
  if(issue)warnings.push(issue);
  if(notes)warnings.push(...notes,...(route.nemef?.holds??[]));
  if(leaf&&!leaf.standard)warnings.push("Berdu RZ 200 · buiten tabelmaat. Controleer de deurmaat en ruimte onder de deur.");
  if(provixDoorStudy(k))warnings.push("Detail 6 · deurblad alleen als referentie met proefmaten, buiten de bestellijst.");
  if(f.profile?.id?.startsWith("provix-"))warnings.push("Provix · controleer de overige randen en de dorpel apart.");
  for(const cut of cuts){
    const side=/^frame_(left|right|top|bottom)$/.exec(cut.memberType)?.[1];
    if(!side)continue;
    const profile=sections.get(memberRef(f,side)?.id);
    if(!profile)continue;
    if(f.frameDepth!==profile.depth||f.frameWidth!==profile.width||f.shape?.shapeType!=="rectangular"||
       side==="bottom"||!!k.interior!==profile.id.startsWith("berdu-")){
      warnings.push(cut.pieceId+" · profiel en toepassing komen niet overeen.");
      continue;
    }
    const opposite=route?.side==="left"?"right":"left";
    cut.supplier={profile,side,lock:side===opposite?route?.nemef:null,originY:side==="top"?0:f.frameWidth,interior:!!k.interior,leaf:route?.side===side?machiningLeaf(k):leaf,route:route?.side===side?route:null,notes:route?.side===side?notes:[]};
    cut.profileName=profile.name;
  }
}
