<script>
 import {openingDraft} from "../../lib/designRun.js";
 import {commit} from "../../lib/editFrames.js";
 import {invoke} from "../../lib/tauri.js";
 import {contourIssues,count} from "../../lib/contourDesk.js";
 export let frames,items,cfg,run,check,csv;
 let selection=[];
 function plan(k,items,cfg){
  try{
   const a=openingDraft(k,items,cfg);
   const shift=a.studio.ifcInstances.map((i,n)=>{
    const p=k.studio.ifcInstances[n].placement;
    return Math.hypot(i.placement.x-p.x,i.placement.y-p.y,i.placement.z-p.z)
   });
   const max=Math.max(...shift),dw=a.frame.outerWidth-k.frame.outerWidth,dh=a.frame.outerHeight-k.frame.outerHeight;
   const changed=Math.abs(dw)+Math.abs(dh)+max>.001;
   return {k,a,dw,dh,max,changed,token:JSON.stringify([k.id,dw,dh,max,cfg.threshold,cfg.model]),info:changed?"Voorstel":"Gelijk"}
  }catch(e){return {k,info:e.message}}
 }
 $: proposals=frames.map(k=>plan(k,items,cfg));
 $: usable=proposals.filter(p=>p.changed);
 $: chosen=usable.filter(p=>selection.includes(p.token));
 async function apply(){
  check();
  const next=chosen.map(p=>p.a);
  if(!next.length||!confirm(next.length+" merken met samen "+next.reduce((s,a)=>s+count(a),0)+" posities aanpassen aan de IFC-sparingen? Gemeten renovatiematen worden niet gebruikt. Lees daarna de IFC opnieuw in."))return;
  for(const a of next){
   const parts=JSON.parse(await invoke("preview_parts",{data:JSON.stringify(a)}));
   const issues=contourIssues(a,parts);
   if(issues.length)throw Error(a.mark+" · "+issues[0]+". De hele selectie is behouden.")
  }
  check();
  if(!await commit(next))throw Error("Geen wijzigingen verwerkt");
  selection=[]
 }
</script>
<details>
<summary>Maatvoorstellen voor alle merken · {usable.length} wijzigingen</summary>
<p>Gewenste voeg {cfg.threshold} mm aan vier zijden. Gelijke voegmaten van verschillende wandlagen tellen één keer. Bij afwijkende maten moet je een wand kiezen of het merk splitsen. Sla de wandkeuze eerst op. Controleer na toepassing de passing opnieuw.</p>
<button on:click={()=>selection=usable.map(p=>p.token)}>Alle voorstellen kiezen</button>
<button on:click={()=>selection=[]}>Selectie wissen</button>
<button on:click={()=>csv("maatvoorstellen",["Merk","Aantal","Oude breedte","Oude hoogte","Nieuwe breedte","Nieuwe hoogte","Grootste verplaatsing in mm","Status"],proposals.map(p=>[p.k.mark,count(p.k),p.k.frame.outerWidth,p.k.frame.outerHeight,p.a?.frame.outerWidth??"",p.a?.frame.outerHeight??"",p.max?.toFixed(2)??"",p.info]))}>Maatvoorstellen CSV</button>
<table><thead><tr><th>Merk</th><th>Bestaand</th><th>Voorstel</th><th>Max. verplaatsing</th></tr></thead>
<tbody>{#each proposals as p}<tr>
<td><label>{#if p.changed}<input type="checkbox" bind:group={selection} value={p.token}/>{/if}{p.k.mark} · {count(p.k)}×</label></td>
<td>{p.k.frame.outerWidth} × {p.k.frame.outerHeight}</td>
<td>{p.changed?p.a.frame.outerWidth+" × "+p.a.frame.outerHeight:p.info}</td>
<td>{p.changed?Math.round(p.max*10)/10+" mm":"—"}</td></tr>{/each}</tbody></table>
<button disabled={!chosen.length} on:click={()=>run(apply)}>Selectie aanpassen · {chosen.length} merken</button>
</details>
<style>
details{padding:14px;border:1px solid var(--border-color);border-radius:8px;margin:12px 0;overflow:auto}
summary{cursor:pointer;font-weight:600}button{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);padding:8px;border-radius:4px;cursor:pointer;margin:4px}
button:disabled{opacity:.5}button:hover{border-color:var(--amber)}
table{width:100%;border-collapse:collapse}th,td{text-align:left;padding:7px;border-bottom:1px solid var(--border-color)}
</style>