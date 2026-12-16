<script>
  import {onMount} from "svelte";
  import {encodeLabel,labelRows} from "../../lib/barcode.js";
  export let rows,close;
  let dialog,parts=false,items=labelRows(rows,false);
  onMount(()=>dialog.showModal());
  $: encoded=items.map(i=>({...i,bars:encodeLabel(i.code)}));
  $: valid=encoded.every(i=>Number.isInteger(i.copies)&&i.copies>=0&&i.copies<=100&&(!i.copies||i.bars));
  $: total=valid?encoded.reduce((n,i)=>n+i.copies,0):0;
  function print(){
    const frame=document.createElement("iframe");
    frame.style="position:fixed;left:-200vw;top:0;width:210mm;height:297mm";
    document.body.append(frame);
    const doc=frame.contentDocument;
    doc.head.innerHTML="<style>@page{size:A4;margin:12mm}body{margin:0;color:black;font:10pt Arial}article{display:inline-flex;vertical-align:top;align-items:center;justify-content:center;flex-direction:column;width:90mm;height:38mm;break-inside:avoid;outline:1px dashed #ccc}svg{width:68mm;height:16mm}span{max-width:84mm;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}b{white-space:pre;font:12pt monospace}</style>";
    for(const node of dialog.querySelectorAll("article")){
      for(let n=0;n<Number(node.dataset.copies);n++)doc.body.append(node.cloneNode(true));
    }
    const win=frame.contentWindow;
    win.onafterprint=()=>setTimeout(()=>frame.remove(),0);
    win.focus();
    win.print();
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
  <p>A4 · 90 × 38 mm · print op 100%. Aantal 0 slaat een regel over. Codes wijzigen alleen op het etiket.</p>
  {#each encoded as item,i}
    <section>
      <label>Code <input bind:value={items[i].code}/></label>
      <label>Aantal <input type="number" min="0" max="100" bind:value={items[i].copies}/></label>
      {#if item.bars}
        <article data-copies={item.copies}>
          <span>{item.title}</span>
          <svg viewBox={"0 0 "+item.bars.width+" 40"} preserveAspectRatio="none" aria-label={item.code}><path d={item.bars.path} fill="black"/></svg>
          <b>{item.code}</b>
        </article>
      {:else}<span>Gebruik een korte code met standaard ASCII-tekens.</span>{/if}
    </section>
  {/each}
</dialog>
<style>
 dialog{width:min(760px,88vw);max-height:80vh;padding:0 16px 16px;border:0;border-radius:8px;color:#213345;background:white}
 dialog::backdrop{background:#10203088}
 header,section{display:flex;flex-wrap:wrap;gap:14px;align-items:center;padding:12px 0;border-bottom:1px solid #ccc}
 header{position:sticky;top:0;background:white;justify-content:space-between}
 input,button,select{display:block;color:#173248;background:white;border:1px solid #9aabba;padding:6px;border-radius:4px}
 button{cursor:pointer}button:disabled{opacity:.5}
 article{display:grid;width:305px;text-align:center;overflow:hidden;margin-left:auto}
 article span{white-space:nowrap;text-overflow:ellipsis;overflow:hidden}
 svg{width:100%;height:52px}b{white-space:pre;font:14px monospace}
</style>
