// Published workpiece envelopes only. Options and regripping require machine data.
const bos=(type,size,min,folder)=>({name:"WindowMaster "+type+" / "+size,family:"bos",
  url:"https://bosmachines.nl/media/2025/01/folder_WM"+type+"_"+folder+".pdf#page=2",
  length:[min,size],width:[35,240],height:[20,160]});
const cx=(type,page,height=100,length=2700,pair=null,rerun=4500)=>({
  name:"Conturex "+type,family:"nexus",length:[175,length],height:[25,height],width:[40,260],pair,rerun,
  url:"https://falkenberg.no/media/produkter/produktark/2015prospekt-conturex-powerline-gbr-grau.pdf#page="+page
});
export const models=[
  ...[3600,4500].map(l=>bos(20,l,280,"TopLine_FINAL")),
  ...[3600,4500].map(l=>bos(30,l,230,"V5")),
  bos(40,5400,280,"TopLine_FINAL"),cx("114",42),cx("124",43),cx("124 F",44),
  cx("125 Vario",45,150,3500,[480,1600],6000),cx("126 Vario",46,150,5400,[480,2600],6000),
  cx("226",47,100,5000,[175,2700],6000)
];
export function machineFit(item,input,model){
  const issues=[],nexus=model.family==="nexus";
  let stock=item.trialStock;
  if(nexus){
    const [length,height,width]=item.setup.size;
    if(![input.cxLength,input.cxWidth,input.cxHeight].every(v=>Number.isFinite(v)&&v>=0))
      issues.push("Bruto toeslagen ontbreken.");
    else stock={length:length+input.cxLength+(item.joinery?.ends[0]??0)+(item.joinery?.ends[1]??0),width:width+input.cxWidth,height:height+input.cxHeight};
  }
  if(!stock)issues.push("Brutomaten onbekend.");
  const length=nexus&&input.dual?model.pair:model.length;
  if(!length)issues.push("Geen bevestigde dubbele bezetting voor deze uitvoering.");
  if(stock){
    for(const [key,label,range] of [["length","Lengte",length],["width","Breedte",model.width],["height","Hoogte",model.height]]){
      const size=stock[key];
      if(range&&(!Number.isFinite(size)||size<range[0]||size>range[1]))
        issues.push(label+" "+size+" buiten "+range.join("–")+" mm."+(key==="length"&&nexus&&!input.dual&&size>range[1]&&size<=model.rerun?" Overpakcyclus afzonderlijk beoordelen.":""));
    }
    if(!Number.isFinite(input.travel)||stock.length>input.travel)issues.push("Controleer bruto lengte tegen ingestelde slag.");
  }
  if(nexus){
    if(!(input.toolMass>0&&input.toolMass<=12))issues.push("Controleer gereedschapsmassa (max. 12 kg).");
    if(!(input.toolDiameter>0&&input.toolDiameter<=(input.exchange?280:340)))issues.push("Controleer gereedschapsdiameter en wisselbaarheid.");
    if(!(input.toolLength>0&&input.toolLength<=290))issues.push("Controleer gereedschapslengte vanaf HSK (max. 290 mm).");
  }
  let grip=null;
  if(!nexus&&input.bosClamp===true){
    const {projectionA:a,projectionB:b,minGrip:min,extendGrip:ext}=input;
    if(!stock||![a,b,min,ext].every(v=>Number.isFinite(v)&&v>=0)||!min||ext<min)
      issues.push("Klemgegevens ontbreken of verlengmaat is te klein.");
    else{
      const available=+(stock.length-a-b).toFixed(5);
      grip={available,min,projection:[a,b]};
      if(available<min){
        grip.proposed=+(ext+a+b).toFixed(5);
        issues.push("Klembaar "+available+" mm · verlengvoorstel "+grip.proposed+" mm. Afkorten en heropspannen beoordelen.");
        if(grip.proposed>model.length[1]||grip.proposed>input.travel||grip.proposed>item.blank)
          issues.push("Verlengvoorstel buiten slag, voorraad of machinebereik.");
      }
    }
  }
  return {model:model.name,stock,grip,issues,release:false};
}

// The optional replacement map is used only for offline round-trip checks.
export function readFields(text,replace=null){
  if(typeof text!=="string"||text.length>2e6||!text.trim()||/[\0\uFFFD]/.test(text))
    throw Error("Kies een tekstbestand tot 2 MB in UTF-8.");
  const rows=[];
  const add=(path,value)=>{
    if(path.length>512||value.length>2048||rows.length>=12000)throw Error("Selecteer één kleiner referentieonderdeel.");
    rows.push({path,value:value.trim()});
    return replace?.get(path);
  };
  let preview;
  if(text.trimStart().startsWith("<")){
    if(/<!DOCTYPE|<!ENTITY/i.test(text))throw Error("XML met externe definities wordt niet ingelezen.");
    const doc=new DOMParser().parseFromString(text,"application/xml");
    if(doc.querySelector("parsererror"))throw Error("XML niet leesbaar.");
    let nodes=0;
    function walk(node,path,depth){
      if(++nodes>18000||depth>32)throw Error("XML te complex.");
      for(const attr of node.attributes){
        const next=add(path+"/@"+attr.name,attr.value);
        if(next!=null&&next!==attr.value.trim()){
          if(attr.name==="xmlns"||attr.name.startsWith("xmlns:"))throw Error("Namespace mag niet wijzigen.");
          attr.value=next;
        }
      }
      if(node.children.length&&Array.from(node.childNodes).some(n=>[3,4].includes(n.nodeType)&&n.nodeValue.trim()))
        throw Error("XML met gemengde inhoud is dubbelzinnig.");
      if(!node.children.length){
        const next=add(path,node.textContent);
        if(next!=null&&next!==node.textContent.trim())node.textContent=next;
      }
      const counts=new Map();
      for(const child of node.children){
        const index=(counts.get(child.tagName)??0)+1;
        counts.set(child.tagName,index);
        walk(child,path+"/"+child.tagName+"["+index+"]",depth+1);
      }
    }
    walk(doc.documentElement,"/"+doc.documentElement.tagName,0);
    if(replace)preview=new XMLSerializer().serializeToString(doc);
  }else{
    let section="";
    const seen=new Set();
    const lines=text.split(/(\r?\n)/);
    for(let i=0;i<lines.length;i+=2){
      const raw=lines[i];
      const line=raw.trim();
      if(!line||/^[;#]/.test(line))continue;
      if(/^\[[^\[\]]+\]$/.test(line)){section=line;continue}
      const eq=line.indexOf("=");
      if(eq<1||!section)throw Error("Verwacht XML of secties met sleutel=waarde.");
      const path=section+"/"+line.slice(0,eq).trim();
      if(seen.has(path))throw Error("Dubbelzinnige sleutel "+path);
      seen.add(path);
      const next=add(path,line.slice(eq+1));
      if(next!=null)lines[i]=raw.slice(0,raw.indexOf("=")+1)+next;
    }
    if(replace)preview=lines.join("");
  }
  if(!rows.length)throw Error("Geen velden gevonden.");
  return replace?preview:rows;
}
export function expectedFields(item,batch){
  const s=item.fit?.stock,fields=[
    ["Artikel",item.id],["Aantal",item.quantity],["Profiel",item.profile],["Versie",batch.version],
    ["Bruto lengte",s?.length],["Bruto breedte",s?.width],["Bruto hoogte",s?.height],
    ["Bewerkingen",item.setup.steps.length],["Ligging",item.setup.orientation],["Aanslag",item.setup.stop]];
  if(item.fit?.grip){
    const {available,projection}=item.fit.grip;
    fields.push(["Klembare maat",available],["Uitsteek begin",projection[0]],["Uitsteek einde",projection[1]]);
  }
  const ids=batch.interfaceRef;
  if(ids?.installation)fields.push(["Installatie",ids.installation]);
  if(ids?.setup)fields.push(["Bos opstelling",ids.setup]);
  if(item.mill?.motion){
    const sim=item.mill.motion;
    fields.push(["Gereedschapcode",ids?.tool],["Houdercode",ids?.holder],["Profielmacro",ids?.macro],
      ["Houderdiameter",sim.holderD],["Houderlengte",sim.holderL],["Uitsteek frees",sim.stickout],
      ["Snijlengte",item.mill.tool.reach],["Vrije hoogte",sim.approach]);
    // Only the CNC stages belong in the machine reference. The bench
    // operation is a separate work order, never a controller instruction.
    const changes=sim.changes.filter(c=>c.kind!=="werkbank");
    const prefix=item.nexus?"Nexus":"Bos";
    fields.push([prefix+" aantal wissels",changes.length]);
    changes.forEach((c,i)=>{
      const key=prefix+" wissel "+(i+1);
      fields.push([key+" uitgaand vlak",c.from.slice(-2)],[key+" inkomend vlak",c.to.slice(-2)],
        [key+" fase",c.to.slice(0,-2)],[key+" aanslag",item.setup.stop]);
      for(const [axis,k] of ["U","V","W"].entries()){
        fields.push([key+" parkeer "+k,c.retract[1][axis]],[key+" herstart "+k,c.resume[0][axis]]);
      }
    });
    if(!item.joinery.host)fields.push(["Penafschuining",sim.cornerBevel]);
    if(item.nexus){
      item.nexus.groups.forEach((g,i)=>{
        const targets=g.pathIndices.map(j=>item.mill.paths[j-1]);
        fields.push(["Nexus groep "+(i+1)+" lagen",targets.reduce((n,p)=>n+p.passes.length,0)]);
      });
    }
  }
  if(item.mill?.paths.length){
    fields.push(["Freesdiameter proef",item.mill.tool.diameter],["Aantal freesvlakken",item.mill.paths.length]);
    item.mill.clamps.forEach((c,i)=>{
      const k="Langsklem "+(i+1)+" ";
      fields.push([k+"vlak",c.face],[k+"U begin",c.u[0]],[k+"U einde",c.u[1]],[k+"V begin",c.v[0]],[k+"V einde",c.v[1]]);
    });
  }
  if(item.setup.contour){
    fields.push(["Langste eindmaat",item.setup.size[0]],["Hoek begin",item.angles[0]],["Hoek einde",item.angles[1]]);
    item.setup.contour.forEach(([u,v],i)=>fields.push(["Contour "+(i+1)+" U",u],["Contour "+(i+1)+" V",v]));
  }
  if(item.nexus){
    fields.push(["Vlakgroepen",item.nexus.groups.length]);
    item.nexus.groups.forEach((g,i)=>{
      if(g.pathIndices?.length)g.pathIndices.forEach((path,j)=>fields.push(["Groep "+(i+1)+" freesvlak "+(j+1),path]));
      if(g.phase)fields.push(["Groep "+(i+1)+" fase",g.phase]);
      fields.push(["Groep "+(i+1)+" vlak",g.face],["Groep "+(i+1)+" aantal",g.indices.length]);
      g.indices.forEach((step,j)=>fields.push(["Groep "+(i+1)+" stap "+(j+1),step]));
    });
  }
  if(item.allowance){
    const a=item.allowance;
    fields.push(["Pen begin",a.ends[0]],["Pen einde",a.ends[1]],["Koppen",a.headCount],
      ["Koptoeslag",a.head],["Glaslattoeslag",a.bead],["Netto hoogte incl. kop",a.netHeight],
      ["Lengte extra",a.extra],["Eerste toeslag",a.first],["Laatste toeslag",a.last]);
  }
  item.setup.zones?.forEach(([lo,hi],i)=>fields.push(["Klemzone "+(i+1)+" begin",lo],["Klemzone "+(i+1)+" einde",hi]));
  if(batch.direction)fields.push(["Schuifrichting",batch.direction]);
  for(const step of item.setup.steps){
    const key="#"+step.index+" "+step.kind+" ";
    fields.push([key+"type",step.kind]);
    if(step.corner)fields.push([key+"verbinding",step.corner]);
    if(step.phase)fields.push([key+"fase",step.phase]);
    if(step.wmc)for(const [axis,value] of Object.entries(step.wmc))fields.push([key+"Bos "+axis,value]);
    for(const k of ["openStart","openEnd"])if(typeof step[k]==="boolean")fields.push([key+k,Number(step[k])]);
    fields.push([key+"vlak",step.face],[key+"diepte",step.depth]);
    for(const k of ["diameter","width","length"])if(step[k]!=null)fields.push([key+k,step[k]]);
    (step.footprint??step.coords).forEach((point,i)=>point.forEach((n,j)=>fields.push([key+(i+1)+" UVW"[j+1],n])));
  }
  return fields;
}
export function compareFields(expected,rows,keys){
  const byPath=new Map(rows.map(r=>[r.path,r.value]));
  const used=new Set(),duplicates=new Set();
  for(const path of keys)if(path){
    if(used.has(path))duplicates.add(path);
    used.add(path);
  }
  return expected.map(([name,target],i)=>{
    const path=keys[i],value=byPath.get(path);
    let status="open";
    if(value!=null&&value!==""&&target!=null&&target!==""){
      const match=typeof target==="number"?/^-?\d+(?:[.,]\d+)?$/.test(value)&&Number(value.replace(",","."))===target:value===target;
      status=duplicates.has(path)?"dubbel":match?"gelijk":"afwijking";
    }
    return {name,target,path,value,status};
  });
}
