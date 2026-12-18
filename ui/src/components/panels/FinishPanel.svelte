<script>
 import {currentKozijn} from "../../stores/kozijn.js";
 import {kozijnen} from "../../stores/project.js";
 import {commit,clone,saveLibrary,readLibrary,finish} from "../../lib/editFrames.js";
 import {RAL_COLORS,ralToHex} from "../../lib/ral-colors.js";
 import {toast} from "../../stores/toast.js";
 const roles={left:"Linkerstijl",right:"Rechterstijl",top:"Bovendorpel",bottom:"Onderdorpel",divider:"Tussenhout",sash:"Raamhout",door:"Deurhout",panel:"Paneel",bead:"Glaslat",bars:"Roeden"};
 let query="",role="sash",name="",targets=[],sets=readLibrary("finishes"),selected="",resetCells=false;
 $: k=$currentKozijn;
 $: palette={...k?.studio?.colors,frame:{inside:k?.frame.colorInside,outside:k?.frame.colorOutside}};
 async function paint(side,value){
  const n=clone(k);n.studio??={};n.studio.colors??={};n.studio.colors[role]??={};
  n.studio.colors[role][side]=value;
  await commit([n])
 }
 function save(){sets=saveLibrary("finishes",{name:name.trim(),colors:palette});selected=name.trim()}
 async function apply(){
  const scheme=sets.find(x=>x.name===selected);if(!scheme)return;
  const items=$kozijnen.filter(n=>targets.includes(n.id)).map(x=>{
    const n=clone(x);n.studio??={};n.studio.colors=clone(scheme.colors);
    const {inside,outside}=n.studio.colors.frame;delete n.studio.colors.frame;
    Object.assign(n.frame,{colorOutside:outside,colorInside:inside});
    if(resetCells)for(const d of Object.values(n.studio.cells||{}))delete d.colors;
    return n
  });
  if(items.length&&await commit(items))toast.success("Kleurset toegepast op "+items.length+" kozijn(en)")
 }
</script>
<details><summary>Kleur per onderdeel</summary>
<select aria-label="Onderdeel voor kleur" bind:value={role}>{#each Object.entries(roles) as [id,title]}<option value={id}>{title}</option>{/each}</select>
{#each ["outside","inside"] as side}
 <label>{side==="inside"?"Binnen":"Buiten"}
 <input type="color" value={ralToHex(finish(k,role,null,side))} onchange={e=>paint(side,e.target.value)}/>
 <select value={k.studio?.colors?.[role]?.[side]||""} onchange={e=>paint(side,e.target.value)}>
 <option value="">Kozijnkleur</option>
 {#if k.studio?.colors?.[role]?.[side]?.startsWith("#")}<option>{k.studio.colors[role][side]}</option>{/if}
 {#each RAL_COLORS as r}<option value={r.code}>{r.code} · {r.name}</option>{/each}</select></label>
{/each}
<input placeholder="Zoek RAL-nummer of naam" bind:value={query}/>
{#each RAL_COLORS.filter(r=>(r.name+r.code).toLowerCase().includes(query.replaceAll(" ","").toLowerCase())) as r}
 <button title={r.code+" · "+r.name+" buiten · Shift voor binnen"} style:background={r.hex} aria-label={r.code} style="width:22px;height:22px;border:1px solid #999" onclick={e=>paint(e.shiftKey?"inside":"outside",r.code)}></button>
{/each}
<small>Klik voor buiten · Shift + klik voor binnen. Schermkleuren zijn indicatief.</small>
</details>
<details><summary>Kleurcombinaties</summary>
<input placeholder="Naam kleurcombinatie" bind:value={name}/><button onclick={save} disabled={!name.trim()}>Huidige kleuren bewaren</button>
<select aria-label="Kleurcombinatie" bind:value={selected}><option value="">Kies combinatie</option>{#each sets as set}<option>{set.name}</option>{/each}</select>
<button onclick={()=>targets=[k.id]}>Huidig</button><button onclick={()=>targets=$kozijnen.map(x=>x.id)}>Alles</button><button onclick={()=>targets=[]}>Geen</button>
<div>{#each $kozijnen as item}<label><input type="checkbox" value={item.id} bind:group={targets}/>{item.mark} · {item.name}</label>{/each}</div>
<label><input type="checkbox" bind:checked={resetCells}/> Ook vakkleuren vervangen</label>
<button disabled={!targets.length||!selected} onclick={apply}>Toepassen op {targets.length} kozijn(en)</button>
</details>
<style>details{padding:7px 0}summary{cursor:pointer}select,input:not([type=checkbox]){width:100%;margin:4px 0}input[type=color]{width:40px!important;flex:none}label select{flex:1;min-width:0}button{padding:5px;margin:2px}label{white-space:nowrap;display:flex;align-items:center;gap:4px}div{max-height:160px;overflow:auto}</style>