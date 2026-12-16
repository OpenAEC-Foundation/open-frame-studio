import {profilePaths} from "./profilePaths.js";
import {jointCheck} from "./jointCheck.js";
import {woodTrial,pairedJoints} from "./woodTrial.js";
import {trialPart} from "./trialGeometry.js";
import {machineFit,models} from "./lineInterface.js";
import {lineSetup,nexusGroups,windowStock} from "./lineSetup.js";
// Neutral preparation for the machine integrator, not proprietary controller syntax.
export const lines=["Bos WindowMaster","WEINIG Conturex / Nexus","Biesse Winline","Saomad Woodpecker"];
export function linePlan(plan,input,hs){
  if(!lines.includes(input.line))return null;
  const bos=input.line===lines[0],nexus=input.line===lines[1];
  const holds=new Set(plan.warnings);
  const model=models.find(v=>v.name===input.variant&&v.family===(bos?"bos":"nexus"));
  if((bos||nexus)&&!model)holds.add("Kies de machine-uitvoering.");
  const direction=hs?.installed?(hs.installed.left?"L":"R"):null;
  if(!Number.isInteger(plan.count)||plan.count<1||plan.count>10000)holds.add("Controleer aantal.");
  if(typeof input.version!=="string"||!input.version.trim())holds.add("Besturing en protocolversie ontbreken.");
  if(!plan.cuts.length)holds.add("Geen onderdelen.");
  const byId=new Map(plan.parts.map(p=>[p.id,p]));
  const ids=new Set();
  const billets=plan.cuts.map(c=>{
    const moving=byId.get(c.pieceId);
    const p=trialPart(plan,c,hs,moving),qty=c.quantity*plan.count;
    if(ids.has(c.pieceId)||!Number.isSafeInteger(qty)||qty<1)holds.add("Dubbel stuknummer of ongeldig aantal · "+c.pieceId);
    ids.add(c.pieceId);
    if(!p)holds.add("Geen gevalideerde profieldoorsnede · "+c.pieceId);
    if(c.arc||c.archJoints?.length||c.mortises?.length)holds.add("Controleer toog of verbinding · "+c.pieceId);
    const item={id:c.pieceId,orderKey:[plan.frame,c.pieceId,direction],quantity:qty,profile:c.profileName,
      material:c.material,net:c.netLengthMm,blank:c.grossLengthMm,angles:[c.miterLeftDeg,c.miterRightDeg],
      role:p?.role, moving:moving&&p?{size:p.size,outline:p.outline,operations:p.ops}:null};
    if((bos||nexus)&&p){
      if(plan.section?.wood!==true||c.material==="Kunststof"){
        item.geometryOnly=true;
        holds.add(p.id+" · materiaal niet bevestigd voor houtlijn. Uitsluitend geometrie.");
      }
      if(c.grossLengthMm<Math.max(p.size[0],p.size[1]))holds.add(p.id+" · zaagstuk te kort.");
      if(!moving&&!item.geometryOnly&&input.profileTrial===true){
        const recipe=woodTrial(p,plan,input);
        if(recipe.issue)holds.add(p.id+" · "+recipe.issue);
        else{
          p.joinery=item.joinery=recipe;
          holds.add(p.id+" · proefprofiel en verbinding niet vrijgegeven. Langsbewerking apart opspannen.");
        }
      }
      if(!moving&&!item.joinery)holds.add(p.id+" · profielbewerkingen en verbindingen ontbreken.");
      if(p.mitre)holds.add(p.id+" · verstek, oplegvlak en bewerkingsvolgorde apart toetsen.");
      if(bos){
        const stock=windowStock(p,input);
        if(stock)Object.assign(item,stock);
        else holds.add("Bevestig overmaten en verbinding · "+p.id);
      }
      item.setup=lineSetup(p,input,holds);
      if(item.setup&&item.setup.steps.length!==p.ops.length+(item.joinery?.ops.length??0))holds.add(p.id+" · bewerkingen onvolledig.");
      if(item.setup&&bos&&["wmc","classic"].includes(input.sideMode)){
        for(const step of item.setup.steps){
          if(step.kind!=="pilot"||step.face!=="V−")continue;
          const [x,y,z]=step.coords[0];
          if(y!==0)continue;
          step.wmc={X:x,Y:input.sideMode==="wmc"?0:step.depth,Z:z,
            ...(input.sideMode==="wmc"?{D:step.depth}:{})};
          holds.add("Bos zijboring · bevestig C-as, bladhoogte en installatievariant.");
        }
      }
      if(item.joinery&&input.simulateMill===true){
        item.mill=profilePaths(item,input);
        for(const issue of item.mill.issues)holds.add(item.id+" · "+issue);
      }
      if(item.setup&&model){
        item.fit=machineFit(item,input,model);
        if(item.fit.stock){
          item.shortage=+Math.max(0,item.fit.stock.length-item.blank).toFixed(5);
          if(item.shortage)item.fit.issues.push("Zaagstuk "+item.shortage+" mm te kort voor proefmaat.");
        }
        for(const issue of item.fit.issues)holds.add(item.id+" · "+issue);
      }
      if(item.setup&&nexus)item.nexus=nexusGroups(item);
    }
    return item;
  });
  const pairs=pairedJoints(billets);
  const strength=jointCheck(plan.mark,pairs,input);
  if(strength.results.length&&(!input.axialCase||!strength.material?.cases.G))
    holds.add("Houtklasse, partijrapport, klimaat, factoren of axiale belastingsrichting onbevestigd.");
  for(const [name,ok] of strength.detail.glue?.checks??[])if(!ok)
    holds.add((input.c20?"C20 SLS Hybrid":"0819 SLS")+" · "+name+(ok===false?" wijkt af":" open"));
  if(strength.results.length){
    const ev=strength.detail.evidence;
    if(!ev.active)holds.add("Splijt- en lijmweerstanden niet aan projectrapporten gekoppeld.");
    if(ev.certificate)holds.add(ev.certificate.version+" · dubbele pen buitenkozijn · "+ev.certificate.status);
    if(ev.active)holds.add("Controleer originele rapporten, ontwerpwaarden en toepassingsgebied per verbinding.");
  }
  for(const error of strength.errors)holds.add(error);
  for(const joint of strength.results){
    const status=joint.rows.some(r=>r.ratio>1||r.timber?.ratio>1||r.details.some(d=>d.status==="overschrijding"))?"overschrijding":joint.rows.every(r=>r.status==="bewijs beoordelen"&&r.details.every(d=>d.status==="bewijs beoordelen"))?"bewijs beoordelen":"onvolledig";
    holds.add(joint.key+" · verbindingssterkte "+status);
  }
  for(const pair of pairs)if(!pair.valid)holds.add(pair.corner+" · geen passend pen-gatpaar.");
  if(input.simulateMill)for(const pair of pairs)if(!pair.profile?.fits)
    holds.add(pair.corner+" · passing na hoekbewerking ontbreekt of wijkt af.");
  for(const id of byId.keys())if(!ids.has(id))holds.add("Geen zaagstuk · "+id);
  if(nexus)holds.add("Nexus · controleer profielmacro’s, barcode, klemmen en spiegeling op de machine.");
  if(bos)holds.add("WindowMaster · controleer contramal, toesteek, zuignappen en uitsteek.");
  if(input.line===lines[2])holds.add("Winline · balk- en klemposities en BWW/DAT-werklijst ontbreken.");
  holds.add("Protocol, proefstuk, gereedschapsbibliotheek en opspanning niet gevalideerd.");
  return {format:"OFS-werkvoorbereiding-3",model,line:input.line,version:input.version,mark:plan.mark,units:"mm",
    interfaceRef:{installation:input.installation?.trim?.(),tool:input.millCode?.trim?.(),holder:input.holderCode?.trim?.(),
      setup:bos?input.bosLayout:undefined,sideMode:bos?input.sideMode:undefined,macro:input.profileMacro?.trim?.()},
    datum:plan.datum,direction,billets,pairs,strength,holds:[...holds],release:false};
}
