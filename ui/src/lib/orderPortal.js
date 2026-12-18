// Standalone customer copy. Expose only selected commercial fields, never the project JSON.
function h(value){
 return String(value??"").replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;").replaceAll("'","&#39;");
}
export function quoteDocument(project,title,ref,lines){
 const path=p=>p.length?"M"+p.map(q=>q.join(" ")).join("L")+"Z":"";
 const cards=lines.map(r=>{
 const geometry=r.parts.map(p=>'<path fill-rule="evenodd" stroke="#25343c" fill="'+(p.role==="Glazing"?"#c0deec":"#d6af7c")+'" d="'+h(path(p.path)+path(p.hole))+'"/>').join("");
 return '<section><svg viewBox="0 0 '+h(r.width)+' '+h(r.height)+'">'+geometry+'</svg><div><h2>'+h(r.mark)+'</h2>'+h(r.width)+' × '+h(r.height)+' mm · '+h(r.qty)+' stuks<p>'+h(r.option)+'</p><b>€ '+r.total.toFixed(2)+'</b></div></section>';
 }).join("");
 return '<!doctype html><html lang="nl"><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; script-src \'unsafe-inline\'; form-action \'none\'"><title>'+h(title)+'</title><style>body{max-width:800px;margin:5% auto;padding:24px;color:#213341;font:16px system-ui}section{display:flex;align-items:center;gap:40px;padding:24px 0;border-top:1px solid #ccc;break-inside:avoid}svg{width:35%;height:160px}input,select,button,textarea{padding:10px;font:inherit;max-width:90%;margin:5px}button{background:#154c50;color:white}h1{border-left:7px solid #e89a34;padding-left:16px}@media print{button{display:none}}</style><h1>'+h(title)+'</h1><p>'+h(project)+' · '+h(ref)+'</p>'+cards+'<h2>Totaal excl. btw € '+lines.reduce((s,r)=>s+r.total,0).toFixed(2)+'</h2><p>Controleer de buitenaanzichten en aantallen. Geef uw reactie en stuur het gedownloade bestand terug aan de opsteller.</p><input id="customer" placeholder="Naam" maxlength="120"><select id="decision"><option>Wijziging gevraagd</option><option>Akkoord</option></select><br><textarea id="note" placeholder="Opmerking" maxlength="2000"></textarea><br><button onclick="print()">Afdrukken</button><button id="reply">Reactie downloaden</button><script>document.getElementById("reply").onclick=()=>{const val=id=>document.getElementById(id).value.trim();if(!val("customer"))return alert("Vul uw naam in");const a=document.createElement("a");a.href=URL.createObjectURL(new Blob([JSON.stringify({ref:'+JSON.stringify(ref).replaceAll("<","\\u003c")+',name:val("customer"),decision:val("decision"),note:val("note"),time:new Date().toISOString()})],{type:"application/json"}));a.download="reactie.json";a.click()}</script></html>';
}
export function response(raw,ref){
 const r=JSON.parse(raw);
 if(!ref||r.ref!==ref||!["Akkoord","Wijziging gevraagd"].includes(r.decision)||typeof r.name!=="string"||!r.name.trim()||typeof r.note!=="string"||typeof r.time!=="string")throw Error("Reactie hoort niet bij deze offerte");
 return {ref,name:r.name.slice(0,120),note:r.note.slice(0,2000),decision:r.decision,time:r.time.slice(0,30)};
}