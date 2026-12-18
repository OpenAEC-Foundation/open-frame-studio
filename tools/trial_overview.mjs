// Standalone inspection document built from the same batches as the order JSON.
import {writeFileSync} from "node:fs";
const escape=s=>String(s).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;");
function member(b){
  const s=b.setup,[l,h,t]=s.size;
  const poly=points=>points.map(([u,v])=>[u,h-v].join(",")).join(" ");
  const band=([lo,hi],fill)=>`<rect x="${lo}" width="${Math.max(.5,hi-lo)}" height="${h}" fill="${fill}"/>`;
  const label=b.geometryOnly?"Kunststof · alleen geometrie":b.moving?"Schuivend · beslagstudie":b.joinery?(b.joinery.host?"Pengaten":"Pennen")+" · buitensponning":"Profielbewerkingen open";
  return `<tr><td><strong>${escape(b.id)}</strong><br>${escape(b.role)} · ${s.mitre?"45°":"90°"}</td>
    <td>${l} × ${h} × ${t}<br><small>Netto zaaglijst ${b.net}</small></td>
    <td><svg role="img" aria-label="Bovenaanzicht in lokale U- en V-assen" viewBox="-4 -4 ${l+8} ${h+8}">
      <polygon points="${poly(s.contour)}" fill="#d2dde1" stroke="#516570" stroke-width="2"/>
      ${s.zones.map(z=>band(z,"#07766c")).join("")}
      ${s.steps.filter(op=>op.phase!=="langs").map(op=>op.footprint?`<polygon points="${poly(op.footprint)}" fill="#db661c"/>`:band(op.interval,"#db661c")).join("")}
    </svg><small>Klemzones ${s.zones.map(z=>z.join("–")).join(" en ")} · ${s.steps.length} bewerkingen</small></td>
    <td>${label}${b.shortage?`<br><b style="color:#ac3114">Zaagtekort ${b.shortage} mm</b>`:""}</td></tr>`;
}
export function overview(dir,lines){
  const sections=lines.map(batch=>`<section><h2>${escape(batch.mark)} · ${escape(batch.model.name)}</h2>
    <p>Schuifdeel ${batch.direction==="L"?"links":"rechts"} · aanslag ${batch.billets[0].setup.stop} · maten in mm</p>
    <table><thead><tr><th>Artikel</th><th>Basis × zicht × diep</th><th>U vanaf aanslag · per regel geschaald</th><th>Beoordeling</th></tr></thead>
    <tbody>${batch.billets.map(member).join("")}</tbody></table>
    <details><summary>Open punten (${batch.holds.length})</summary><ul>${batch.holds.map(v=>"<li>"+escape(v)+"</li>").join("")}</ul></details></section>`).join("");
  writeFileSync(dir+"Proefopstellingen.html",`<!doctype html><html lang="nl"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
  <title>OFS · Proefopstellingen</title>
  <style>body{font:15px/1.45 system-ui;color:#162f3c;background:#eef3f4;margin:3vw auto;max-width:1180px;padding:0 12px}
  section,header{background:white;border-radius:12px;padding:1.6em;margin-bottom:20px;overflow:auto}
  table{border-collapse:collapse;min-width:800px;width:100%}td,th{text-align:left;padding:.65em;border-bottom:1px solid #d5dfe6}
  td:nth-child(3){width:40%}h1,h2{margin:0}small{color:#516570}svg{width:100%;display:block;margin-bottom:4px}summary{cursor:pointer;padding-top:1em}
  @media print{body{margin:0;font-size:10px}section{break-before:page;overflow:visible}table{min-width:0}tr{break-inside:avoid}header{break-after:avoid}}</style>
  <header><strong>OPEN FRAME STUDIO · WERKVOORBEREIDING</strong><h1>144 digitale proefopstellingen</h1>
  <p>Geen productievrijgave. De modellen P1–P4 betreffen hout. P5 en P6 zijn kunststof en uitgesloten van de houtlijnen.</p>
  <p><b style="color:#07766c">Groen</b> toont twee klemzones met marge. <b style="color:#b14d10">Oranje</b> toont het bereik langs U of het snijvlak van de groef met het verstek. De basismaat is zonder pennen. De langsprofilering vraagt een afzonderlijke opspanning en is buiten de klemproef gehouden. De proef omvat geen machinebewegingen of botsingssimulatie.</p></header>${sections}</html>`);
}
