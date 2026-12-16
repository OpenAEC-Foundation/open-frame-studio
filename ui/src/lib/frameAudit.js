import {accessStep,housingChecks} from "./housing.js";
import {spanCheck} from "./spanCheck.js";
import {kvt} from "./kvtIndex.js";
const iplo="https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/";
const base=iplo+"nieuwbouw/rijksregels/";
const bbl=[
  ["Bbl 1","Gebruiksfunctie, peildatum, bouwfase en uitzonderingen","https://iplo.nl/thema/bouw/"],
  ["Bbl 2","Constructie, windbelasting en verankering",base],
  ["Bbl 3","Valgevaar en letselveilig glas",base],
  ["Bbl 4","Brand, rook en vluchtroute",base],
  ["Bbl 5","Bereikbaarheid en inbraakwerendheid",base],
  ["Bbl 6","Vocht, regen en waterdichtheid",base],
  ["Bbl 7","Geluidwering van de gevel",base],
  ["Bbl 8","Ventilatie, regelbaarheid, toevoer en spuien",base+"ventilatie/"],
  ["Bbl 9","Daglicht, belemmeringen en richting",base+"daglichttoetreding/"],
  ["Bbl 10","Energie, koudebruggen en luchtdichtheid",base+"energiezuinigheid/"],
  ["Bbl 11","Vrije doorgang en routes",base+"vrije-doorgang/"],
  ["Bbl 12","Drempels en hoogteverschillen","https://iplo.nl/thema/toegankelijkheid-personen/toegankelijkheid-bouwwerken-mensen-handicap/"],
  ["Bbl 13","Verbouw en rechtens verkregen niveau",iplo+"verbouw/energiezuinigheid/"]
];
export function evidence(wood,f){
  return [...(wood?kvt:[]),...bbl].map(([key,title,url])=>{
    const ref=String(f["ref"+key]??"").trim(),choice=f["choice"+key];
    return {key,title,url,ref,status:choice==="afwijking"?choice:ref&&["beoordeeld","n.v.t."].includes(choice)?choice:"open"};
  });
}
export const measured=[["actualW","Breedte gemeten"],["actualH","Hoogte gemeten"],["twist","Scheluwte kozijn"],
  ["profileDelta","Profielafwijking absoluut"],["jointDelta","Sprong verbinding"],["piece","Lengte onderdeel"],["bow","Vervorming onderdeel"]];
export const fasteners=[["bead","Glaslatdikte"],["dia","Diameter"],["length","Lengte bevestiger"],["edgeA","Eindafstand links"],["edgeB","Eindafstand rechts"],["pitch","Grootste h.o.h."]];
export const air=[["rebate","Sponninglengte"],["amount","Aantal openingen"],["first","Eerste uit hoek"],["last","Laatste uit hoek"]];
export const passage=[["clearW","Vrije breedte"],["clearH","Vrije hoogte"],["stepIn","Drempel binnen"],["stepOut","Drempel buiten"]];
const pos=n=>Number.isFinite(n)&&n>0;
const round=n=>+n.toFixed(6);
// Paste decimal-comma or decimal-point columns from the project calculation.
// Never use a partial sum if an opening cannot be parsed.
export function aggregate(text,thermal=false){
  if(typeof text!=="string"||!text.trim())return null;
  let sum=0,total=0,max=0;
  for(const row of text.trim().split(/\r?\n/)){
    const fields=row.trim().split(/[;\t]/).map(s=>s.trim());
    if(fields.length!==3||fields.some(s=>!/^\d+(?:[.,]\d+)?$/.test(s)))return null;
    const [a,b,c]=fields.map(s=>Number(s.replace(",",".")));
    if(!pos(a)||(thermal?(!Number.isSafeInteger(a)||!pos(b)||!pos(c)):(b>1||c>1)))return null;
    total+=a*b;
    sum+=a*b*c;
    max=Math.max(max,c);
  }
  if(!Number.isFinite(total+sum)||thermal&&!total)return null;
  return {value:thermal?sum/total:sum,max};
}
// Each line describes one connected residential area: floor area and cooking flag.
export function centralDemand(text){
  if(typeof text!=="string"||!text.trim())return null;
  let sum=0,peak=0;
  for(const line of text.trim().split(/\r?\n/)){
    const row=line.trim().match(/^(\d+(?:[.,]\d+)?)\s*[;\t]\s*([01])$/);
    if(!row)return null;
    const floor=Number(row[1].replace(",","."));
    if(!pos(floor))return null;
    const need=Math.max(row[2]==="1"?21:7,floor*.9);
    sum+=need;peak=Math.max(peak,need);
  }
  return Number.isFinite(sum)?{sum,peak,required:Math.max(peak,.7*sum)}:null;
}
export function frameAudit(wood,f,plan,pane){
  const checks=[];
  function check(name,value,min,max=Infinity){
    const unknown=!Number.isFinite(value)||!Number.isFinite(min)||!(Number.isFinite(max)||max===Infinity);
    checks.push({name,value:Number.isFinite(value)?round(value):null,
      limit:!Number.isFinite(min)||!(Number.isFinite(max)||max===Infinity)?"—":min===max?"= "+round(min):max===Infinity?"≥ "+round(min):min===0?"≤ "+round(max):round(min)+" – "+round(max),
      status:unknown?"open":value+1e-9<min||value>max+1e-9?"afwijking":"binnen grens"});
  }
  if(wood){
    const [w,h]=plan.outer;
    check("KVT 30.4 · richtlijn breedte",pos(w)?w:null,0,5000);
    check("KVT 30.4 · richtlijn hoogte",pos(h)?h:null,0,3500);
    if(!plan.shape?.shapeType||plan.shape.shapeType==="rectangular")
      check("KVT 30.4 · richtlijn m²",pos(w)&&pos(h)?w*h/1e6:null,0,15);
    else check("KVT 30.4 · werkelijke vorm m²",pos(f.areaShape)?f.areaShape:null,0,15);
    if(f.span){
      const span=spanCheck(f);
      check("KVT 30.5 · "+(span.table??"overspanning"),pos(f.spanLength)?f.spanLength:null,0,span.published??null);
      if(span.note){
        check("OFS-ontwerpgrens · "+span.table,pos(f.spanLength)?f.spanLength:null,0,span.limit);
        if(span.issue)checks.at(-1).status="beoordelen";
      }
    }
    if(f.setting){
      check("KVT 12.9.2 · stelbloklengte",f.setL,50);
      check("Stelblokbreedte",f.setW,pos(pane?.thicknessMm)?pane.thicknessMm+2:null);
      const gap=pos(f.setGap)?f.setGap:null;
      check("Stelblokdikte",f.setT,gap,gap);
      const shore=f.setMaterial==="rubber"?80:f.setMaterial==="kunststof"?90:null;
      check("Stelblok Shore A",f.setShore,shore?shore-5:null,shore?shore+5:null);
    }
    if(f.side==="buiten"&&f.noseBlock){
      check("KVT 12.9.1 · neuslatblok Shore A",f.noseShore,80,100);
      check("Neuslatblokdikte",f.noseBlockT,5,5);
      if(f.noseBlock==="schijf")check("Schijfdiameter",f.noseBlockD,25);
      else{
        check("Neuslatbloklengte",f.noseBlockL,50,50);
        check("Neuslatblokbreedte",f.noseBlockW,25);
      }
    }
    for(const [name,n,v] of [["breedte",w,f.actualW],["hoogte",h,f.actualH]]){
      const margin=1+n/2000;
      check("KVT 63.5 · "+name,v,n-margin,n+margin);
    }
    check("KVT 63.4 · scheluwte",f.twist,0,Math.min(w,h)*.005);
    check("KVT 63.3 · profiel bij voorgeschreven houtvocht",f.profileDelta,0,.2);
    check("KVT 63.3 · verbinding",f.jointDelta,0,.2);
    check("KVT 63.3 · vervorming",f.bow,0,pos(f.piece)?f.piece/1000:null);
    const diff=(a,b)=>pos(a)&&pos(b)?Math.abs(a-b):null;
    if(!plan.shape?.shapeType||plan.shape.shapeType==="rectangular")
      check("KVT 63.5 · verschil diagonalen",diff(f.d1,f.d2),0,1+Math.hypot(w,h)/2000);
    if(f.leaf){
      check("KVT 63.4 · scheluwte vleugel",f.leafTwist,0,pos(f.lw)&&pos(f.lh)?Math.min(3,.005*Math.min(f.lw,f.lh)):null);
      check("KVT 63.5 · diagonalen vleugel",diff(f.ld1,f.ld2),0,2);
    }
    if(f.detail){
      const target=(title,value,n)=>check(title,value,pos(n)?n:null,pos(n)?n:null);
      target("KVT 12.3 · horizontale glaslat",f.hBead,f.rebateWidth-1);
      check("Glaslat aan glaszijde",f.beadH,pos(f.height)?Math.max(17,f.height):null);
      if(f.side==="binnen")target("Verticale glaslat binnen",f.vBead,pos(f.bead)?f.rebateHeight-2*f.bead-1:null);
      if(f.side==="buiten"){
        target("Neuslat",f.noseLength,f.rebateWidth-1);
        target("Ruimte tot neuslat",f.noseGap,4);
        check("Neuslat vrij boven",f.airGap,5);
        check("Neuslat vrij voor",f.projection,5);
        const nail=f.noseFix==="nagel";
        if(nail||f.noseFix==="bolkopschroef"){
          check("KVT 12.5.2 · diameter",f.noseDia,nail?1.8:4);
          const grip=[f.noseFast,f.airGap,f.noseT].every(pos)?f.noseFast-f.airGap-f.noseT:null;
          check("Hechting door neuslat",grip,nail?21:20);
          check("Neuslat eindafstand A",f.noseA,50,50);
          check("Neuslat eindafstand B",f.noseB,50,50);
          check("Neuslat h.o.h.",pos(f.nosePitch)?f.nosePitch:null,0,nail?150:300);
        }else check("Neuslatbevestiging",null,null);
      }
      const area=pane?.areaM2;
      const required=!pos(area)||area>=5?null:area<2?50:area<3.25?75:100;
      check("KVT 12.9.3 · bloklengte",f.blockLength,required);
      check("Blokbreedte",f.blockWidth,pos(pane?.thicknessMm)?pane.thicknessMm+2:null);
      const gap=pos(f.blockGap)?f.blockGap:null;
      check("Blokdikte bij lokale speling",f.blockThickness,gap,gap);
      const shore=f.blockMaterial==="rubber"?80:f.blockMaterial==="kunststof"?90:null;
      check("Hardheid Shore A",f.shore,shore?shore-5:null,shore?shore+5:null);
      const force=pos(f.reaction)&&pos(f.contact)?f.reaction/f.contact:null;
      check("Druk hout N/mm²",force,0,34);
      const edge=f.edge==="onder"?pane?.widthMm:f.edge==="zijkant"?pane?.heightMm:null;
      const low=pos(f.blockLength)?Math.max(50,f.blockLength):null;
      for(const end of ["A","B"])check("KVT 12.9.4 · steunblok "+end,f["block"+end],low,pos(edge)?edge/4:null);
    }
    if(f.bay){
      for(const [k,n] of [["W","breedte"],["H","hoogte"]]){
        const v=f["bay"+k],delta=1+v/2000;
        check("KVT 63.5 · dagmaat "+n,f["measured"+k],pos(v)?v-delta:null,pos(v)?v+delta:null);
      }
    }
    if(["nagel","schroef"].includes(f.fix)){
      const nail=f.fix==="nagel";
      check("KVT 12.5.1 · diameter",f.dia,nail?1.8:3.5);
      check("Hechting in hout",pos(f.length)&&pos(f.bead)?f.length-f.bead:null,nail?21:15);
      check("Eindafstand A",f.edgeA,50,50);
      check("Eindafstand B",f.edgeB,50,50);
      check("H.o.h. glaslat",pos(f.pitch)?f.pitch:null,0,nail?150:200);
    }
    if(f.side==="binnen"&&f.air){
      const roundHole=f.air==="gat";
      check("KVT 12.4 · aantal",Number.isInteger(f.amount)?f.amount:null,2);
      check("Hoekafstand A",f.first,50,100);
      check("Hoekafstand B",f.last,50,100);
      check(roundHole?"Diameter":"Sleufbreedte",f.airW,roundHole?8:6);
      if(roundHole)check("H.o.h. gaten (ontwerpgrens)",pos(f.spacing)?f.spacing:null,0,180);
      else check("Sleuflengte",f.airL,25);
      const net=roundHole?Math.PI*(f.airW/2)**2:f.airW*f.airL;
      const area=Number.isInteger(f.amount)&&pos(f.airW)&&(roundHole||pos(f.airL))?net*f.amount:null;
      check("Vrije doorsnede mm²",area,pos(f.rebate) ? 0.3*f.rebate : null);
      if(f.amount>=2&&pos(f.rebate)&&pos(f.first)&&pos(f.last)){
        const avg=(f.rebate-f.first-f.last)/(f.amount-1);
        check("Gemiddelde steek t.o.v. opening",avg,roundHole?f.airW:f.airL,roundHole?f.spacing:Infinity);
      }
    }
  }
  if(f.housing){
    housingChecks(f,checks,check,wood);
    if(f.central){
      const demand=centralDemand(f.areas);
      check("Bbl 4.122 · centrale capaciteit dm³/s",f.centralFlow,demand?.required??null);
    }
    if(f.supply){
      const need=pos(f.vg)?Math.max(f.cooking?21:7,.9*f.vg):null;
      check("Bbl 4.127 · rechtstreeks buiten dm³/s",f.fresh,need==null?null:need*(f.transfer===true ? .5 : 1));
      check("Bbl 4.123 · luchtsnelheid m/s",f.velocity,0,.2);
      check("Bbl 4.126 · verdunningsfactor",f.dilution,0,.01);
      if(f.facade){
        check("Aanvoer tot grens mm",f.inDistance,2000);
        check("Afvoer tot grens mm",f.outDistance,2000);
      }
      if(f.cooking)check("Bbl 4.128 · kookafvoer direct dm³/s",f.exhaust,21);
      if(f.supply==="standen"||f.supply==="traploos"||f.supply==="mechanisch"){
        check("Bbl 4.124 · laagste stand dm³/s",f.low,0,need==null?null:.1*need);
        check("Hoogste stand dm³/s",f.high,need);
        if(f.supply==="mechanisch"){
          check("Bbl 4.124 · dichtstand aanwezig",f.shut==="ja"?1:f.shut==="nee"?0:null,1,1);
          check("Bbl 4.124 · extra regelstand dm³/s",f.middleM,need==null?null:.1*need,need);
          const distinct=[f.low,f.high,f.middleM].every(Number.isFinite)?Number(f.low<f.middleM&&f.middleM<f.high):null;
          check("Extra stand tussen laagste en hoogste",distinct,1,1);
        }
        if(f.supply==="standen"){
          for(const [name,v] of [["A",f.middleA],["B",f.middleB]])check("Instelstand "+name+" dm³/s",v,Math.max(0,f.low),need==null?null:.3*need);
          const range=Number.isFinite(f.middleA)&&Number.isFinite(f.middleB)?Math.abs(f.middleB-f.middleA):null;
          check("Onderling verschil dm³/s",range,need==null?null:.1*need);
        }
      }
    }
    if(f.calcU)check("Bbl 4.153 · hoogste element U",aggregate(f.thermalRows,true)?.max,0,2.2);
    check("Bbl 4.131 · spui gebied dm³/s",f.spuiG,pos(f.vg)?6*f.vg:null);
    check("Bbl 4.131 · spui ruimte dm³/s",f.spuiR,pos(f.vr)?3*f.vr:null);
    check("Bbl 4.132 · afstand spuivoorziening mm",f.boundary,2000);
    check("Bbl 4.154 · luchtvolumestroom m³/s",f.leak,0,.2);
    check("Bbl 4.102 · gevel gebied dB",f.soundG,20);
    if(f.noise){
      const elevated=["nietgevoelig","maatregelen"].includes(f.specialFacade);
      const joint=pos(f.jointNoise)?f.jointNoise+(elevated?3:0)-33:null;
      const other=f.separate&&pos(f.activity)?f.activity-35:null;
      check((elevated?"Bbl 4.103b (+3 dB)":"Bbl 4.103")+" · gezamenlijk gebied dB",f.soundG,joint);
      check("Gezamenlijk ruimte dB",f.soundR,joint==null?null:joint-2);
      if(f.separate){
        check("Activiteit gebied dB(A)",f.activityG,other);
        check("Activiteit ruimte dB(A)",f.activityR,other==null?null:other-2);
      }
    }
    if(["vloer","raam"].includes(f.barrier)&&Number.isFinite(f.drop)&&f.drop>1000){
      check("Bbl 4.21 · vaste afscheiding",f.guard,f.barrier==="raam"?850:f.drop>13000?1200:1000);
      check("Bbl 4.22 · opening onderste 700",f.opening,0,100);
      check("Bbl 4.22 · grootste doorlaat boven 700 mm",f.upperOpening,0,200);
      check("Afstand vloerrand",f.edgeGap,0,50);
      check("Onderbreking bovenregel",f.breakWidth,0,100);
      check("Bbl 4.23 · opstappen tussen 200 en 700",f.steps,0,0);
    }else if(!["vloer","raam"].includes(f.barrier))check("Bbl 4.20 · vloerrand beoordelen",null,null);
    else if(!Number.isFinite(f.drop)||f.drop<0)check("Hoogteverschil onbekend",null,null);
    else checks.push({name:"Bbl 4.20 · hoogteverschil mm",value:f.drop,limit:"≤ 1000",status:"n.v.t."});
  }
  if(f.housing&&f.access){
    check("Bbl · doorgang breedte",f.clearW,850);
    check("Bbl · doorgang hoogte",f.clearH,2300);
    if(f.access!=="route"){
      accessStep(f,"stepIn","binnen",check,checks);
      accessStep(f,"stepOut","buiten",check,checks);
      if(f.access==="hoofd")check("Hoofdtoegang tot terrein of verkeersroute",f.terrain,0,1000);
    }
  }
  if(!f.housing&&f.replacement){
    check("Bbl 5.20 · vervanging U",pos(f.u)?f.u:null,0,2.2);
    check("Beter rechtens verkregen niveau",pos(f.u)?f.u:null,0,pos(f.legalU)?Math.min(2.2,f.legalU):null);
  }
  return checks;
}
