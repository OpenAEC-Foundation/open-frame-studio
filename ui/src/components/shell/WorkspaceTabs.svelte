<script>
 import {_} from "svelte-i18n";
 import {activeWorkspaceView} from "../../stores/ui.js";
 import BlueprintIcon from "./BlueprintIcon.svelte";
 let {views}=$props();
 const groups=[
 ["Ontwerp",["profiles","combination"]],
 ["Project",["kozijnstaat","operations","contours","dashboard","planning"]],
 ["Kosten",["calculation","quotation","procurement"]],
 ["Productie",["production","optimization","cnc"]],
 ["Toetsing",["energy","circularity","plausibility","certification"]],
 ["BIM",["bcf","ids"]]];
</script>
<nav aria-label={$_("workspace.views")}>
 {#each views.slice(0,2) as v}
 <button class:chosen={$activeWorkspaceView===v.id} onclick={()=>activeWorkspaceView.set(v.id)}><BlueprintIcon name={v.icon}/>{$_("tabs."+v.id)}</button>
 {/each}
 {#each groups as [name,ids]}
 <select aria-label={name} class:chosen={ids.includes($activeWorkspaceView)} value={ids.includes($activeWorkspaceView)?$activeWorkspaceView:""} onchange={e=>activeWorkspaceView.set(e.currentTarget.value)}>
 <option disabled value="">{name}</option>
 {#each ids as id}<option value={id}>{$_("tabs."+id)}</option>{/each}
 </select>
 {/each}
</nav>
<style>nav{display:flex;flex-wrap:wrap;background:var(--oa-docbar);border-bottom:1px solid var(--border-color);flex:none}
button,select{display:flex;gap:6px;align-items:center;font:inherit;font-size:12px;padding:8px 7px;background:var(--bg-surface);color:var(--text-primary);border:none;border-bottom:3px solid transparent;cursor:pointer;flex:1 1 98px;min-width:94px;width:98px}
.chosen,button:hover,select:hover{border-color:var(--amber);background:var(--oa-docbar)}select.chosen{flex-basis:144px}option{background:var(--bg-surface);color:var(--text-primary)}</style>