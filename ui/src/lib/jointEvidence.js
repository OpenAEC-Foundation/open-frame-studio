// Published test loads and means are deliberately separate from design values.
export const evidenceSources={
  bond:"https://df.tuzvo.sk/sites/default/files/06-01-21.pdf#page=5",
  split:"https://www.irbnet.de/daten/iconda/CIB_DC31347.pdf#page=3",
  c20:"https://www.frencken1901.nl/wp-content/uploads/2026/07/20942.26-nl-_verbindingstechnieken-in-houten-gevelelementen.pdf#page=2",
  certificate:"https://www.frencken1901.nl/wp-content/uploads/2015/10/frencken-20942-20-komo-verbindingstechniek-in-houten-gevelelementen-1.pdf#page=2"
};
export const referenceTests=[
  {test:"EN 205 · vuren · Rakoll 4330",mean:9.3,sd:.8,n:10,unit:"N/mm²",source:evidenceSources.bond},
  {test:"EN 205 · vuren · Kestopur 1030",mean:11.2,sd:1.6,n:10,unit:"N/mm²",source:evidenceSources.bond},
  {test:"MS4 · gelamineerd Douglas · bout Ø16 · rand 64 mm",mean:9.3,n:6,unit:"kN",source:evidenceSources.split}
];
const B=["Accoya","Iroko","Meranti, red","Merbau","Oregon pine","Sapeli mahonie","Vuren/Grenen"];
const C=["Afzelia doussié","LARIFT / Siberisch lariks","Kosipo","Moabi","Platowood Fraké","Sapupira","Seraya, white"];
export const species=[...B,...C].sort();
export function certificate(m){
  const grade=B.includes(m.species)?"B":C.includes(m.species)?"C":null;
  const exposure=m.exposure;
  const current=m.c20===true;
  return {grade,exposure,source:current?evidenceSources.c20:evidenceSources.certificate,version:current?"20942/26 · C20 SLS Hybrid":"20942/20 · 0819 SLS (historisch)",
    status:!grade||!["3.1","3.2","3.3"].includes(exposure)?"open":
      grade==="B"&&exposure==="3.3"?"buiten klasse":"bewijs beoordelen",release:false};
}

export const reportHeader="Detailcode;Geval;Pen;Houtsoort;Klasse;Partij;Lijm;Toepassing;Splijting Rd N;Lijm fd N/mm2;Splijtrapport en pagina;Lijmrapport en pagina;Ontwerpverklaring";
const fields=line=>line.split(/[;\t]/).map(s=>s.trim());
const number=s=>/^\d+(?:[.,]\d+)?$/.test(s)?Number(s.replace(",",".")):NaN;
export function designEvidence(index,m,errors){
  const product=m.glueStudy===true?(m.c20===true?"C20 SLS Hybrid":"0819 SLS"):m.adhesive;
  const basis=[m.species,m.woodGrade,m.woodLot,product,m.exposure].map(v=>String(v??"").trim());
  const template=Array.from(index.keys(),key=>[key,...basis,"","","","",""].join(";")).join("\n");
  const values=new Map(),seen=new Set();
  const active=m.useReports===true;
  const info={active,template,certificate:m.glueStudy===true?certificate(m):null,
    accepted:[],release:false};
  if(!active)return {info,values};
  if(!basis.every(v=>v&&!/[;\t\n\r]/.test(v))||!["C24","C30"].includes(basis[1])||
    !["3.1","3.2","3.3"].includes(basis[4])){
    errors.push("Vul houtsoort, klasse, partij, lijm en toepassing in.");
    return {info,values};
  }
  for(const [i,line] of String(m.testRows??"").split(/\r?\n/).entries()){
    if(!line.trim()||line.trim()===reportHeader)continue;
    const cols=fields(line),key=cols.slice(0,3).join(";");
    const R=number(cols[8]),fg=number(cols[9]);
    const match=cols.length===13&&basis.every((v,j)=>cols[j+3]===v)&&index.has(key);
    if(match&&cols.slice(8).every(s=>!s))continue;
    if(!match||seen.has(key)||!Number.isFinite(R+fg)||R<=0||fg<=0||cols.slice(10).some(v=>!v)){
      errors.push("Proefrapport regel "+(i+1)+" · dubbele regel, andere basis of onvolledige ontwerpwaarden.");
      values.delete(key);
    }else values.set(key,{key,R,fg,split:cols[10],bond:cols[11],design:cols[12],basis});
    seen.add(key);
  }
  info.accepted=[...values.values()];
  if(values.size!==index.size)errors.push("Ontwerpwaarden gekoppeld voor "+values.size+" van "+index.size+" pengevallen.");
  return {info,values};
}
