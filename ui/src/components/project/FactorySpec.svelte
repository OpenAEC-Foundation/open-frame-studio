<script>
  import {processErrors,fileDigest} from "../../lib/partPlan.js";
  let {row,locked,register}=$props();
  let active=$state(false),copyHs=$state(false),reading=$state(false),error=$state("");
  let spec=$state({source:"",digest:"",stock:6000,kerf:3,price:0,hourly:0,minutes:0,maxMass:null,glassMass:null,otherMass:null});
  const hs=$derived(row.production?.hsInstallation);
  async function source(file){
    if(!file)return;
    reading=true;error="";
    try{
      spec.digest=await fileDigest(file);
      spec.source=file.name;
    }catch(e){error=String(e)}finally{reading=false}
  }
  export function loadSpec(old){
    if(!old){active=false;copyHs=false;return}
    const {hs,...rest}=old;
    spec=JSON.parse(JSON.stringify(rest));
    active=true;copyHs=false;
  }
  function submit(){
    const data={...spec,hs:copyHs&&hs?.installed?hs.input:null};
    error=active?processErrors(data).join(" "):"";
    if(!error)register(active?data:null);
  }
</script>
<label><input type="checkbox" bind:checked={active}/> Bron, zaagplan en tarieven toevoegen</label>
{#if active}
  <section>
    <label>Tekening / bron<input bind:value={spec.source} oninput={()=>spec.digest=""}/></label>
    <label>Bestand identificeren<input type="file" accept=".dwg,.dxf,.step,.stp,.pdf" disabled={reading} onchange={e=>source(e.currentTarget.files[0])}/></label>
    <small>De versie bewaart naam en SHA-256. Bewaar het bronbestand zelf bij de order. {spec.digest?.slice(0,16)}</small>
    <label>Staaflengte mm<input type="number" bind:value={spec.stock}/></label>
    <label>Zaagsnede mm<input type="number" bind:value={spec.kerf}/></label>
    <label>Profiel €/m<input type="number" bind:value={spec.price}/></label>
    <label>Arbeid €/uur<input type="number" bind:value={spec.hourly}/></label>
    <label>Minuten per stuk<input type="number" bind:value={spec.minutes}/></label>
    <small>Eigen projecteisen. Laat ongebruikte grenzen leeg.</small>
    <label>Max. Uw (W/m²K)<input type="number" bind:value={spec.maxUw}/></label>
    <label>Min. dagmaat (m²)<input type="number" bind:value={spec.minDay}/></label>
    <label>Min. ventilatie (dm³/s)<input type="number" bind:value={spec.minVent}/></label>
    <small>Optioneel voor de massatoets van het schuifdeel. Gebruik het werkelijke glasgewicht en de grens van de gekozen uitvoering.</small>
    <label>Glas kg/m²<input type="number" bind:value={spec.glassMass}/></label>
    <label>Raam en beslag kg<input type="number" bind:value={spec.otherMass}/></label>
    <label>Maximum kg<input type="number" bind:value={spec.maxMass}/></label>
    {#if hs?.installed&&hs.input.mount?.jig}
      <small><label><input type="checkbox" bind:checked={copyHs}/> Actuele beslagset met ordermal opslaan · {hs.input.mount.jig.reference}</label></small>
    {/if}
  </section>
{/if}
{#if error}<p role="alert">{error}</p>{/if}
<button disabled={locked||reading} onclick={submit}>Versie toevoegen</button>
<style>
  section{display:flex;flex-wrap:wrap;gap:12px;padding:12px;background:var(--bg-surface-alt);width:100%}
  small{width:100%;font-size:12px}
  input:not([type=checkbox]){display:block;width:220px;padding:7px;margin-top:4px;background:var(--bg-surface);color:inherit;border:1px solid var(--border-subtle)}
  input[type=number]{width:120px}
  button{font:inherit;background:var(--amber);color:#201705;padding:8px 12px;border:0;border-radius:4px;cursor:pointer}
</style>