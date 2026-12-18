<script>
 import {currentKozijn} from "../../stores/kozijn.js";
 import {clone,commit,changeType} from "../../lib/editFrames.js";
 $: k=$currentKozijn;
 $: d=k.studio||{};
 $: single=!k.layout&&k.cells.length===1&&k.frame.shape.shapeType==="rectangular";
 function update(values){
   const next=clone(k);
   next.studio={...d,...values};
   if(values.doorFit){
     const c=next.cells[0];
     changeType(c,"door");
     // Do not carry supplier-specific tooling over to a different door design.
     next.hingeRouting=null;
     c.hardwareSet=null;c.hardware=[];c.sashProfile=null;c.sashProfileSnapshot=null;
     next.studio.base??="open";
     if(next.frame.profile.id.startsWith("berdu-")){
       next.frame.profile={id:"ofs-binnen-56",name:"Binnenkozijn 56 × 90 · ontwerp"};
       Object.assign(next.frame,{frameWidth:56,frameDepth:90,leftProfile:null,rightProfile:null,topProfile:null,bottomProfile:null,sillProfile:null,profileSnapshot:null});
     }
   }
   if((values.base||values.doorFit)&&next.studio.base!=="fixed"){
     next.frame.bottomProfile=null;next.frame.sillProfile=null;next.frame.sill=null;
     if(next.frame.edges?.[3]?.dtsArticle)next.frame.edges[3]={};
   }
   commit([next])
 }
</script>
<h3>Binnendeur · uitvoering</h3>
{#if single}
{#each ["stomp","opdek"] as fit}<button class:on={d.doorFit===fit} onclick={()=>update({doorFit:fit})}>{fit==="stomp"?"Stompe deur":"Opdekdeur"}</button>{/each}
{#if d.doorFit}
<p>Berlegno RZ · {d.doorFit==="opdek"?"19,5 × 25,5 mm · inboorpaumelles":"17 × 45 mm · bladscharnieren"} · blad 40 mm. Ontwerp, controleer de boormal.</p>
<label>Aantal<select value={d.hingeCount??3} onchange={e=>update({hingeCount:+e.target.value})}><option>2</option><option>3</option><option>4</option></select></label>
{/if}
{#if k.cells[0].panelType==="door"}
<label>Onderzijde<select aria-label="Onderzijde" value={d.base||""} onchange={e=>update({base:e.target.value})}>
<option value="" disabled>Volgens profiel</option><option value="open">Geen onderdorpel</option><option value="dust">Stofdorpel</option><option value="wet">Natte-celdorpel</option><option value="fixed">Vaste onderdorpel</option>
</select></label>
{#if d.base==="open"}
<label><input type="checkbox" checked={d.batten!==false} onchange={e=>update({batten:e.target.checked})}/> Tijdelijke stellat 44 × 18 mm</label>
{:else if ["wet","dust"].includes(d.base)}
<label>Hoogte dorpel mm<input type="number" min="1" max="80" value={d.threshold??22} onchange={e=>e.target.reportValidity()&&update({threshold:+e.target.value})}/></label>
{/if}
<label>Ruimte onder deur mm<input type="number" min="0" max="100" value={d.gap??(d.doorFit==="opdek"?20:22)} onchange={e=>e.target.reportValidity()&&update({gap:+e.target.value})}/></label>
{/if}
{:else}<small>De deurset is beschikbaar bij een rechthoekig binnenkozijn met één vak.</small>{/if}
<style>button,input,select{padding:5px;border:1px solid var(--border-color);border-radius:4px;margin:3px;color:var(--text-primary);background:var(--bg-surface)}button.on{border-color:var(--amber)}label{display:flex;align-items:center;justify-content:space-between;margin:6px 0}input[type=number]{width:75px}h3{font-size:13px}</style>