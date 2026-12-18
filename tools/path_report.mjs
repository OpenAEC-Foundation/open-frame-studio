import {writeFileSync} from "node:fs";
const esc=s=>String(s).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;");
function detail(item,sim){
  const j=item.joinery.params,w=j.tenonFace,h=j.tenonThick,g=j.fitGap,b=sim.cornerBevel,r=item.mill.tool.diameter/2;
  const depth=item.mill.paths.at(-1).passes.at(-1).level;
  return `<div><figure><figcaption>Doorsnede pen en gat · nominale passing</figcaption>
  <svg viewBox="-2 -2 ${w+4} ${h+4}" role="img" aria-label="Afgeschuinde pen in afgerond gat">
  <rect x="0" y="${-g/2}" width="${w}" height="${h+g}" rx="${r}" fill="#f3a34b" stroke="#984816" stroke-width=".14"/>
  <polygon points="${b},0 ${w-b},0 ${w},${b} ${w},${h-b} ${w-b},${h} ${b},${h} 0,${h-b} 0,${b}" fill="#a2d8d1" stroke="#16534c" stroke-width=".10"/>
  </svg><small>Gatradius ${r} mm · afschuining ${b} mm · passing op maat, sterkte open</small></figure>
  <figure><figcaption>Houder bij diepste sponninglaag</figcaption>
  <svg viewBox="-60 -115 120 160" role="img" aria-label="Zijaanzicht frees en houder">
  <rect x="-58" width="116" height="42" fill="#c6d1d9"/>
  <path d="M-15 0V${depth}H15V0" fill="#fff"/>
  <rect x="${-sim.holderD/2}" y="${depth-sim.stickout-sim.holderL}" width="${sim.holderD}" height="${sim.holderL}" fill="#315699"/>
  <rect x="${-r}" y="${depth-sim.stickout}" width="${2*r}" height="${sim.stickout}" fill="#067469"/>
  <path d="M-55 ${-sim.approach}H55" stroke="#ad4812" stroke-width="2" stroke-dasharray="4 2"/>
  </svg><small>Vrij vlak op ${sim.approach} mm · uitsteek ${sim.stickout} mm · schematisch</small></figure></div>`;
}
function drawing(p,d){
  const axis="UVW".indexOf(p.face[0]),[lo,hi]=p.box;
  const [x,y]=[0,1,2].filter(k=>k!==axis).sort((a,b)=>hi[b]-lo[b]-hi[a]+lo[a]);
  const w=hi[x]-lo[x],h=hi[y]-lo[y];
  const last=p.passes.at(-1);
  const traces=[last.points,last.perimeter].map(points=>points.map(v=>[v[x]-lo[x],hi[y]-v[y]].join(",")).join(" "));
  const scale=w>400?1:.2;
  return `<figure class="${p.phase}"><figcaption>${esc(p.label)} · ${p.face} · ${p.passes.length} lagen</figcaption>
  <svg role="img" aria-label="Baan op ${p.face}" viewBox="-1 -1 ${w+2} ${h+2}">
  <rect width="${w}" height="${h}" fill="#f3a34b"/>
  <svg viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" overflow="hidden">
  ${traces.map(points=>`<polyline points="${points}" fill="none" stroke="#92cec2" stroke-width="${d}" stroke-linejoin="round" stroke-linecap="round"/>`).join("")}
  ${traces.map(points=>`<polyline points="${points}" fill="none" stroke="#004d47" stroke-width="${scale}"/>`).join("")}</svg></svg>
  <small>${"UVW"[x]} × ${"UVW"[y]} · ${+w.toFixed(3)} × ${+h.toFixed(3)} mm · diepte ${p.passes.at(-1).level} mm · hoekrest ${p.finish.remainingArea.toFixed(2)} mm²</small></figure>`;
}
export function pathReport(dir,lines){
  const table=["Merk;Machine;Artikel;Fase;Vlak;Bewerking;Diameter mm;Lagen;Punten;Binnenhoeken;Hoekrest mm2;Afstand mm;Vrijgave"];
  const motionRows=["Merk;Machine;Artikel;Inlopen;Terugtrekkingen;Verplaatsingen;Segmenten;Kleinste afstand mm;Conflicten;Vrijgave"];
  const sections=[];
  for(const batch of lines)for(const item of batch.billets.filter(v=>v.mill)){
    const {paths,clamps,tool,motion}=item.mill;
    motionRows.push([batch.mark,batch.model.name,item.id,motion.entries,motion.entries,motion.links,motion.segments,motion.minGap,motion.hitCount,"NEE"].join(";"));
    for(const p of paths)table.push([batch.mark,batch.model.name,item.id,p.phase,p.face,p.label,tool.diameter,p.passes.length,
      p.passes.reduce((sum,c)=>sum+c.points.length+c.perimeter.length+c.reliefs.length*2,0),p.finish.corners,p.finish.remainingArea,p.minGap,"NEE"].join(";"));
    const [l,h]=item.setup.size;
    const path=paths.at(-1).passes[0].points.map(([u,v])=>[u,h-v].join(",")).join(" ");
    sections.push(`<details data-mark="${batch.mark}" data-line="${batch.model.family}"><summary>${esc(item.id)} · ${esc(batch.model.name)} · ${paths.length} vlakken</summary>
      <p>${motion.entries} inlopen en terugtrekkingen · ${motion.links} verplaatsingen · kleinste afstand ${motion.minGap} mm · ${motion.hitCount} afstandsconflicten</p>
      ${detail(item,motion)}
      ${motion.changes.map(c=>`<p><b>${esc(c.id)} · ${c.kind}</b> · ${c.from} → ${c.to} · parkeren ${c.retract[1].join(" / ")} · hervatten ${c.resume?.[0].join(" / ")??"handmatig"}</p>`).join("")}
      ${motion.stops?`<figure><figcaption>Gestopte sponning · hoek na frezen en na steken</figcaption>
        <svg viewBox="0 0 220 86" role="img" aria-label="Oranje restmateriaal bij de gefreesde binnenhoek verdwijnt na haaks steken">
        <path fill="#d3dfe5" d="M0 0H100V86H0Z M120 0H220V86H120Z"/>
        <path fill="#e9913b" d="M20 16H100V86H20Z"/>
        <path fill="white" d="M20 86V56A40 40 0 0 1 60 16H100V86Z M140 86V16H220V86Z"/>
        <path fill="none" stroke="#14685c" stroke-dasharray="3 2" d="M140 16h40v40h-40Z"/>
        </svg><small>Proefbeitel ${motion.stops[0].edge} mm · per hoek ${motion.stops[0].volume} mm³ verwijderen · controle op werkbank vereist</small></figure>`:""}
      <p>Klemmen op ${clamps[0].face} · ${clamps.map(c=>"U "+c.u.join("–")+" / V "+c.v.join("–")).join(" en ")} mm</p>
      <svg role="img" aria-label="Langsopspanning in U en V" viewBox="0 0 ${l} ${h}">
        <rect width="${l}" height="${h}" fill="#d7dee2"/>
        ${clamps.map(c=>`<rect x="${c.u[0]}" y="${h-c.v[1]}" width="${c.u[1]-c.u[0]}" height="${c.v[1]-c.v[0]}" fill="#315699"/>`).join("")}
        <polyline points="${path}" fill="none" stroke="#067469" stroke-width="${tool.diameter}" stroke-linecap="round" stroke-linejoin="round"/>
      </svg><div>${paths.map(p=>drawing(p,tool.diameter)).join("")}</div></details>`);
  }
  writeFileSync(dir+"Bewegingscontrole.csv","\ufeff"+motionRows.join("\r\n"));
  writeFileSync(dir+"Freesvlakken.csv","\ufeff"+table.join("\r\n"));
  writeFileSync(dir+"Freesbanen.html",`<!doctype html><html lang="nl"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
  <title>OFS · Langsopspanning en profielbanen</title><style>
  body{margin:3vw auto;background:#edf2f4;color:#12333d;font:16px/1.5 system-ui;max-width:1120px;padding:0 12px}
  h1{line-height:1.15}details,header{background:white;border-radius:12px;padding:18px;margin:12px 0}
  summary,select{cursor:pointer;font-weight:650}select{font:inherit;padding:5px;border-radius:5px;margin:0 15px 0 5px}
  div{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:16px}figure{padding:10px;margin:0;background:#f4f7f8}
  figcaption{font-size:14px;font-weight:650}svg{display:block;width:100%;margin:12px 0}figure>svg{height:110px}svg svg{margin:0}
  figure.langs{grid-column:1/-1}figure.langs svg{height:auto}small{color:#455868}
  </style><header><b>OPEN FRAME STUDIO · MAATPROEF</b><h1>Langsopspanning en freesbanen</h1>
  <p>64 opstellingen · 512 freesvlakken · geen productievrijgave. De projectie toont de laatste laag in het lokale vlak. De tekeningen hebben verschillende schalen.</p>
  <p>Blauw geeft de klemmen aan. De donkergroene lijn is het freeshart, lichtgroen de bestreken oppervlakte en oranje het resterende materiaal binnen het rechthoekige doelvlak. Bij de pen toont de doorsnede de afschuining apart van de vijf wangvlakken. Controleer sterkte, passing, nabewerking en wissels van opstelling afzonderlijk.</p>
  <label>Merk<select id="mark"><option value="">Alle</option><option>P1</option><option>P2</option><option>P3</option><option>P4</option></select></label>
  <label>Lijn<select id="line"><option value="">Beide</option><option value="bos">Bos</option><option value="nexus">WEINIG</option></select></label>
  </header>${sections.join("")}
  <script>const rows=document.querySelectorAll("details");rows[0].open=true;
  const filter=()=>{for(const r of rows)r.hidden=[...document.querySelectorAll("select")].some(s=>s.value&&s.value!==r.dataset[s.id])};
  document.addEventListener("change",filter)</script></html>`);
}
