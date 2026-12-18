<script>
 import {finishNames,finishDefault} from "../../lib/wallReturn.js";
 import {onMount} from "svelte";
 import {_} from "svelte-i18n";
 import {beadModels} from "../../lib/woodGlazing.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {profileEditor} from "../../stores/profileEditor.js";
 import {invoke} from "../../lib/tauri.js";
 import {clone,commit,readLibrary,saveLibrary,applySet,changeType,FALLBACK_PRESETS} from "../../lib/editFrames.js";
 import {aansluitDoorsnede,edgeFields,FILL} from "../../lib/aansluitDoorsnede.js";
 import {defaultCarrier,FOLIE_TYPES,carrierOf,overigOf,defaultLat} from "../../lib/edgeLatten.js";
 export let close,base,tab,standalone;
 const labels=["Linkerstijl","Rechterstijl","Bovendorpel","Onderdorpel","Raamhout","Deurhout"];
 const keys=["left","right","top","bottom","sash","door"];

 const tabs={profiel:"Profielen",rand:"Latten en folie",glas:"Beglazing",wand:"Wand en voegen",finish:"Aftimmering"};
 let svg,drag=null,projection="",zoom=tab==="glas";
 function chooseNose(){
   scheme.details=scheme.details.map((v,i)=>({...v,bead:i===3?"nose":"slope"}));
   side=3;
 }
 function point(e){return new DOMPoint(e.clientX,e.clientY).matrixTransform(drag?.inverse||svg.getScreenCTM().inverse())}
 function toggleCarrier(){
   if(edge.carrier){scheme.edges[side].carrier=null;return}
   const part=defaultCarrier();
   const gaps=scheme.details[side].gaps;
   const start=(wall.outerLeafMm||0)-(wall.neggeMm||0);
   if(wall.outerLeafMm&&gaps?.outerLeaf!=null&&gaps.outerLeaf<part.height)part.offsetMm=Math.max(0,start);
   const max=start+(wall.insulationMm||0)+air-part.offsetMm;
   if(wall.innerLeafMm&&gaps?.innerLeaf!=null&&gaps.innerLeaf<part.height&&max>0)part.width=Math.min(max,part.width);
   scheme.edges[side].carrier=part;
 }
 function addFinish(kind){
   const d=scheme.details[side];
   const layer={...wall,cavityMm:(wall.insulationMm||0)+air};
   const sectionDepth=library.find(p=>p.id===scheme.ids[keys[side]])?.depth||f.frameDepth;
   const innerGap=d.gaps?.innerLeaf??(scheme.edges[side].carrier?.height||0)+(f.edges?.[side]?.stelruimteMm??5);
   const part=finishDefault(kind,layer,sectionDepth,innerGap);
   const carrier=scheme.edges[side].carrier;
   if(carrier&&["sill","lining"].includes(kind)&&carrier.offsetMm+carrier.width>part.start&&carrier.offsetMm<part.start+part.width)part.offset=0;
   scheme.details[side].finishes=[...(d.finishes||[]),part];
 }
 function pickProfile(key,id){
   scheme.ids[key]=id;
   if(base.layout)return;
   if(key==="door"||key==="sash"){
     sample=key==="door"?"door":id==="raamhout-studie-57x80"?"turn":"turn_tilt";
     fieldIndex=-1;zoom=true;
   }
 }
 function editGap(key,value){
   scheme.details[side].gaps={...scheme.details[side].gaps,[key]:value===""?null:Math.max(0,Number(value))};
 }
 function grab(e,sh){
   if(sh.kind==="finish"){
     tab="finish";
     const part=scheme.details[side].finishes[sh.finishIndex];
     drag={part,at:point(e),inverse:svg.getScreenCTM().inverse(),x:part.offset,z:part.start};
     svg.setPointerCapture(e.pointerId);
     return;
   }
   const key=sh.kind==="folie"?section.legend.find(x=>x.n===sh.n)?.detail?.startsWith("binnen")?"folieBinnen":"folieBuiten":null;
   const obj=sh.kind==="carrier"&&sh.n&&section.legend.find(x=>x.n===sh.n)?.kind.startsWith("carrier.")?edge.carrier:sh.kind==="lat"?edge.overig[section.shapes.filter(x=>x.kind==="lat").indexOf(sh)]:null;
   if(!obj&&!key)return;
   tab="rand";
   drag={key,obj,at:point(e).y,inverse:svg.getScreenCTM().inverse(),value:key?scheme.details[side][key].offset:obj.offsetMm||0};
   svg.setPointerCapture(e.pointerId);
 }
 function move(e){
   if(!drag)return;
   const pt=point(e);
   if(drag.part){
     drag.part.offset=Math.round(drag.x+pt.x-drag.at.x);
     drag.part.start=Math.round(drag.z+drag.at.y-pt.y);
     scheme=scheme;
     return;
   }
   const v=Math.round(drag.value+drag.at-pt.y);
   if(drag.key)scheme.details[side][drag.key].offset=v;
   else {drag.obj.offsetMm=v;scheme=scheme}
 }
 const draft={...profileEditor.getExportData(),id:"@draft",name:"Bewerkt profiel (voorbeeld)"};
 const material=base?.frame.material?.wood?"wood":base?.frame.material;
 $: library=[draft,...($allProfiles||[])].filter(p=>p.material===material);
 const f=base?.frame;
 const ids=Object.fromEntries(keys.map((key,i)=>[key,i<4?(f?.[key+"Profile"]||f?.profile)?.id:base?.cells.find(c=>key==="door"?c.panelType==="door":!["fixed_glass","panel","door","ventilation"].includes(c.panelType))?.sashProfile?.id||""]));
 const defaults=()=>Array.from({length:4},(_,i)=>({bead:"",folieBinnen:{length:0,offset:0,reverse:true},folieBuiten:{length:0,offset:0,reverse:false},...clone(base.studio?.details?.[i]||{})}));
 let scheme={details:defaults(),name:"",ids,material,interior:!!base?.interior,edges:Array.from({length:4},(_,i)=>{
 const e=f?.edges?.[i];return clone({carrier:carrierOf(e)||null,overig:overigOf(e),folieBinnen:e?.folieBinnen||"geen",folieBuiten:e?.folieBuiten||"geen"})
 }),wall:clone(f?.aansluiting?.wall||{})};
 let sets=readLibrary("profileSets"),dialog,side=0,sample=tab==="glas"&&!base?.layout&&!base?.cells.some(c=>!["panel","fixed_glass"].includes(c.panelType))?"turn_tilt":"",glass="",message="",issue="",section=null,viewBox="",revision=0,fieldIndex=-1,shownIndex=0,fieldCount=0;
 let air=Math.max(0,(scheme.wall.cavityMm||0)-(scheme.wall.insulationMm||0));
 onMount(()=>dialog.showModal());
 $: edge=scheme.edges[side];
 $: wall=scheme.wall;
 $: dirty=Object.values(scheme.ids).includes("@draft");
 $: pieces=["sash","door"].map(key=>({key,p:library.find(p=>p.id===scheme.ids[key])})).filter(({p})=>p?.crossSection?.length>=3&&p.width>0&&p.depth>0);
 function load(s){scheme={details:defaults(),...clone(s)};air=Math.max(0,(s.wall.cavityMm||0)-(s.wall.insulationMm||0));message=""}
 function build(s,gap){
   const n=clone(base),model=clone(s);
   model.wall.cavityMm=(model.wall.insulationMm||0)+gap;
   model.edges=model.edges.map((e,i)=>({...n.frame.edges?.[i],...e,latten:undefined,spouwlat:undefined}));
   applySet(n,model,library);
   return n
 }
 function local([u,v],i){return [[u,-v],[-u,-v],[v,-u],[-v,-u]][i]}
 async function preview(s,i,gap,mode,preset,index){
   const rev=++revision;
   if(!base)return;
   try{
    const n=build(s,gap);
    if(mode==="door"&&!n.layout&&s.ids.door&&n.studio.doorFit)throw Error("Dit binnenkozijn gebruikt een stomp of opdek deurblad. Kies een losse profielset voor een glasdeur met deurhout.");
    if(mode&&!n.layout)n.cells.forEach(c=>{
      changeType(c,mode);
      if(mode==="turn"||mode==="turn_tilt")c.openingDirection=mode==="turn"?"outward":"inward";
    });
    if(preset!==""){const p=FALLBACK_PRESETS[preset];n.cells.forEach(c=>c.glazing={glassType:p.type,thicknessMm:p.thickness,ugValue:p.ug,panes:p.panes,spacerType:p.spacer})}
    if(mode)applySet(n,{...s,edges:null,wall:null},library);
    if(mode&&s.ids.sash?.startsWith("raamhout-studie-")&&["turn","turn_tilt"].includes(mode))n.cells.forEach(c=>c.glaslat=null);
    const geo=await invoke("preview_frame",{data:JSON.stringify(n)});
    if(rev!==revision)return;
    const fields=edgeFields(n.frame,geo.cellRects,i,geo.dts);
    fieldCount=fields.length;
    shownIndex=fields[index]?index:Math.max(0,fields.findIndex(v=>v.fit?.sashOuter));
    const e=n.frame.edges[i];
    const bottom=scheme.details[3].bead;
    projection="";
    const fits=geo.cellRects.map(c=>c.fit).filter(Boolean);
    const nose=beadModels[bottom]?.rise;
    if((nose||bottom==="vent")&&(!fits.length||fits.some(f=>f.beadPosition!=="buiten"))){
      throw Error("Neuslat en ventilatielat vragen buitenbeglazing. Kies bij Profielen een buitensponning of wijzig de onderste glaslat.")
    }
    if(nose){
      const need=Math.max(...fits.map(f=>f.rebateDepth-f.glassThickness-2*f.sealThickness))+5;
      if(!(beadModels[bottom].width>=need)){
        const suggestion=Object.values(beadModels).find(v=>v.rise&&v.width>=need);
        projection="Neus te kort voor 5 mm vrije ruimte aan de voorkant. "+(suggestion?"Kies minimaal "+suggestion.label+".":"Controleer de dorpelmaat.");
      }
    }
    const d=aansluitDoorsnede(n,i,{profiles:library,field:fields[shownIndex],dts:geo.dts,carrier:carrierOf(e),overig:overigOf(e)});
    const shapes=d.shapes.map(sh=>({...sh,points:sh.points.map(p=>local(p,i))}));
    const pts=shapes.flatMap(sh=>sh.points),xs=pts.map(p=>p[0]),ys=pts.map(p=>p[1]),x=Math.min(...xs),y=Math.min(...ys);
    viewBox=[x-10,y-10,Math.max(...xs)-x+20,Math.max(...ys)-y+20].join(" ");
    const leaf=shapes.find(sh=>["sash","doorLeaf"].includes(sh.kind));
    const focus=shapes.filter(sh=>["frame","doorLeaf","sash","bead","pane","leafPanel","gasket","threshold"].includes(sh.kind)).flatMap(sh=>sh.points);
    const fx=focus.map(p=>p[0]),fy=focus.map(p=>p[1]);
    section={...d,shapes,leaf,focusBox:focus.length?[Math.min(...fx)-6,Math.min(...fy)-6,Math.max(...fx)-Math.min(...fx)+12,Math.max(...fy)-Math.min(...fy)+12].join(" "):viewBox};issue="";
   }catch(e){if(rev===revision){issue=String(e);section=null}}
 }
 $: if(library)preview(scheme,side,air,sample,glass,fieldIndex);
 $: studyType=scheme.ids.sash==="raamhout-studie-57x80"?"turn":scheme.ids.sash==="raamhout-studie-67x80"?"turn_tilt":"";
 $: incompatible=!!studyType&&base?.cells.some(c=>{
   if(["fixed_glass","ventilation","panel","door"].includes(c.panelType))return false;
   const outward=c.openingDirection==="outward"||c.panelType==="top_hung"&&c.openingDirection!=="inward";
   return studyType==="turn"?!outward:outward||c.panelType!=="turn_tilt";
 });
 async function apply(convert=false){
   try{
     const k=build(scheme,air);
     if(convert===true){
       const c=k.cells[0];
       changeType(c,studyType);
       c.openingDirection=studyType==="turn"?"outward":"inward";
       c.glaslat=null;
       applySet(k,scheme,library,[0]);
     }
     if(await commit([k]))close()
   }catch(e){issue=String(e)}
 }
 function save(){
   const item=clone(scheme);item.wall.cavityMm=(item.wall.insulationMm||0)+air;
   sets=saveLibrary("profileSets",item);message="Set bewaard op dit apparaat"
 }
</script>
<dialog bind:this={dialog} onclose={close}>
 <header><strong>Profielset · {base?.mark||"geen selectie"}</strong><button onclick={close}>Sluiten</button></header>
 {#if !base}Selecteer eerst een kozijn in de projectverkenner.
 {:else}
 <main><div class="controls">
 <select aria-label="Opgeslagen profielset" onchange={e=>load(sets[e.target.value])}><option disabled selected>Kies een profielset</option>{#each sets as t,i}<option value={i}>{t.name}</option>{/each}</select>
 <input placeholder="Naam profielset" value={scheme.name} oninput={e=>scheme.name=e.target.value}/><button onclick={save} disabled={!scheme.name.trim()||dirty||!!issue||!!projection}>Bewaar set</button>
 <p>{message}</p>
 <nav>{#each Object.entries(tabs) as [key,title]}<button class:on={tab===key} onclick={()=>{tab=key;zoom=key==="glas"}}>{title}</button>{/each}</nav>
 {#if tab==="profiel"||tab==="glas"}
 {#each keys as key,i}{#if tab==="profiel"||i>=4}
 <label>{labels[i]}<select aria-label={labels[i]} value={scheme.ids[key]} onchange={e=>pickProfile(key,e.target.value)}><option value="">Ongewijzigd</option>
 {#each library.filter(p=>p.id==="@draft"||p.id===scheme.ids[key]||p.applicableAs?.some(a=>(i<4?["frame","kozijn_stijl",...(i===3?["sill","onderdorpel"]:i===2?["bovendorpel"]:[])]:i===5?["door_panel","deur_stijl","deur_dorpel","sash"]:["sash","sliding_sash","raam_stijl"]).includes(a))) as p}
 <option value={p.id}>{p.name} · {p.width}×{p.depth}</option>{/each}</select></label>
 {/if}{/each}
 {/if}
 {#if tab==="profiel"||tab==="glas"}
 {#if material==="wood"&&!base.layout}
 <div class="stock">
 {#each [57,67] as depth}
 {@const id="raamhout-studie-"+depth+"x80"}
 {#if library.some(p=>p.id===id)}
 <button class:on={scheme.ids.sash===id} onclick={()=>pickProfile("sash",id)}>{depth===57?"Buitendraaiend 57 · kader 40":"Draaikiep 67 · overslag"}</button>
 {/if}
 {/each}
 </div>
 {#if scheme.ids.sash?.startsWith("raamhout-studie-")}<small>Renoraam-studie · controleer draairichting en binnenbeglazing. De gekozen omfrezing hoort bij het bijpassende raamtype.</small>{/if}
 {/if}
 {#if pieces.length}
 <div class="stock">
 {#each pieces as {key,p}}
 <button class:on={sample===(key==="door"?"door":p.id==="raamhout-studie-57x80"?"turn":"turn_tilt")} title={p.name} disabled={!!base.layout} onclick={()=>pickProfile(key,p.id)}>
 <strong>{key==="door"?"Deurhout":"Raamhout"}</strong>
 <svg role="img" aria-label={"Profiel "+p.name} viewBox={[-5,-5,p.width+10,p.depth+10].join(" ")}>
 <polygon points={p.crossSection.map(([x,v])=>[x,p.depth-v].join(",")).join(" ")} fill={FILL[key==="door"?"doorLeaf":"sash"]} stroke="#283744" stroke-width="1"/>
 </svg>
 {p.width} × {p.depth} mm
 </button>
 {/each}
 </div>
 <small>Los profiel vóór aansluiting · buiten onder. Klik voor de samengestelde doorsnede.</small>
 {/if}
 {/if}
 {#if tab==="glas"}
 <h3>Glaslatten per zijde</h3>
 {#if material==="wood"}
 {#each labels.slice(0,4) as label,i}
 <label>{label}<select aria-label={label} value={scheme.details[i].bead} onchange={e=>{side=i;scheme.details[i].bead=e.target.value}}>
 <option value="">Volgens profiel</option>
 {#each Object.entries(beadModels) as [key,p]}
 {#if i===3||(!p.rise&&key!=="vent")}<option value={key}>{p.label} · {p.width} × {p.height}</option>{/if}
 {/each}</select></label>
 {/each}
 <button onclick={chooseNose}>Buiten · drie glaslatten en neuslat</button>
 <button onclick={()=>{scheme.details.forEach(v=>v.bead="straight");scheme=scheme}}>Recht rondom</button>
 <small>Ontwerpmaat in mm. Controleer de beglazingszijde, oplegging, afdichting en vrije ruimte. Neuslat op blokjes bij buitenbeglazing. Ventilatielat en opdeklat alleen na systeemcontrole. Geen vrijgegeven freesprofielen.</small>
 {:else}Glaslatten volgen het profielsysteem.{/if}
 {:else if tab==="wand"}
 <h3>Wand · mm</h3>
 {#each [["innerLeafMm","Binnenblad"],["insulationMm","Isolatie"],["outerLeafMm","Buitenblad"],["neggeMm","Negge"]] as [key,title]}
 <label>{title}<input type="number" min={key==="neggeMm"?-2000:0} max="2000" value={scheme.wall[key]} onchange={e=>scheme.wall[key]=e.target.valueAsNumber}/></label>
 {/each}
 <label>Luchtspouw<input type="number" min="0" bind:value={air}/></label>
 <p>Totaal {(wall.innerLeafMm||0)+(wall.insulationMm||0)+air+(wall.outerLeafMm||0)} mm</p>
 <h3>Afstand tot kozijnhout · {labels[side]}</h3>
 {#each [["outerLeaf","Buitenblad"],["insulation","Isolatie"],["innerLeaf","Binnenblad"]] as [key,title]}
 <label>{title} (mm)<input type="number" min="0" step="0.5" placeholder={"Auto "+(section?.gaps?.[key]??"")} value={scheme.details[side].gaps?.[key]??""} onchange={e=>editGap(key,e.target.value)}/></label>
 {/each}
 <small>Gemeten vanaf de rand van het kozijnhout richting wand. Leeg volgt de drager en stelruimte. De isolatie wordt uitgespaard rond de latten.</small>
 <button onclick={()=>scheme.details=scheme.details.map(d=>({...d,gaps:clone(scheme.details[side].gaps||{})}))}>Voegen rondom overnemen</button>
 <button onclick={()=>scheme.details[side].gaps={}}>Automatisch</button>
 {:else if tab==="finish"}
 <h3>{labels[side]} · afwerking</h3>
 {#each Object.entries(finishNames) as [kind,title]}
 <button onclick={()=>{if(kind==="sill")side=3;addFinish(kind)}}>+ {title}</button>
 {/each}
 <small>Sleep in de tekening of voer maten in mm in. Positie 0 is de rand van het hout, positief naar de dag. Diepte 0 is de buitenzijde, positief naar binnen. Een vensterbank hoort bij de onderdorpel.</small>
 {#each scheme.details[side].finishes||[] as part,j}
 <h3>{finishNames[part.kind]} {j+1}</h3>
 {#each [["offset","Positie"],["start","Dieptepositie"],["thickness","Maat richting dag"],["width","Maat in diepte"]] as [key,title]}
 <label>{title}<input type="number" step="0.5" value={part[key]} onchange={e=>scheme.details[side].finishes[j][key]=Math.max(["width","thickness"].includes(key)?0.5:-2000,e.target.valueAsNumber||0)}/></label>
 {/each}
 <button onclick={()=>scheme.details[side].finishes=scheme.details[side].finishes.filter((_,idx)=>idx!==j)}>Verwijderen</button>
 {/each}
 {:else if tab==="rand"}
 <h3>{labels[side]} · aansluiting</h3>
 <button onclick={toggleCarrier}>{edge.carrier?"Drager verwijderen":"+ Spouwlat"}</button>
 {#if edge.carrier}
 <label>Drager<select value={scheme.edges[side].carrier.kind} onchange={e=>scheme.edges[side].carrier.kind=e.target.value}><option value="spouwlat">Spouwlat</option><option value="stelkozijn">Stelkozijn</option><option value="rekje">Rekje</option><option value="strook">Strook</option></select></label>
 {#each [["width","Breedte"],["height","Dikte"],["offsetMm","Dieptepositie"]] as [key,label]}
 <label>{label}<input type="number" value={scheme.edges[side].carrier[key]} onchange={e=>scheme.edges[side].carrier[key]=e.target.valueAsNumber}/></label>{/each}
 <button onclick={()=>scheme.edges[side].carrier.width=Math.max(1,(wall.outerLeafMm||0)+air+(wall.insulationMm||0)-(wall.neggeMm||0)-(edge.carrier.offsetMm||0))}>Tot binnenblad</button>
 {/if}
 {#each edge.overig as lat,j}
 <p>Extra lat · breedte, dikte, positie</p>
 {#each ["width","height","offsetMm"] as key}<input type="number" aria-label={key} value={scheme.edges[side].overig[j][key]} onchange={e=>scheme.edges[side].overig[j][key]=e.target.valueAsNumber}/>{/each}
 <button onclick={()=>scheme.edges[side].overig=edge.overig.filter((_,idx)=>idx!==j)}>Wis lat</button>
 {/each}
 <button onclick={()=>scheme.edges[side].overig=[...edge.overig,defaultLat()]}>+ Extra lat</button>
 <h3>Folies · mm</h3>
 {#each ["folieBinnen","folieBuiten"] as key}<label>{key==="folieBinnen"?"Binnen":"Buiten"}<select aria-label={key} value={scheme.edges[side][key]} onchange={e=>scheme.edges[side][key]=e.target.value}>{#each FOLIE_TYPES as type}<option value={type}>{type}</option>{/each}</select></label>
 {#if edge[key]!=="geen"}
 <label>Lengte spouw in · 0 = automatisch<input type="number" min="0" value={scheme.details[side][key].length} onchange={e=>scheme.details[side][key].length=Math.max(0,e.target.valueAsNumber||0)}/></label>
 <label>Verschuiving<input type="number" value={scheme.details[side][key].offset} onchange={e=>scheme.details[side][key].offset=e.target.valueAsNumber||0}/></label>
 <label>Richting omkeren<input type="checkbox" disabled={!scheme.details[side][key].length} checked={scheme.details[side][key].reverse} onchange={e=>scheme.details[side][key].reverse=e.target.checked}/></label>
 {/if}{/each}
 <button onclick={()=>{scheme.edges=scheme.edges.map(()=>clone(edge));scheme.details=scheme.details.map(d=>({...d,folieBinnen:clone(scheme.details[side].folieBinnen),folieBuiten:clone(scheme.details[side].folieBuiten)}))}}>Aansluiting op alle zijden</button>
 <small>Sleep lat of folie in de doorsnede om de diepte te wijzigen.</small>
 {/if}
 </div>
 <div class="preview">
 <div>{#each labels.slice(0,4) as label,i}<button class:on={side===i} onclick={()=>{side=i;fieldIndex=-1}}>{label}</button>{/each}</div>
 <div>Proefvak <select aria-label="Proefvak" disabled={!!base.layout} bind:value={sample} onchange={()=>fieldIndex=-1}><option value="">Project</option><option value="fixed_glass">Vast glas</option><option value="turn_tilt">Draaikiep</option><option value="turn">Buitendraaiend</option><option value="door">Deur</option></select>
 <select aria-label="Proefglas" bind:value={glass}><option value="">Projectglas</option>{#each FALLBACK_PRESETS as p,i}<option value={i}>{p.type} {p.thickness}</option>{/each}</select>
 {#if fieldCount>1}<select aria-label="Vak in doorsnede" value={shownIndex} onchange={e=>fieldIndex=Number(e.target.value)}>{#each Array(fieldCount) as _,i}<option value={i}>Vak {i+1}</option>{/each}</select>{/if}</div>
 {#if section}
 <button class:on={zoom} onclick={()=>zoom=!zoom}>{zoom?"Hele aansluiting":"Vergroot hout en glas"}</button>
 {#if section.leaf}<strong class="leaf">{section.leaf.kind==="doorLeaf"?"Deurhout":"Raamhout"} · {section.legend.find(x=>x.n===section.leaf.n)?.detail||""}</strong>{/if}
 <div><strong>Binnen</strong></div>
 <svg bind:this={svg} role="img" onpointermove={move} onpointerup={()=>drag=null} onpointercancel={()=>drag=null} viewBox={zoom?section.focusBox:viewBox} aria-label="Samengestelde profieldoorsnede">
 {#each section.shapes as sh}
 <path role="presentation" class:grab={["lat","carrier","folie","finish"].includes(sh.kind)} onpointerdown={e=>grab(e,sh)} d={"M"+sh.points.map(p=>p.join(",")).join("L")+(sh.line?"":"Z")} stroke={sh.kind==="folie"?"#c0392b":"#283744"} stroke-width={sh.line?1.6:sh===section.leaf?1.05:.55} fill={sh.line?"none":FILL[sh.kind]||"#eee"} stroke-dasharray={sh.dash}/>
 {/each}
 </svg>
 <strong>Buiten · {section.width} × {section.depth} mm</strong>
 {#if section.collisions?.length}<p class="warn" role="alert">Lat of afwerking overlapt het {section.collisions.join(" en het ")}. Pas de positie of voeg aan.</p>{/if}
 <div class="key">{#each [["frame","Kozijnhout"],["sash","Raamhout"],["doorLeaf","Deurhout"],["bead","Glaslat"],["pane","Glas"],["carrier","Drager"],["finish","Afwerking"],["insulation","Isolatie"]] as [kind,title]}
 {#if section.shapes.some(sh=>sh.kind===kind)}<span style:border-color={FILL[kind]}>{title}</span>{/if}
 {/each}</div>
 <details><summary>Maten en opbouw</summary>{section.legend.map(x=>x.detail).filter(Boolean).join(" · ")}</details>
 {#each section.notes as note}<div>{$_("edge.sectionNote."+note)}</div>{/each}
 {/if}
 <p class:warn={!!issue||!!projection}>{issue} {projection} {dirty?"Bewaar het bewerkte profiel eerst in de bibliotheek.":""}</p>
 {#if !standalone&&studyType&&sample===studyType&&!base.layout&&base.cells.length===1&&["fixed_glass","turn","turn_tilt","top_hung","tilt"].includes(base.cells[0].panelType)&&(incompatible||base.cells[0].panelType==="fixed_glass")}
 <div><button disabled={!section||dirty||!!issue||!!projection} onclick={()=>apply(true)}>Vak wijzigen in {studyType==="turn"?"buitendraaiend raam":"draaikiepraam"} en profielset toepassen</button>
 <small>Controleer het beslag opnieuw na wijziging van het raamtype.</small></div>
 {/if}
 {#if incompatible}<div class="warn">De omfrezing past niet bij alle huidige raamtypen. Kies een passend profiel of wijzig het vak.</div>{/if}
 {#if standalone}<strong>Los ontwerp · bewaar de set voor later gebruik</strong>{:else}<button disabled={incompatible||!section||dirty||!!issue||!!projection} onclick={()=>apply()}>Profielen, randen en wand toepassen op {base.mark}</button>{/if}
 <small>Proefvak en proefglas gelden alleen voor het voorbeeld. Profielkeuzes worden toegepast op bestaande vakken van het betreffende type.</small>
 </div></main>
 {/if}
</dialog>
<style>
 .stock{display:flex;gap:4px}.stock button{flex:1;min-width:0}.stock svg{height:82px;border-radius:3px} .key span{display:inline-block;margin:2px 6px;border-left:10px solid;padding-left:4px} summary{cursor:pointer} .leaf{border-left:12px solid #de954a;padding-left:6px} .warn{border:1px solid var(--amber);padding:10px;font-weight:bold}
nav{display:grid;grid-template-columns:1fr 1fr}.grab{cursor:ns-resize}.grab:hover{stroke:#ea8500;stroke-width:2}
svg{touch-action:none}h3{margin:12px 0 6px}
@media(max-width:740px){dialog main{display:block}main .controls{max-height:44vh}main .preview{max-height:43vh}main svg{height:26vh}}
dialog{margin:auto;padding:16px;width:min(1100px,94vw);background:var(--bg-surface);color:var(--text-primary);border:1px solid var(--border-color);border-radius:10px;font-size:12px}dialog::backdrop{background:#0007}
header,label{display:flex;align-items:center;justify-content:space-between;gap:8px}main{display:grid;grid-template-columns: minmax(265px,32%) 1fr;gap:12px}.controls,.preview{overflow:auto;max-height:76vh;padding:8px}.preview{text-align:center}.preview div{margin:6px 0}
svg{display:block;width:100%;height:44vh;background:#f8f6ef;margin:6px 0}button,input,select{padding:5px;color:var(--text-primary);background:var(--oa-docbar);border:1px solid var(--border-color);border-radius:4px;margin:2px;max-width:100%}button{cursor:pointer}button.on,button:hover{border-color:var(--amber)}label select{width:63%}input[type=number]{width:75px}small{display:block;margin:6px}button:disabled{opacity:.55}
</style>