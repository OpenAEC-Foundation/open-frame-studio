// Swedish Wood, Design of timber structures 2 (2022), pp. 8 and 10.
// Strengths N/mm². No assignment of a grade by species or density.
export const woodSource="https://www.svenskttra.se/siteassets/5-publikationer/pdfer/sw-design-of-timber-structures-vol2-2022.pdf#page=10";
export const grades={
  C24:{bending:24,tension:14.5,compression:21,shear:4,compression90:2.5,densityK:350},
  C30:{bending:30,tension:19,compression:23,shear:4,compression90:2.7,densityK:380}
};
export const durationLabels=["blijvend","lang","middellang","kort","zeer kort"];
export function materialCheck(m){
  const grade=Object.hasOwn(grades,m.woodGrade)?grades[m.woodGrade]:null;
  if(!grade)return null;
  const {woodGrade,serviceClass,woodGamma,woodReport}=m;
  const result={woodGrade,grade,source:woodSource,serviceClass,woodGamma,woodReport,release:false,cases:{}};
  if(![1,2,3].includes(serviceClass)||!Number.isFinite(woodGamma)||woodGamma<1||
    !Number.isInteger(m.windDuration)||!durationLabels[m.windDuration]||!woodReport?.trim?.())return result;
  const factors=serviceClass===3?[.5,.55,.65,.7,.9]:[.6,.7,.8,.9,1.1];
  for(const key of ["G","G+W","G-W"]){
    const duration=key==="G"?0:m.windDuration;
    const kmod=factors[duration],scale=kmod/woodGamma;
    result.cases[key]={kmod,duration:durationLabels[duration],ft:grade.tension*scale,
      fv:grade.shear*scale,fc90:grade.compression90*scale,fc:grade.compression*scale,fm:grade.bending*scale};
  }
  return result;
}

// Two identical tenons. Moment around the axis parallel to thickness
// through the centre of both widths. Subtract four triangular chamfers.
export function penSection(m){
  const {tenonFace:w,tenonThick:t,cornerBevel:b}=m;
  if(![w,t,b].every(Number.isFinite)||b<0||2*b>=Math.min(w,t))return null;
  const area=2*(w*t-2*b*b);
  const I=2*(t*w**3/12-4*(b**4/36+b*b/2*(w/2-b/3)**2));
  return {area,I,W:I/(w/2)};
}
export function stressCheck(section,design,N,M){
  if(!section||!design||![N,M].every(Number.isFinite))return null;
  const axial=N/section.area,bending=Math.abs(M)/section.W;
  const ratio=Math.abs(axial)/(axial<0?design.fc:design.ft)+bending/design.fm;
  if(!Number.isFinite(ratio))return null;
  return {axial,bending,ratio,status:ratio>1?"overschrijding":"bewijs beoordelen",release:false};
}
