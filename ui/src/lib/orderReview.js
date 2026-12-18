import {settings,mapCad} from "./hsCad.js";

export const references={
  gu:"GU-934 · 6-39690-01-0-0 · 0-48511/12/67-FJ",
  si:"HS300 · H48.HS_HZS103DE · PABB0170-52101 / PALB0070-30001",
  ro:"Patio Lift · 840245 met adapter · s20a1287-900 (geen 899520/899522)"
};
export function compareJig(h,doc,hash){
  const j=h.input.mount?.jig;
  if(!j||!h.installed)throw Error("Koppel eerst een ordermal in de beslagstudie.");
  const cad=mapCad(doc,settings(doc,h.input.fb,h.installed),h);
  const issues=[];
  const id=j.reference.match(/#([a-f0-9]{16}|[a-f0-9]{64})$/i)?.[1]?.toLowerCase();
  if(!id||!hash.startsWith(id))issues.push("Bestandskenmerk ontbreekt of wijkt af.");
  else if(id.length!==64)issues.push("Oude verkorte hash. Importeer opnieuw voor volledige SHA-256.");
  if(hash==="5aabdaca711837fee1f1b25e89327f955c8bb1deb504f5be2db4cac869f06a74")
    issues.push("OFS-proefmal. Geen leveranciersbestand.");
  if(doc.skipped)issues.push(doc.skipped+" objecten overgeslagen.");
  function compare(a,b,name){
    if(Array.isArray(a)&&Array.isArray(b)&&a.length===b.length){
      a.forEach((v,i)=>compare(v,b[i],name+(/\d$/.test(name)?".":" ")+(i+1)));return;
    }
    if(typeof a==="number"&&Math.abs(a-b)<1e-5)return;
    issues.push(name+" · CAD "+JSON.stringify(a)+" / model "+JSON.stringify(b));
  }
  for(const [key,label] of [["axes","Wielas"],["drills","Boring"],["pockets","Groef"]])
    compare(cad[key],h.tooling[key],label);
  const loops=items=>(items??[]).map(c=>[c.depth,c.points]);
  compare(loops(cad.contours),loops(h.tooling.contours),"Contour");
  if(cad.lock)compare(cad.lock,h.pocket,"Slotkast");
  else if(h.pocket)issues.push("Slotkast niet aangetoond in deze mal.");
  return {hash,reference:j.reference,issues,cad,release:false};
}

export const gaps={
  "Raam binnen":[2,3,2,3],"Raam buiten":[2,3,2,6],
  "Raamstel binnen":[2,4,2,3],"Raamstel buiten":[2,4,2,6],
  "Deur binnen":[2,3,2,3],"Deur buiten":[2,3,2,6],
  "Deurstel binnen":[2,4,2,3],"Deurstel buiten":[2,4,2,6],
  "Valraam":[2,2,2,2],"Uitzetraam":[2,6,2,2]
};
export const labels=type=>["Valraam","Uitzetraam"].includes(type)?
  ["Boven","Onder","Links","Rechts"]:["Hangnaad","Sluitnaad","Boven","Onder"];
const valid=v=>Number.isFinite(v)&&v>=0;
export function review(wood,glass,input,uw){
  const result=[];
  function check(name,value,min,max=Infinity){
    const status=!valid(value)||!valid(min)?"open":value+1e-10<min||value>max+1e-10?"afwijking":"binnen grens";
    const limit=!valid(min)?"—":max===Infinity?"≥ "+min:min===0?"≤ "+max:min+" – "+max;
    result.push({name,value:value??null,limit,status});
  }
  const f=input;
  if(wood){
    const bearing=f.side==="binnen"?13:f.side==="buiten"?15:null;
    check("KVT 12.2 · sponninghoogte",f.height,17);
    check("Achterhout",f.back,f.height===17?13:f.height===20?15:null);
    check("Oplegging glaslat",f.bearing,bearing);
    check("Sponningbreedte",f.width,bearing&&glass>0&&valid(f.tape)&&valid(f.bearing)?
      glass+f.tape+Math.max(f.bearing,bearing):null);
    check("Kleinste omtrekspeling (nominaal)",f.clearance,5);
    const target=gaps[f.type];
    if(target)target.forEach((v,i)=>check((f.type.startsWith("Deur")?"KVT 28.5":"KVT 20.4")+" · "+labels(f.type)[i],f["gap"+i],v-1,v+1));
    else check("Naden en beslag per systeem",null,null);
  }
  if(f.housing){
    check("Bbl · U modelindicatie W/(m²K)",uw>0?uw:null,0,2.2);
    check("U element NTA 8800",f.u>0?f.u:null,0,2.2);
    check("U gemiddeld NTA 8800",f.average>0?f.average:null,0,1.65);
    for(const [key,title,rate] of [["vg","Verblijfsgebied",.9],["vr","Verblijfsruimte",.7]]){
      const size=f[key],known=valid(size)&&size>0;
      check(title+" · Ae m²",f[key+"Day"],key==="vr"?.5:known?size/10:null);
      check(title+" · dm³/s",f[key+"Vent"],known?Math.max(f.cooking?21:7,+(size*rate).toFixed(10)):null);
    }
  }else if(!f.replacement)check("Bbl · toepassingsgebied bepalen",null,null);
  return result;
}
