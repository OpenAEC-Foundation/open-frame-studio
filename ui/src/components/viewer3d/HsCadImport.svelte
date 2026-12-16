<script>
  import {onDestroy} from "svelte";
  import {settings,mapCad} from "../../lib/hsCad.js";
  let {study,onimport,disabled}=$props();
  let doc=$state.raw(null),options=$state(null),fileName=$state(""),digest=$state("");
  let running=$state(false),error=$state(""),worker,timer,seq=0;
  function cancel(){
    seq++;
    clearTimeout(timer);
    worker?.terminate();
    worker=null;
    running=false;
  }
  onDestroy(cancel);
  async function load(file){
    cancel();
    error="";doc=null;options=null;
    if(!file)return;
    const run=seq;
    fileName=file.name;digest="";
    if(!file.size||file.size>64*1024*1024){error="Kies een gevuld CAD-bestand tot 64 MB.";return}
    running=true;
    try{
      const bytes=new Uint8Array(await file.arrayBuffer());
      const sum=await crypto.subtle.digest("SHA-256",bytes);
      if(run!==seq)return;
      digest=Array.from(new Uint8Array(sum),v=>v.toString(16).padStart(2,"0")).join("");
      worker=new Worker(new URL("../../lib/hsCad.worker.js",import.meta.url),{type:"module"});
      worker.onmessage=({data})=>{
        if(run!==seq)return;
        cancel();
        if(data.error){error=data.error;return}
        options=settings(data.doc,study.input.fb,study.installed);
        doc=data.doc;
      };
      worker.onerror=e=>{if(run===seq){error=e.message||"CAD-lezer kon niet starten.";cancel()}};
      timer=setTimeout(()=>{error="Lezen duurt langer dan 90 seconden. Selecteer een kleiner detail.";cancel()},90000);
      worker.postMessage({ext:file.name.split(".").at(-1).toLowerCase(),bytes},[bytes.buffer]);
    }catch(e){if(run===seq){error=String(e);cancel()}}
  }
  const parsed=$derived.by(()=>{
    if(!doc||!options)return {};
    try{return {data:mapCad(doc,options,study)}}catch(e){return {warning:e.message}}
  });
  const result=$derived(parsed.data);
  const complete=$derived(result&&result.axes.length===4&&result.pockets.length>0&&result.drills.length>0);
  function changeScale(scale){
    const settingsForPrevious=settings({...doc,scale:options.scale},study.input.fb);
    options.scale=scale;
    const defaults=settings({...doc,scale},study.input.fb);
    for(const [name,layer] of Object.entries(options.layers)){
      // A manual depth is already in mm. Recompute only the CAD defaults.
      if(layer.depth===settingsForPrevious.layers[name].depth){
        layer.depth=defaults.layers[name].depth;
      }
    }
  }
  const lockOnly=$derived(result?.lock&&!result.contours&&!result.axes.length&&!result.pockets.length&&!result.drills.length);
  function transfer(){
    const ref=fileName.replace(/[\x00-\x1f]/g,"").slice(0,44)+" #"+digest;
    onimport(result,ref,complete,lockOnly);
    doc=null;options=null;
  }
</script>

<section>
  <div class="top">
    <strong>CAD van leverancier</strong>
    <label>DWG · DXF · STEP · STP
      <input type="file" accept=".dwg,.dxf,.step,.stp" {disabled} onchange={e=>{load(e.target.files[0]);e.target.value=""}}/>
    </label>
    <span>FB {study.input.fb} · stijl {study.installed.stile} × {study.installed.depth} mm</span>
  </div>
  {#if running}Lokaal inlezen… <button type="button" onclick={cancel}>Annuleren</button>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if doc}
    <small title={digest}>{fileName} · SHA-256 {digest.slice(0,16)} · {doc.rows.length} objecten · {doc.skipped} overgeslagen · alleen herkende geometrie</small>
    <div class="top">
      {#if doc.bodies}
        {#if options.auto}<small>Startkeuze uit profiel en groefeinden. Controleer sluitkant en binnenzijde.</small>{/if}
        <label>STEP-onderdeel met groeven
          <select bind:value={options.body}>
            {#each doc.bodies as b,i}<option value={i}>#{i+1} · {b[1].map((v,j)=>+(v-b[0][j]).toFixed(3)).join(" × ")}</option>{/each}
          </select>
        </label>
        <label>Lengte / dwars / diepte
          <select bind:value={options.orientation}>
            {#each ["012","021","102","120","201","210"] as order}<option value={order}>{order.split("").map(i=>"XYZ"[i]).join(" / ")}</option>{/each}
          </select>
        </label>
        <label>Wieldiameter
          <select bind:value={options.wheel}>
            <option value={0}>Alle buitencilinders</option>
            {#each [...new Set(doc.rows.filter(r=>!r.inner && r.axis===Number(options.orientation[1])).map(r=>2*r.r))] as diameter}
              <option value={diameter}>Ø {diameter} mm</option>
            {/each}
          </select>
        </label>
        <label><input type="checkbox" bind:checked={options.top}/> Vanaf bovenvlak</label>
      {:else}
        <label>Eenheid
          <select bind:value={()=>options.scale,changeScale}>
            <option value={null}>Kies eenheid</option>
            {#each [[1,"mm"],[10,"cm"],[1000,"m"],[25.4,"inch"],[304.8,"voet"]] as u}<option value={u[0]}>{u[1]}</option>{/each}
            {#if doc.scale&&![1,10,1000,25.4,304.8].includes(doc.scale)}<option value={doc.scale}>{doc.scale} mm</option>{/if}
          </select>
        </label>
        <label>Nulpunt X<input type="number" step="any" bind:value={options.origin}/></label>
        <label>Hartlijn Y<input type="number" step="any" bind:value={options.center}/></label>
        <label>Hoek °<input type="number" step="any" bind:value={options.angle}/></label>
      {/if}
      <label><input type="checkbox" bind:checked={options.reverse}/> Lengte omkeren</label>
      <label><input type="checkbox" bind:checked={options.flip}/> Dwarsrichting omkeren</label>
    </div>
    {#if !doc.bodies}
      <div class="layers">
        {#each Object.keys(options.layers) as name}
          {@const layer=options.layers[name]}
          <div class="top">
            <label>{name} ({layer.count})
              <select bind:value={layer.role}>
                <option value="">Overslaan</option><option value="axes">Wielassen</option><option value="drills">Boringen</option><option value="pockets">Groeven</option>
                <option value="origin">Montagepunt sluitkant</option><option value="end">Eindpunt vleugel</option>
                <option value="gh">Greephart</option><option value="lock">Slotkast</option><option value="contours">Vrije contour</option>
              </select>
            </label>
            {#if ["drills","pockets","contours","lock"].includes(layer.role)}
              <label>Totale diepte mm<input type="number" step="any" bind:value={layer.depth}/></label>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
    {#if parsed.warning}<p role="alert">{parsed.warning}</p>{/if}
    {#if result}
      <svg viewBox="0 0 960 98" aria-label="Voorbeeld onderzijde vanaf sluitkant">
        <rect x="10" y="12" width="940" height="74" fill="white" stroke="#64748b"/>
        {#each result.pockets as p}<rect x={10+p[0]*940/study.input.fb} y={49-p[2]*37/study.installed.depth} width={p[1]*940/study.input.fb} height={p[2]*74/study.installed.depth} fill="#b3dee0"/>{/each}
        {#each result.contours??[] as cut}
          <polygon points={cut.points.map(([x,z])=>[10+x*940/study.input.fb,49-z*74/study.installed.depth].join(",")).join(" ")} fill="#da893c"/>
        {/each}
        {#each result.axes as x}<path d={"M"+(10+x*940/study.input.fb)+" 10v78"} stroke="#16465a" stroke-width="2"/>{/each}
        {#each result.drills as b}<circle cx={10+b[0]*940/study.input.fb} cy={49-b[1]*74/study.installed.depth} r="4" fill="#c45213"/>{/each}
      </svg>
      {#if result.datum}<div>Automatisch nulpunt X/Y {result.datum[0]} / {result.datum[1]} · richting {result.datum[2]}° · CAD-punten hebben voorrang</div>{/if}
      {#if result.lock}<div>{result.disc?"Schijffrees Ø200 · ":""}Slotkast B × L × D {result.lock.slice(0,3).join(" × ")} · hart t.o.v. greephart {result.lock[3]} mm</div>{/if}
      {#each result.contours??[] as cut,i}<div>F{i+1} · {cut.points.length} hoekpunten · diep {cut.depth}</div>{/each}
      <div>Wielassen vanaf sluitkant · {result.axes.join(" / ")||"ontbreken"} mm</div>
      {#each result.pockets as p}<div>Groef vanaf {p[0]} · {p[1]} × {p[2]} · diep {p[3]}</div>{/each}
      {#each result.drills as b}<span>Ø{b[2]} · X {b[0]} · Z {b[1]} · diep {b[3]}　</span>{/each}
      <small>Controleer nulpunt, aantallen en dieptes met de ordertekening. Ook andere cilinders kunnen als wiel zijn herkend. {lockOnly?"De wagenmal blijft behouden.":"Overnemen vervangt het huidige malformulier."} De maten blijven controleplichtig.</small>
      <button class="take" type="button" disabled={disabled||result.drills.length>10} onclick={transfer}>{lockOnly?(study.input.system==="gu"?"Slotkast invullen":"Slotkast toetsen"):complete?"Overnemen in pui":"Deelgegevens overnemen en aanvullen"}</button>
    {/if}
  {/if}
</section>
<style>
  section{margin:0 20px 12px;padding:12px;background:#edf5f5;border:1px solid #bdd5d8;border-radius:6px;color:#21374a}
  .top{display:flex;align-items:center;gap:14px;flex-wrap:wrap;margin:5px 0}
  .layers{overflow:auto;max-height:180px} label,span,small{font-size:12px}
  button,input,select{background:white;border:1px solid #becbd4;color:#21374a;padding:5px;border-radius:5px;margin-left:6px}
  input[type=number]{width:80px}small{display:block;margin:8px 0} p{color:#8f4311}
  button{cursor:pointer}.take{background:#086f74;color:white;padding:8px 12px}svg{width:100%;margin:8px auto}
</style>