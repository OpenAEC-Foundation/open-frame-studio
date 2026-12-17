<script>
  import {onMount} from "svelte";
  import {encodeLabel,labelRows} from "../../lib/barcode.js";
  export let rows,close;
  let dialog,parts=false,items=labelRows(rows,false);
  onMount(()=>dialog.showModal());
  const key="ofs.label.v1";
  let library=JSON.parse(localStorage.getItem(key)||"[]"),name="",error="";
  let cfg={roll:false,width:90,height:38,margin:12,gap:1,font:10,bar:16,caption:true,human:true,logo:"",align:"center",top:false};
  function save(){
    const next=[...library.filter(x=>x.name!==name),{name,cfg:{...cfg}}];
    try{localStorage.setItem(key,JSON.stringify(next));library=next;error=""}catch{error="Opslaan mislukt · controleer logogrootte"}
  }
  function upload(e){
    const file=e.target.files[0];if(!file)return;
    if(file.size>300000||!["image/png","image/jpeg"].includes(file.type)){error="Gebruik PNG of JPEG tot 300 kB";return}
    const reader=new FileReader();reader.onload=()=>cfg.logo=reader.result;reader.readAsDataURL(file);
  }
  $: usable=Math.min(110,cfg.width-4);
  $: columns=cfg.roll?1:Math.floor((210-2*cfg.margin+cfg.gap)/(cfg.width+cfg.gap));
  $: perPage=cfg.roll?1:columns*Math.floor((297-2*cfg.margin+cfg.gap)/(cfg.height+cfg.gap));
  $: fits=columns>0&&perPage>0&&cfg.height>=cfg.bar+3+(Number(cfg.caption)+Number(cfg.human))*cfg.font*.45+(cfg.logo?6:0)&&
    ["width","height","gap","font","margin","bar"].every(k=>Number.isFinite(cfg[k])&&cfg[k]>=0)&&cfg.font>=5&&cfg.bar>=6&&cfg.width>=20;
  $: encoded=items.map(i=>({...i,bars:encodeLabel(i.code,usable)}));
  $: valid=fits&&encoded.every(i=>Number.isInteger(i.copies)&&i.copies>=0&&i.copies<=100&&(!i.copies||i.bars));
  $: total=valid?encoded.reduce((n,i)=>n+i.copies,0):0;
  function print(){
    const frame=document.createElement("iframe");
    frame.style="position:fixed;left:-200vw;top:0;width:210mm;height:297mm";
    document.body.append(frame);
    const doc=frame.contentDocument;
    const size=cfg.roll?cfg.width+"mm "+cfg.height+"mm":"A4";
    doc.head.innerHTML="<style>@page{size:"+size+";margin:"+(cfg.roll?0:cfg.margin)+"mm}body{margin:0}main{display:grid;grid-template-columns:repeat("+columns+","+cfg.width+"mm);gap:"+cfg.gap+"mm}main+main{break-before:page}article{display:flex;flex-direction:column;justify-content:center;overflow:hidden;font-family:Arial;background:white;color:black}span{max-width:96%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}</style>";
    let count=0,sheet;
    for(const node of dialog.querySelectorAll("article")){
      for(let n=0;n<Number(node.dataset.copies);n++){
        if(count++%perPage===0){sheet=doc.createElement("main");doc.body.append(sheet)}
        sheet.append(node.cloneNode(true));
      }
    }
    const win=frame.contentWindow;
    win.onafterprint=()=>setTimeout(()=>frame.remove(),0);
    win.focus();
    Promise.all([...doc.images].map(i=>i.decode().catch(()=>{}))).then(()=>win.print());
  }
</script>
<dialog bind:this={dialog} onclose={close}>
  <header><strong>Barcodes · Code 128</strong>
    <select aria-label="Etiketten per" onchange={e=>{parts=e.currentTarget.value==="parts";items=labelRows(rows,parts)}}>
      <option value="frames">Per kozijnmerk</option><option value="parts" disabled={rows.some(r=>!r.production)}>Per zaagdeel</option>
    </select>
    <button disabled={!total} onclick={print}>Afdrukken ({total})</button>
    <button onclick={()=>dialog.close()}>Sluiten</button>
  </header>
  <details open><summary>Etiketindeling · {cfg.roll?"Rol":columns+" kolommen op A4"}</summary>
    <div class="editor">
    <select aria-label="Sjablonen" onchange={e=>{const t=library[e.target.value];if(t){cfg={...t.cfg};name=t.name}}}><option value="">Sjablonen</option>{#each library as t,i}<option value={i}>{t.name}</option>{/each}</select>
    <input placeholder="Naam sjabloon" bind:value={name}/><button onclick={save} disabled={!name.trim()||!fits}>Bewaar</button>
    <label><input type="checkbox" bind:checked={cfg.roll}/>Labelprinter</label>
    {#each [["width","Breedte"],["height","Hoogte"],["margin","Marge A4"],["gap","Tussenruimte A4"],["bar","Barcodehoogte"],["font","Letter (pt)"]] as [k,label]}
    <label>{label}<input type="number" min="0" step="0.5" value={cfg[k]} onchange={e=>cfg[k]=e.target.valueAsNumber}/></label>{/each}
    <select aria-label="Uitlijning" bind:value={cfg.align}><option value="center">Midden</option><option value="flex-start">Links</option><option value="flex-end">Rechts</option></select>
    <label><input type="checkbox" bind:checked={cfg.top}/>Barcode boven</label>
    <label><input type="checkbox" bind:checked={cfg.caption}/>Omschrijving</label>
    <label><input type="checkbox" bind:checked={cfg.human}/>Code</label>
    <label>Logo<input type="file" accept="image/png,image/jpeg" onchange={upload}/></label>
    {#if cfg.logo}<button onclick={()=>cfg.logo=""}>Wis logo</button>{/if}
    </div>
  </details>
  <p>{error} {fits?"Maten in mm · print op 100%. Aantal 0 slaat een regel over.":"Pas de indeling aan. De inhoud of het etiket past niet."}</p>
  {#each encoded as item,i}
    <section>
      <label>Code <input bind:value={items[i].code}/></label>
      <label>Aantal <input type="number" min="0" max="100" bind:value={items[i].copies}/></label>
      {#if item.bars}
        <article data-copies={item.copies} style:width={cfg.width+"mm"} style:height={cfg.height+"mm"} style:font-size={cfg.font+"pt"} style:align-items={cfg.align}>
          {#if cfg.logo}<img src={cfg.logo} alt="" style="height:6mm;max-width:95%;object-fit:contain"/>{/if}
          {#if cfg.caption}
          <span>{item.title}</span>{/if}
          <svg style:order={cfg.top?-1:0} style:width={usable+"mm"} style:height={cfg.bar+"mm"} viewBox={"0 0 "+item.bars.width+" 40"} preserveAspectRatio="none" aria-label={item.code}><path d={item.bars.path} fill="black"/></svg>
          {#if cfg.human}<b>{item.code}</b>{/if}
        </article>
      {:else}<span>Vergroot de breedte of gebruik een korte code met standaard ASCII-tekens.</span>{/if}
    </section>
  {/each}
</dialog>
<style>
 .editor{display:flex;flex-wrap:wrap;gap:8px;align-items:end}.editor input[type=number]{width:75px}.editor input[type=checkbox]{display:inline}dialog input,dialog button,dialog select{background:white;color:#243347}
 dialog{width:min(760px,88vw);max-height:80vh;padding:0 16px 16px;border:0;border-radius:8px;color:#213345;background:white}
 dialog::backdrop{background:#10203088}
 header,section{display:flex;flex-wrap:wrap;gap:14px;align-items:center;padding:12px 0;border-bottom:1px solid #ccc}
 header{position:sticky;top:0;background:white;justify-content:space-between}
 input,button,select{display:block;color:#173248;background:white;border:1px solid #9aabba;padding:6px;border-radius:4px}
 button{cursor:pointer}button:disabled{opacity:.5}
 article{display:flex;flex-direction:column;justify-content:center;outline:1px dashed #999;text-align:center;overflow:hidden;margin-left:auto}
 article span{max-width:96%;white-space:nowrap;text-overflow:ellipsis;overflow:hidden}
 svg{width:100%;height:52px}b{white-space:pre;font-family:monospace}
</style>
