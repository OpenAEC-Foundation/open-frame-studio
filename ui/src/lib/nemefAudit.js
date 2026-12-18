// Dimension chains from Nauta's labelled front and side views, in mm.
// Only pitch is dimensioned. Never infer the first hole from apparent symmetry.
const drawingBase="https://www.nauta.com/media/catalog/product/9/4/";
export const drawings={
  "4119":{url:drawingBase+"9411917501TEK.jpg?fit=bounds&height=650&optimize=low&width=890",
    height:122,depth:81.3,width:16,top:28.7,dm:50,spindle:72.2,pc:55,pitch:154,
    bolts:[[52.55,23.7,12.6,11.5],[108.9,24.2,10,20.5]]},
  "4139":{url:drawingBase+"9413917501TEK_2_2.jpg?fit=bounds&height=650&optimize=low&width=890",
    height:150,depth:81,width:17,top:44,dm:51,spindle:94.5,pc:72,pitch:213,
    bolts:[[75,24,12,11],[153,34,10,20]]}
};
export function drawingChecks(l){
  const d=drawings[l.model];
  if(!d)return [];
  const checks=[
    ["Kast vanaf kop",l.caseTop-l.plateTop,d.top],
    ["Kruk vanaf kop",l.spindle?l.spindle.y-l.plateTop:null,d.spindle],
    ["Cilinder vanaf kop",l.spindle?l.spindle.y-l.plateTop+l.spindle.pc:null,d.spindle+d.pc],
    ["Schroefafstand",l.screws?l.screws.lower-l.screws.upper:null,d.pitch]
  ];
  for(const [i,n] of ["Dag","Nacht"].entries()){
    for(const [j,key] of ["centre","height","width","throwMm"].entries())
      checks.push([n+" "+["hart","hoogte","breedte","uitsteek"][j],l.bolts?.[i]?.[key],d.bolts[i][j]]);
  }
  return checks;
}
// Independent catalogue references. All depths measured from the flush face.
const references={
  "4119":{plate:174,pc:55,pocket:[116.5,18,82],jigs:{40:"1266545-0",54:"1266635-4"},
    trade:"https://www.bouwmaat.nl/products/nemef-veiligheidscilinderslot-411917-doornmaat-50mm-skg2-262166"},
  "4139":{plate:238,pc:72,pocket:[150,19,79],jigs:{40:"1266550-0",54:"DD54"},
    trade:"https://www.jrs.nl/nl/1200379-nemef-veiligheidsslot-pc72mm-type-413917-50-din-links"}
};
export function nemefAudit(l){
  const ref=references[l.model];
  if(!ref||!Object.hasOwn(references,l.model))return null;
  const {plate,pc,trade}=ref;
  const checks=[],errors=[];
  function compare(name,actual,expected){
    const status=actual==null?"open":Math.abs(actual-expected)<.00001?"gelijk":"afwijking";
    checks.push({name,actual:actual??null,expected,status});
    if(status==="afwijking")errors.push(name+" "+actual+" mm wijkt af van "+expected+" mm.");
  }
  const drawing=l.drawing?drawings[l.model]:null;
  const [height,width,depth]=drawing&&l.model==="4119"?[122,18,83.3]:l.kit?[150,18,82]:ref.pocket;
  compare("Voorplaatlengte",l.length,plate);
  compare("Kasthoogte",l.height,height);
  compare("Freesbreedte",l.width,width);
  compare("Freesdiepte",l.depth,depth);
  compare("PC",l.spindle?.pc,pc);
  compare("Doorn",l.spindle?.dm,drawing?.dm??50);
  compare("Onderboring Ø",l.spindle?.lower,l.setA?18:12);
  if(drawing){
    for(const [name,value,expected] of drawingChecks(l))
      compare(name,value==null?null:+value.toFixed(5),expected);
    if(l.model==="4139"&&!l.kit)errors.push("81 mm kast past niet in 79 mm matrixgat.");
  }else compare("Nachtschoot",l.bolts?.[1]?.throwMm,20);
  const sku=ref.jigs[l.thickness];
  const hmb=l.template?.match(/(?:^|\D)(309501|309502|308279)(?!\d)/)?.[1];
  if(hmb==="309502")errors.push("HMB 309502 · DM60 in catalogus, hier DM50.");
  if(hmb==="308279")errors.push("HMB 308279 hoort bij /27, niet bij /17.");
  if(hmb==="309501"&&l.model!=="4119")errors.push("HMB 309501 hoort bij de 4119.");
  const jig=hmb?(errors.length?null:{sku:hmb,cutter:12,ring:17,offset:2.5,
    url:"https://www.hmb.nu/nl-nl/gereedschap/mallen/insteekslot/u-cassette-insteeksloten-kunststof-kunststof-nemef-4119-serie-309501"}):sku?{sku,thickness:l.thickness,cutter:18,ring:24,offset:3,
    url:"https://www.freesmal.nl/u-cassette-t-b-v-nemef-"+l.model+"-serie-stompe-deur-dd"+l.thickness}:null;
  const jigText=hmb?(jig?"HMB 309501 · ring 17 / frees 12 · correctie 2,5 mm · controleer deurdikte":"HMB "+hmb+" · combinatie niet bevestigd"):jig?"Referentie Freesmal.nl · stomp DD"+l.thickness+" · U-cassette "+sku+" · ring 24 / frees 18 · correctie 3 mm":
    "Blad "+l.thickness+" mm · geen bevestigde U-cassette voor deze dikte";
  const night=l.bolts?.[1]?.throwMm;
  const nightText="Nachtschoot "+(night??"onbekend")+" mm · handelsmaat 20 mm";
  const records=new Map((l.cad??[]).map(r=>[r.kind,r]));
  const body=records.get("case")?.values;
  const mm=x=>+x.toFixed(5);
  let depthText=l.model==="4139"?(l.kit?"Montageblad schrijft 82 mm voor. Controleer kast vanaf voorplaatvlak.":"Matrix B 77 + 2 = 79 mm. Een kast van 81 mm past hier niet."):"Meet kastdiepte vanaf het voorplaatvlak.";
  if(drawing)depthText="TEK · kast "+drawing.height+" × "+drawing.depth+" × "+drawing.width+" · controleer revisie en freesspeling";
  let margins=null;
  if(body){
    const [x,h,w,z]=body,start=l.caseTop-l.plateTop;
    margins=[x-start,start+l.height-x-h,(l.width-w)/2,l.depth-z].map(mm);
    depthText="STEP · kast achter plaat "+mm(z-4)+" + plaat 4 = "+z+" mm · kastgat "+l.depth+" · achterruimte "+margins[3]+" mm";
    if(margins[3]<=0)errors.push("Achterruimte "+margins[3]+" mm · controleer montageblad.");
    if(margins.slice(0,3).some(m=>m<0))errors.push("Kast buiten hoogte of breedte van het kastgat.");
    if(drawing&&(z!==drawing.depth||w!==drawing.width))errors.push("STEP en TEK verschillen in kastdiepte of dikte.");
    if(!drawing&&!l.kit&&z!==depth-2)errors.push("Kastdiepte wijkt af van productmatrix B "+(depth-2)+" mm.");
  }
  const sources=[["plate","Schroefharten"],["pilot","Voorboring"],["pc","Cilinderhart"],["bolts","Schootvolumes"],["outline","Schootcontour"],["case","Kast"]];
  const open=sources.map(([kind,name])=>name+(records.has(kind)?" (CAD)":" (geen CAD)"));
  if(drawing)open.push(l.model==="4119"?"TEK · 83,3 mm is een proefmaat op basis van B + 2. Nachtschoot 20,5 mm op tekening, handelsmaat 20.":"TEK · 51 mm vanaf voorplaat wijkt af van nominale doorn 50. Controleer het echte slot.");
  if(!l.order)open.push("Lot en productierevisie ontbreken");
  if(l.model==="4119"){
    open.push("Nauta noemt 122 × 81 × 16 mm. De matrix noemt 116,5 × 80 × 16 mm. Meet de geleverde kast.");
    if(!body&&!drawing)depthText="4119 · kasthoogte 116,5 mm volgens matrix, 122 mm bij Nauta. Meet de kast.";
  }
  if(body&&body[1]!==height)errors.push("Kasthoogte "+body[1]+" mm verschilt van "+height+" mm.");
  if(l.screws&&l.kit&&l.screws.depth>36)errors.push("Voorboring dieper dan de nominale inschroeflengte van 36 mm. Controleer het boorvoorschrift.");
  if(l.spindle&&l.spindle.tail>9+(l.setA?9:6))open.push("Tussenhout bij cilinder verwijderen");
  if(records.has("outline"))open.push("Constante doorsnede, schuine vlakken apart controleren");
  return {checks,errors,trade,jig,jigText,nightText,depthText,released:false,
    margins,source:(drawing?"TEK + ":"")+(l.revision||"Nemef productmatrix"),open};
}
