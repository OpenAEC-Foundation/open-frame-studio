import {designEvidence,evidenceSources} from "./jointEvidence.js";
export const glueSource="https://www.frencken1901.nl/wp-content/uploads/2020/05/frencken-nl-kozijnenlijm-0819-sls-verwerkingsvoorschrift.pdf";
export const glueTrial={tongue:26,tenonThick:13,bottomGap:.2};
export function glueStudy(m){
  if(m.c20===true){
    const minutes=m.glueTemp===20&&m.glueRH===65?20:m.glueTemp===25&&m.glueRH===80?15:null;
    const range=(x,a,b)=>Number.isFinite(x)?x>=a&&x<=b:null;
    return {source:evidenceSources.c20,minutes,release:false,checks:[
      ["Voegbreedte gemeten",range(m.actualGap,0,.3)],
      ["Open tijd",minutes==null?null:range(m.glueMinutes,0,minutes)],
      ["Perstijd",range(m.pressSeconds,0,5)],
      ["Persdruk",range(m.pressBar,10,20)],
      ["Enkelzijdig met extra ril op peneinden bij slis",m.glueBead===true||null],
      ["Actueel procesrapport C20",m.c20Doc?.trim?.()?true:null]
    ]};
  }
  const half=(m.tenonThick+m.fitGap)/2;
  const geometry=m.tongue>25&&m.tenonFace>25&&m.tenonThick>12&&m.tenonThick<20&&
    m.fitGap>=0&&m.fitGap<=.1&&m.firstZ+half<=m.rebateW&&m.secondZ-half>=m.rebateW;
  const minutes=m.glueTemp===20&&m.glueRH===65?20:m.glueTemp===25&&m.glueRH===80?12:null;
  const checks=[
    ["Maten en penpositie",geometry],
    ["Bodemruimte als vlakpassing",m.bottomGap>=0&&m.bottomGap<=.3],
    ["Open tijd",minutes==null||!Number.isFinite(m.glueMinutes)?null:m.glueMinutes>=0&&m.glueMinutes<=minutes],
    ["Druk aflaten",!Number.isFinite(m.glueSeconds)?null:m.glueSeconds>=0&&m.glueSeconds<=5],
    ["Tweezijdig verlijmd",m.glueBoth===true||null],
    ["Borging door beide pennen",m.gluePin===true||null],
    ["Procesrapport en toepassingsgebied",m.glueDoc?.trim?.()?true:null]
  ];
  return {source:glueSource,minutes,checks,release:false};
}
// Per tenon. V parallel to the face width. Q at the centroid subtracts
// both upper 45 degree chamfers. Uniform pressure and bond shear are
// averages, never used to infer fracture or adhesive resistance.
export function detailGeometry(m,section){
  if(!section||!(m.tongue>0))return null;
  const {tenonFace:w,tenonThick:t,cornerBevel:b,tongue:l}=m;
  const Q=t*w*w/8-b*b*(w/2-b/3);
  return {shearFactor:Q/(section.I/2*t),bondMax:2*l*(w-2*b),bearingMax:l*(t-2*b)};
}
export const detailHeader="Detailcode;Geval;Pen;V N;Effectieve breedte %;Splijtkracht N;Splijtweerstand N;Lijmkracht N;Lijmvlak mm2;Lijmsterkte d N/mm2;Druk N;Drukvlak mm2;Piekfactor lijm;Piekfactor druk;Rapport";
export function jointDetails(results,m,material,section,errors){
  const geometry=detailGeometry(m,section),template=[],index=new Map();
  for(const joint of results)for(const row of joint.rows){
    row.details=[1,2].map(pen=>{
      const key=[joint.id,row.load,pen].join(";");
      const d={pen,status:"open",release:false};
      template.push(key+";".repeat(12));
      index.set(key,{d,joint,load:row.load});
      return d;
    });
  }
  const {info:evidence,values:reports}=designEvidence(index,m,errors);
  const seen=new Set();
  for(const [i,line] of String(m.detailRows??"").split(/\r?\n/).entries()){
    if(!line.trim())continue;
    const cols=line.split(/[;\t]/).map(s=>s.trim());
    const item=index.get(cols.slice(0,3).join(";"));
    if(item&&cols.length===15&&cols.slice(3).every(s=>!s))continue;
    const values=cols.slice(3,14).map(v=>/^\d+(?:[.,]\d+)?$/.test(v)?Number(v.replace(",",".")):NaN);
    const report=reports.get(cols.slice(0,3).join(";"));
    if(evidence.active){
      if(!report||cols[6]&&values[3]!==report.R||cols[9]&&values[6]!==report.fg){
        errors.push("Detailregel "+(i+1)+" · geen passend rapport of strijdige rekenwaarde.");
        if(item){item.d.status="ongeldig";seen.add(item)}
        continue;
      }
      values[3]=report.R;values[6]=report.fg;
    }
    const [V,pct,F,R,G,A,fg,P,B,kg,kp]=values;
    if(!item?.joint.area||!geometry||seen.has(item)||cols.length!==15||!cols[14]||
      !values.every(Number.isFinite)||!(pct>0&&pct<=100&&R>0&&A>0&&A<=geometry.bondMax&&
      kg>=1&&kp>=1&&fg>0&&B>0&&B<=geometry.bearingMax&&V+F+G+P>0)){
      errors.push("Detailregel "+(i+1)+" · controleer pen, rapport, krachten en effectieve vlakken.");
      if(item){seen.add(item);item.d.status="ongeldig"}
      continue;
    }
    seen.add(item);
    const design=material?.cases[item.load];
    const shear=V*geometry.shearFactor*100/pct,pressure=P/B,bond=G/A;
    const peakPressure=pressure*kp,peakBond=bond*kg;
    const ratios={afschuiving:design?shear/design.fv:null,splijting:F/R,lijm:peakBond/fg,druk:design?peakPressure/design.fc90:null};
    const all=Object.values(ratios);
    const status=all.some(x=>x!=null&&!Number.isFinite(x))?"ongeldig":all.some(x=>x>1)?"overschrijding":
      all.includes(null)?"open":"bewijs beoordelen";
    Object.assign(item.d,{resistanceSource:report?.key??"handmatig",R,fg,shear,pressure,bond,peakPressure,peakBond,ratios,report:cols[14],status});
  }
  return {geometry,evidence,template:template.join("\n"),glue:m.glueStudy===true?glueStudy(m):null};
}
