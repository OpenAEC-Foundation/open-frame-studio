import {linkCurrent} from "./scheduleLinks.js";
import { countLeaves } from "./layout.js";
import { handleMcpRequest } from "../../../packaging/mcp/protocol.mjs";
import { frameToolDefinitions, FrameToolError, runFrameTool } from "./frameTools.js";

import {measures,contourIssues,section,collisions,mm} from "./contourDesk.js";
const id = { type: "string", minLength: 1, maxLength: 80 };
const audit={name:"frame_projectcontrole",description:"Controleer alle merken op contouren, duplicaten, draairichting, plaatsing en open werk. Geef suggesties zonder wijzigingen.",inputSchema:{type:"object",additionalProperties:false,properties:{}}};
const inspect = {
  name:"frame_controle",
  description:"Lees contouren, netto glasoppervlak, controlepunten en doorsnede in mm vanaf links of boven. Geen productievrijgave.",
  inputSchema:{type:"object",additionalProperties:false,required:["id"],properties:{id,
    axis:{type:"string",enum:["x","y"]},offsetMm:{type:"number",minimum:0}}}
};
const placements = {
  name: "frame_plaatsingen",
  description: "IFC-exemplaren van een merk op kozijn-ID of selectie. Maten in mm, rotatie in graden.",
  inputSchema: { type: "object", properties: { id, offset: {type:"integer", minimum:0} }, additionalProperties:false }
};
const show = {
  name: "frame_toon",
  description: "Toon een bestaand kozijn in de 2D-editor of 3D-viewer. Wijzigt de selectie.",
  inputSchema: { type:"object", required:["id"], properties:{ id, view:{type:"string",enum:["2d","3d"]} }, additionalProperties:false }
};

const dimension={type:"integer",minimum:200,maximum:12000};
const color={type:"string",minLength:1,maxLength:50};
const fields={
  mark:{type:"string",minLength:1,maxLength:60},name:{type:"string",minLength:1,maxLength:120},
  widthMm:dimension,heightMm:dimension,interior:{type:"boolean"},colorInside:color,colorOutside:color,
  cells:{type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["index","panelType"],properties:{
    index:{type:"integer",minimum:0,description:"Rastervak, vanaf nul."},
    panelType:{type:"string",enum:["fixed_glass","turn_tilt","turn","tilt","sliding","door","panel","ventilation","top_hung","bottom_hung","lift_slide","pivot","sash_window"]},
    openingDirection:{type:"string",enum:["left","right","inward","outward"]}
  }}}
};
const create={
  name:"frame_aanmaken",description:"Maak een nieuw kozijn in het geopende project. Geef een uniek merk en hele mm. Zonder plaatsing staat het op de oorsprong.",
  inputSchema:{type:"object",additionalProperties:false,required:["mark","widthMm","heightMm"],properties:{
    ...fields,template:{type:"string",enum:["fixed_glass","single_turn_tilt","double_turn_tilt","front_door","sliding_door","klapraam","hefschuif","pivot","stolp"]},
    placement:{type:"object",required:["xMm","yMm","zMm","orientationDegrees"],additionalProperties:false,properties:{
      xMm:{type:"number"},yMm:{type:"number"},zMm:{type:"number"},orientationDegrees:{type:"number",minimum:-360,maximum:360}
    }}
  }}
};
const update={
  name:"frame_wijzigen",description:"Wijzig alleen opgegeven eigenschappen van een bestaand merk. Gebruik applyToAll uitsluitend als alle exemplaren van het merk moeten veranderen.",
  inputSchema:{type:"object",additionalProperties:false,required:["id"],properties:{id,...fields,applyToAll:{type:"boolean"}}}
};
const exportIfc={
  name:"frame_export_ifc",description:"Maak een nieuw IFC-onderdelenmodel in Downloads/Open Frame Studio. Zonder ids wordt het hele kozijnproject geëxporteerd. Een merk omvat alle exemplaren.",
  inputSchema:{type:"object",additionalProperties:false,properties:{ids:{type:"array",items:id,uniqueItems:true,minItems:1}}}
};

function occurrences(k) { return k.studio?.ifcInstances?.length || 1; }
const progress={name:"frame_orderverloop",description:"Lees per merk aantallen, gekoppelde PDF-bladen, productievoortgang, herstel en oplevering. Geen machinevrijgave.",inputSchema:{type:"object",properties:{id:{type:"string"}},additionalProperties:false}};
function definitions(ctx) {
  return [...frameToolDefinitions(), progress, placements, ...(ctx.previewParts?[inspect,audit]:[]), ...(ctx.show ? [show] : []), ...(ctx.write ? [create,update] : []), ...(ctx.exportIfc ? [exportIfc] : [])];
}

async function run(name,args={},ctx) {
  if (!args || typeof args !== "object" || Array.isArray(args)) throw new FrameToolError("ongeldige_argumenten");
  const frames = ctx.project?.kozijnen;
  if (!frames) throw new FrameToolError("geen_project");
  if(name===create.name || name===update.name || name===exportIfc.name){
    const action=name===exportIfc.name?ctx.exportIfc:ctx.write;
    if(!action)throw new FrameToolError("geen_toestemming");
    return action(name,args);
  }
  const find = id => frames.find(k=>k.id===id);
  if(name===progress.name){
    if(Object.keys(args).some(key=>key!=="id")||args.id!==undefined&&!find(args.id))throw new FrameToolError("ongeldige_argumenten");
    const cfg=ctx.project.workshop?.operations??{};
    return (args.id?[find(args.id)]:frames).map(k=>{
      const ids=k.studio?.ifcInstances?.length?k.studio.ifcInstances.map(i=>i.guid):[k.id];
      const saved=cfg.sheetLinks?.[k.id],sheet=saved&&linkCurrent(saved,k)?saved:null;
      const pages=[...new Set(sheet?.sources?.map(s=>s.page)??(sheet?[sheet.page]:[]))];
      return {id:k.id,merk:k.mark,aantal:ids.length,blad:pages.length===1?pages[0]:null,bladen:pages,bladVerouderd:!!saved&&!sheet,
       uitScan:!!k.studio?.scanReview,laatsteScancontrole:cfg.scanChecks?.[k.id]?.time??null,openPunten:[...cfg.repairs??[],...cfg.punch??[]].filter(r=>r.id===k.id&&!r.closed).length,
       posities:ids.map(key=>({key,bronblad:sheet?.sources?.find(s=>s.guids.includes(key))?.page??sheet?.page??null,transport:cfg.stages?.[key]?.time??null,ontvangst:cfg.handover?.[key]?.time??null,
        geregistreerdeBewerkingen:Object.entries(cfg.tracking??{}).filter(([code])=>code.startsWith(key+"/")).reduce((n,[,log])=>n+log.length,0)})),productionReleased:false}
    })
  }
  if(name===audit.name&&ctx.previewParts){
    if(Object.keys(args).length)throw new FrameToolError("ongeldige_argumenten");
    const result=[],marks=new Set();
    for(const k of frames){
     const key=k.mark.trim().toLowerCase(),issues=[];
     if(!key||marks.has(key))issues.push("Geef dit kozijn een uniek merk");
     marks.add(key);
     try{issues.push(...contourIssues(k,await ctx.previewParts(k)))}catch{issues.push("Herstel de contour of vakindeling")}
     const cfg=ctx.project.workshop?.operations,advice=[];
     if(issues.length)advice.push("Los merk- of geometriefouten op voordat je tekeningen afgeeft");
     for(const [j,c] of (k.cells??[]).entries()){
       if(["door","turn","turn_tilt"].includes(c.panelType)&&(!["left","right"].includes(k.studio?.cells?.[j]?.hinge)||!["inward","outward"].includes(c.openingDirection)))advice.push("Vak "+(j+1)+" · bepaal scharnierkant en richting voor de zwaaiproef");
     }
     const positions=k.studio?.ifcInstances??[];
     if(positions.some(p=>!cfg?.fits?.[p.guid]?.gaps))advice.push("Meet de IFC-sparingen voor je de montagevoeg beoordeelt");
     if([...(cfg?.repairs??[]),...(cfg?.punch??[])].some(r=>r.id===k.id&&!r.closed))advice.push("Sluit open herstelwerk na inspectie voor hernieuwde vrijgave");
     if(!cfg?.release?.[k.id]?.length)advice.push("Leg de eerste vrijgave na controle vast");
     result.push({id:k.id,mark:k.mark,issues:issues.slice(0,30),priority:issues.length?"hoog":advice.length?"controleren":"geen signaal",advice,suggestion:advice[0]??null})
    }
    return result;
  }
  if(name===inspect.name){
    const k=find(args.id);
    const vertical=(args.axis??"x")==="x";
    const max=vertical?k?.frame.outerWidth:k?.frame.outerHeight;
    const pos=args.offsetMm===undefined?max/2:args.offsetMm;
    if(!k||typeof args.id!=="string"||![undefined,"x","y"].includes(args.axis)||
       !Number.isFinite(pos)||pos<0||pos>max||Object.keys(args).some(key=>!Object.hasOwn(inspect.inputSchema.properties,key)))
      throw new FrameToolError("ongeldige_argumenten");
    const parts=await ctx.previewParts(k);
    const runs=section(parts,vertical,pos);
    const glass=parts.filter(p=>p.role==="Glazing").reduce((n,p)=>n+measures(p).area,0);
    return {mark:k.mark,amount:occurrences(k),glassM2:mm(glass),totalGlassM2:mm(glass*occurrences(k)),
      axis:vertical?"x":"y",offsetMm:pos,parts:parts.length,issues:contourIssues(k,parts).slice(0,30),
      overlaps:collisions(runs).slice(0,30),section:runs.slice(0,60),omitted:Math.max(0,runs.length-60),
      productionReleased:false};
  }
  if (name===placements.name || name===show.name) {
    const schema = name===show.name ? show : placements;
    if (Object.keys(args).some(key=>!Object.hasOwn(schema.inputSchema.properties,key)))
      throw new FrameToolError("ongeldige_argumenten");
    const detail = runFrameTool("frame_kozijn", args.id===undefined?{}:{id:args.id}, ctx);
    const k = find(detail.id);
    if (name===show.name) {
      if (!ctx.show || !args.id || ![undefined,"2d","3d"].includes(args.view))
        throw new FrameToolError("ongeldige_argumenten");
      const view=args.view ?? "2d";
      await ctx.show(k.id,view);
      return {id:k.id,mark:k.mark,view};
    }
    const offset=args.offset===undefined?0:args.offset;
    if(!Number.isSafeInteger(offset)||offset<0) throw new FrameToolError("ongeldige_argumenten");
    const items=k.studio?.ifcInstances || [];
    return {id:k.id,mark:k.mark,total:items.length,offset,items:items.slice(offset,offset+50).map(i=>({
      guid:i.guid,tag:String(i.tag||"").slice(0,80),level:String(i.level||"").slice(0,80),
      xMm:i.placement.x,yMm:i.placement.y,zMm:i.placement.z,orientationDegrees:i.placement.orientation
    }))};
  }
  const result=runFrameTool(name,args,ctx);
  if(name==="frame_stand") result.counts.exemplaren=frames.reduce((n,k)=>n+occurrences(k),0);
  if(name==="frame_kozijnen" || name==="frame_kozijn"){
    for(const item of result.items??[result]){
      const k=find(item.id);
      item.aantal=occurrences(k);
      if(!k.layout)continue;
      item.cellCount=countLeaves(k.layout);
      if(!item.cells)continue;
      const first=[], byPanelType=Object.create(null);
      function visit(n){
        if(n.kind!=="leaf"){for(const child of n.children)visit(child.node);return}
        const v=n.vulling || {};
        const panelType=String(v.openType || v.type || "onbekend").slice(0,40);
        byPanelType[panelType]=(byPanelType[panelType]||0)+1;
        if(first.length<20)first.push({index:first.length,panelType,hingeSide:v.hingeSide??null,opensOutward:v.opensOutward??null});
      }
      visit(k.layout);
      item.cells={total:item.cellCount,byPanelType,first,omitted:item.cellCount-first.length};
      item.grid=null;
    }
  }
  if(name==="frame_oppervlakte"){
    const selected=args.id===undefined?frames:[find(args.id)];
    const expanded=selected.flatMap(k=>Array(occurrences(k)).fill(k));
    const total=runFrameTool(name,{}, {...ctx,project:{kozijnen:expanded}});
    result.inclusiefExemplaren=total;
  }
  return result;
}

export async function liveRequest({path,data},ctx) {
  const tools={definitions:()=>definitions(ctx),run};
  if(path==="/mcp")return (await handleMcpRequest(data,()=>ctx,tools)) ?? null;
  if(path==="/api/tools")return {tools:tools.definitions()};
  const name=path.slice(5);
  if(!tools.definitions().some(t=>t.name===name)) return {error:"onbekende_tool"};
  try{return await run(name,data,ctx)}
  catch(e){return {error:e instanceof FrameToolError?e.message:"opdracht_mislukt"}}
}
