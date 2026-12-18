<script>
 import {currentKozijn,updateEdgeConfig} from "../../stores/kozijn.js";
 const key="ofs.edgeSets.v1", sides=["Links","Rechts","Boven","Onder"];
 let sets=[],side=0,name="",msg="";
 try{sets=JSON.parse(localStorage.getItem(key)||"[]")}catch{msg="Randsets niet leesbaar"}
 $: k=$currentKozijn;
 $: signature=JSON.stringify([k?.frame.material,k?.frame.frameWidth,k?.frame.frameDepth,k?.interior||false]);
 function store(next){
   try{localStorage.setItem(key,JSON.stringify(next));sets=next;msg="Opgeslagen op dit apparaat"}catch{msg="Opslaan mislukt"}
 }
 function save(){
   const {dtsArticle,sillFastener,slideLeft,extraLocks,hsStudy,timberDetail,...edge}=k.frame.edges[side];
   store([...sets,{name:name.trim(),signature,side,edge}]);name="";
 }
 async function apply(set){
   try{
    await updateEdgeConfig(side,{carrier:undefined,overig:[],parts:[],dagafwerking:undefined,inbouwdiepteMm:undefined,latten:undefined,spouwlat:undefined,sealType:undefined,...set.edge},k.id);
    msg="Rand toegepast · controleer de aansluiting";
   }catch(e){msg=String(e)}
 }
</script>
<details>
 <summary>Randsets</summary>
 {#if k?.frame.edges?.length}
 <p>{k.name} · bewaar de huidige rand met drager, folies en sponning. Dorpelbeslag blijft apart.</p>
 <select aria-label="Rand" bind:value={side}>{#each sides as s,i}<option value={i}>{s}</option>{/each}</select>
 <input placeholder="Naam randset" bind:value={name}/>
 <button disabled={!name.trim()||sets.some(s=>s.name===name.trim())} onclick={save}>Rand bewaren</button>
 {#each sets as set}
 <p>{set.name} · {sides[set.side]}
 <button title="Zelfde materiaal, maat en randsoort vereist" disabled={signature!==set.signature||Math.max(1,side)!==Math.max(1,set.side)} onclick={()=>apply(set)}>Toepassen</button>
 <button onclick={()=>store(sets.filter(s=>s!==set))}>Verwijderen</button></p>
 {/each}
 {:else}Selecteer eerst een projectkozijn.{/if}
 {msg}
</details>
<style>details{padding:10px;font-size:12px;overflow-wrap:anywhere}summary{cursor:pointer;font-weight:bold}button,input,select{margin:3px 0;max-width:100%;padding:5px}</style>
