export const emptyWorkshop = () => ({
  version: 0, revisions: [], planned: {}, batches: [], libraries: [], assignments: {}, checks: {},
});
export const uid = () => crypto.randomUUID();
const groups = {
  cutList:"Zaagstuk", glassList:"Glas", panelList:"Paneel", hardwareList:"Beslag",
  dividerJoints:"Verbinding", archJoints:"Boogverbinding", carvingList:"Snijwerk",
  trimList:"Sierdeel", roedeList:"Roede", glaslatList:"Glaslat", gasketList:"Dichting",
  aansluitingList:"Aansluiting"
};
const stringify = value => JSON.stringify(value ?? null, (_,v) => {
  if (typeof v === "number") return Math.round(v*10000)/10000;
  if (!v || typeof v !== "object" || Array.isArray(v)) return v;
  return Object.fromEntries(Object.keys(v).sort().map(key => [key,v[key]]));
});

// Part codes contain the editable mark. Strip that prefix from identifiers
// only, never from article descriptions or profile names.
export function capture(rows, profiles = []) {
  const catalog = new Map(profiles.map(p => [p.id,p]));
  return Object.fromEntries(rows.map(({k,production:p}) => {
    if (!p) throw Error("Productielijst ontbreekt");
    const f = k.frame;
    const leafIds = node => node.kind==="split" ? node.children.flatMap(c=>leafIds(c.node)) : [node.id];
    const cells = k.layout ? leafIds(k.layout) : k.partIds?.cells || [];
    const frame = {
      Merk:k.mark, Naam:k.name, Buitenmaat:f.outerWidth+" × "+f.outerHeight,
      Vorm:stringify(f.shape), Materiaal:stringify(f.material),
      Wand:stringify(f.aansluiting || {}), Hoekverbindingen:stringify(f.cornerJoints || []),
      Vakindeling:stringify(k.layout || k.grid), Ornamenten:stringify(k.ornaments || []),
      Afwerking:stringify([f.colorInside,f.colorOutside,...(k.studio?[k.studio]:[])]), Vakgegevens:stringify(k.cells),
    };
    for (const [i,side] of ["left","right","top","bottom"].entries()) {
      const ref = f[side+"Profile"] || (i===3 && f.sillProfile) || f.profile;
      const profile = catalog.get(ref?.id);
      const label = ["Links","Rechts","Boven","Onder"][i];
      const g = profile?.sponning;
      // The web catalog derives position from type when loading a profile.
      // Persist the physical dimensions once, independent of the catalog adapter.
      frame[label+" profiel"] = stringify([ref,profile?.crossSection,g && {
        width:g.width,depth:g.depth,position:g.position || ({binnensponning:"binnen",buitensponning:"buiten"})[g.type || g.sponningType],
        slope:g.slopeDegrees,
      }]);
      frame[label+" rand"] = stringify(f.edges?.[i] || {});
    }
    for (const [group,label] of Object.entries(groups)) {
      for (const item of p[group] || []) {
        const part = {...item};
        for (const key of ["pieceId","receiverPieceId","onPiece"]) {
          if (part[key]?.startsWith(k.mark+"-")) part[key] = part[key].slice(k.mark.length+1);
        }
        const index=part.cellIndex ?? Number(part.pieceId?.match(/^V(\d+)/)?.[1])-1;
        const cell=cells[index];
        if (cell) {
          delete part.cellIndex;
          if (part.pieceId) part.pieceId=part.pieceId.replace(/^V\d+/, "V");
        }
        const code = label+" "+(part.pieceId || part.component || part.kind || "")+(part.end ? " "+part.end : "")+(cell ? " @"+cell : "");
        let key = code, n = 1;
        while (Object.hasOwn(frame,key)) key = code+" #"+(++n);
        frame[key] = stringify(part);
      }
    }
    return [k.id,frame];
  }));
}

export function differences(before, after) {
  const changes = [];
  for (const id of new Set([...Object.keys(before),...Object.keys(after)])) {
    const a=before[id], b=after[id];
    const mark=b?.Merk || a?.Merk || id;
    if (!a || !b) {
      changes.push({id,mark,key:"Kozijn",from:a?.Naam,to:b?.Naam});
      continue;
    }
    for (const key of new Set([...Object.keys(a),...Object.keys(b)])) {
      if (a[key] === b[key]) continue;
      const label=key.replace(/ @(.{8}).*$/, " · $1");
      if (a[key]?.startsWith("{") && b[key]?.startsWith("{") && !["Merk","Naam"].includes(key)) {
        const left=JSON.parse(a[key]),right=JSON.parse(b[key]);
        for (const prop of new Set([...Object.keys(left),...Object.keys(right)])) {
          if (stringify(left[prop])!==stringify(right[prop])) {
            changes.push({id,mark,key:label+" · "+(columns[prop] || prop),from:stringify(left[prop]),to:stringify(right[prop])});
          }
        }
      } else changes.push({id,mark,key:label,from:a[key],to:b[key]});
    }
  }
  return changes;
}
const columns={widthMm:"Breedte (mm)",heightMm:"Hoogte (mm)",thicknessMm:"Dikte (mm)",glassType:"Glastype",
  profileName:"Profiel",netLengthMm:"Netto (mm)",grossLengthMm:"Bruto (mm)",areaM2:"Oppervlak (m²)",
  cutContour:"Snijcontour",quantity:"Aantal",randsponningWidth:"Sponningbreedte",randsponningDepth:"Sponningdiepte"};
export function changed(work, record, id, actual) {
  const base = work.revisions.find(r => r.id === record.baseline)?.frames[id];
  if (!base || !actual) return true;
  return differences({[id]:base},{[id]:actual}).some(d => !["Naam","Merk"].includes(d.key));
}
export function allocated(work,id) {
  return work.batches.filter(b=>b.frame===id).reduce((n,b)=>n+b.units.length,0);
}
export function addBatch(work, frame, baseline, order, building, date, planned, count, mirrored) {
  if (!order.trim() || !building.trim() || ![planned,count].every(n=>Number.isSafeInteger(n) && n>0 && n<=10000)
    || allocated(work,frame)+count>planned) throw Error("Controleer deelorder, bouwnummer en resterend aantal (maximaal 10.000 per merk).");
  if (!work.revisions.some(r=>r.id===baseline && r.frames[frame])) throw Error("Leg eerst een revisie van dit kozijn vast.");
  work.planned[frame]=planned;
  work.batches.push({id:uid(),frame,baseline,order:order.trim(),building:building.trim(),date,
    units:Array.from({length:count},()=>({id:uid(),mirrored,delivered:false}))});
}

export function libraryIssues(row,lib) {
  if (!lib) return ["Geen fabrieksversie gekoppeld"];
  const f=row.k.frame, p=row.production;
  const issues=[];
  if (stringify(f.material)!==lib.material) issues.push("Materiaal wijkt af");
  if (f.profile?.id!==lib.profile) issues.push("Basisprofiel wijkt af van "+lib.profile);
  if (!p) return [...issues,"Geen productiegegevens"];
  const hw = p.hardwareList.map(i=>i.component+" "+i.description);
  if (lib.hardware && !hw.some(h=>h.toLowerCase().includes(lib.hardware.toLowerCase()))) issues.push("Beslag ontbreekt · "+lib.hardware);
  for (const piece of p.cutList) {
    if (piece.grossLengthMm>lib.limit) issues.push(piece.pieceId+" · bruto "+piece.grossLengthMm+" > "+lib.limit+" mm");
    if (piece.arc && !lib.curved) issues.push(piece.pieceId+" · boogbewerking niet beschikbaar");
  }
  if (!lib.curved && p.glassList.some(g=>g.cutContour?.segments?.some(s=>s.kind==="arc"))) issues.push("Controleer gebogen glas");
  return issues;
}
export const materialKey = k => stringify(k.frame.material);
export function measurements(row) {
  const p = row.production;
  return {breedte:row.k.frame.outerWidth,hoogte:row.k.frame.outerHeight,
    ruiten:row.panes,panelen:row.panels,zaagstukken:row.cuts,
    verbindingen:(p?.dividerJoints?.length||0)+(p?.archJoints?.length||0),
    glasoppervlak:row.area == null ? null : Number(row.area.toFixed(4))};
}
export function discrepancies(row,expected) {
  return Object.entries(measurements(row)).filter(([key,value])=>value==null || expected[key]!==value)
    .map(([key,value])=>key+" · tekening "+(expected[key]??"—")+" / model "+(value??"—"));
}
