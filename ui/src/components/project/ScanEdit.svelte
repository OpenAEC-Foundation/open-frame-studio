<script>
 import {editScan} from "../../lib/scanEdit.js";
 export let row;
 let mode="move",drag=-1,warning="",history=[];
 function apply(change){
  try{
   const next=editScan(row,change);
   history=[...history.slice(-15),structuredClone(row.analysis)];
   row.analysis=next;warning=""
  }catch(e){warning=e.message}
 }
 function point(e){
  const r=e.currentTarget.getBoundingClientRect();
  const x=(e.clientX-r.left)/r.width*row.w+row.x,y=(e.clientY-r.top)/r.height*row.h+row.y;
  if(e.type==="pointerup"){
   if(drag<0)return;
   const v=row.analysis.bars[drag].vertical;
   apply({move:drag,pos:Math.round(v?(x-row.x)*row.width/row.w:(y-row.y)*row.height/row.h)});drag=-1;return
  }
  if(mode==="row"||mode==="column"){
   const split=row.analysis.cells.findIndex(c=>x>=c.x&&x<=c.x+c.w&&y>=c.y&&y<=c.y+c.h);
   if(split>=0)apply({split,vertical:mode==="row"});
   return
  }
  const id=row.analysis.bars.findIndex(b=>x>=b.x-row.w*.025&&x<=b.x+b.w+row.w*.025&&y>=b.y-row.h*.025&&y<=b.y+b.h+row.h*.025);
  if(id<0)return;
  if(mode==="remove"){
   if(confirm("Vakken samenvoegen met behoud van het linker of bovenste vak?"))apply({remove:id})
  }else{drag=id;e.currentTarget.setPointerCapture(e.pointerId)}
 }
</script>
<details><summary>Vakverdeling tekenen</summary>
<label>Actie <select bind:value={mode}><option value="move">Lijn verslepen</option><option value="row">Stijl in vak</option><option value="column">Dorpel in vak</option><option value="remove">Lijn verwijderen</option></select></label>
<button disabled={!history.length} on:click={()=>{row.analysis=history.at(-1);history=history.slice(0,-1);warning=""}}>Ongedaan maken</button>
<button class="draw" aria-label="Vakverdeling bewerken" on:pointerdown={point} on:pointerup={point} on:pointercancel={()=>drag=-1}>
<svg viewBox={[row.x,row.y,row.w,row.h].join(" ")} preserveAspectRatio="none">
{#each row.analysis.cells as c,i}<rect x={c.x} y={c.y} width={c.w} height={c.h} fill="#cae6ef" stroke="#304958"/><text x={c.x+c.w/2} y={c.y+c.h/2} text-anchor="middle" font-size={Math.min(row.w,row.h)*.055}>V{i+1}</text>{/each}
{#each row.analysis.bars as b,i}<line x1={b.x} y1={b.y} x2={b.x+b.w} y2={b.y+b.h} vector-effect="non-scaling-stroke" stroke-width="5" stroke={drag===i?"red":"#db7500"}/>{/each}
</svg></button>{warning}
</details>
<style>.draw{display:block;width:100%;max-width:440px;height:270px;padding:0;cursor:crosshair;touch-action:none}svg{width:100%;height:100%;display:block}button,select{color:inherit;background:var(--bg-surface);border:1px solid var(--border-color);padding:6px;margin:4px}summary{cursor:pointer}</style>