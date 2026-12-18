import {jointDetails} from "./jointDetail.js";
import {materialCheck,penSection,stressCheck} from "./penMaterial.js";
// Screening only. Project resistances apply to the complete joint, including
// the actual load eccentricity, adhesive, bearing, splitting and interaction.
export function jointCheck(mark,pairs,m){
  const material=materialCheck(m),section=penSection(m);
  const cases=["G","G+W","G-W"];
  const joints=new Map(),errors=[];
  for(const p of pairs){
    const key=p.corner.replace(/-\d+$/,"");
    if(!joints.has(key))joints.set(key,[]);
    joints.get(key).push(p);
  }
  const results=[],template=[];
  for(const [key,pens] of joints){
    const valid=pens.length===2&&pens.every(p=>p.valid&&p.profile?.fits&&p.pen===pens[0].pen&&p.hole===pens[0].hole);
    const area=valid?pens.reduce((s,p)=>s+p.profile.areaLeft,0):null;
    const gross=valid?pens.reduce((s,p)=>s+p.profile.areaLeft+p.profile.areaRemoved,0):null;
    const id=[mark,key,m.tongue,m.tenonFace,m.tenonThick,m.firstZ,m.secondZ,m.edge,m.cornerBevel,m.fitGap,m.bottomGap,m.rebateH,m.rebateW,m.millD].join("/");
    const rows=cases.map(load=>{
      template.push([id,load,"","","","",""].join(";"));
      return {load,status:"open"};
    });
    results.push({key,id,area,loss:valid?100*(1-area/gross):null,rows,release:false});
  }
  const seen=new Set();
  for(const [i,line] of String(m.strengthRows??"").split(/\r?\n/).entries()){
    if(!line.trim())continue;
    const parts=line.split(/[;\t]/).map(s=>s.trim());
    const [id,load]=parts,ref=parts[6];
    const joint=results.find(j=>j.id===id),row=joint?.rows.find(r=>r.load===load);
    if(row&&parts.length===7&&parts.slice(2).every(s=>!s))continue;
    const values=parts.slice(2,6).map((s,i)=>i===0&&/^-\d+(?:[.,]\d+)?$/.test(s)?Number(s.replace(",",".")):/^\d+(?:[.,]\d+)?$/.test(s)?Number(s.replace(",",".")):NaN);
    const [force,resistance,moment,capacity]=values;
    if(!row||!joint.area||seen.has(row)||parts.length!==7||!ref||!Number.isFinite(force+resistance+moment+capacity)||
      resistance<=0||capacity<=0||Math.abs(force)+moment<=0||!Number.isFinite(Math.abs(force)/resistance+moment/capacity)){
      errors.push("Controleer geometrie, geval, krachten en rapport op regel "+(i+1));
      if(row){seen.add(row);row.status="ongeldig";}
      continue;
    }
    seen.add(row);
    const ratio=Math.abs(force)/resistance+moment/capacity;
    if(m.axialCase===true&&material&&joint.area&&section&&Math.abs(section.area-joint.area)<.00001){
      row.timber=stressCheck(section,material.cases[load],force,moment);
    }
    Object.assign(row,{force,resistance,moment,capacity,ref,ratio,meanStress:force/joint.area,
      status:ratio>1||row.timber?.ratio>1?"overschrijding":"bewijs beoordelen"});
  }
  const detail=jointDetails(results,m,material,section,errors);
  return {detail,results,errors,section,material,template:template.join("\n"),release:false};
}
