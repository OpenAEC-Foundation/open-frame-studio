import {finishNames,finishRects,gapOf,wallBands,bandContour} from "./wallReturn.js";
import {checkSeat,beadContour,beadModel} from "./woodGlazing.js";
import {hatchOf,patternDefs,patternId} from "./hatches.js";
// The section of a connection, generated from the model: the member of the
// frame, its carrier and other timber, the water layer, the foils, the seal
// in each plane and the wall as far as it is known. Nothing is drawn by hand;
// the numbers of the legend are the lines of the lists.
//
// Local coordinates are those of a profile: x from the wall side of the
// member (0) to the daylight side, y from the outside face (0) to the inside
// face (the depth). A side is turned the way it is built: a left jamb has its
// wall on the left, a right jamb on the right, a head has the wall above it
// and a sill below it. In the plan sections outside is up, in the vertical
// ones it is left.

import {berduLeaf,sections,provixDoorStudy} from "./supplierSections.js";
import { timberSection } from "./timberSection.js";
export const SIDE_NAMES = ["left", "right", "top", "bottom"];

const mm = (v) => Math.round(v * 100) / 100 || 0;
const num = (v, fallback = 0) => (Number.isFinite(Number(v)) ? Number(v) : fallback);

/** Where each seal of the joint lies in the depth of the frame, in mm from outside. */
export function sealPlanes(D) {
  const t = Math.min(12, D / 4);
  return { buiten: [0, t], midden: [D / 2 - 6, D / 2 + 6], binnen: [Math.max(0, D - t), D] };
}

/** Where a point of the local section stands on the sheet. */
export function turn(side, [x, y]) {
  switch (side) {
    case 0: return [x, y];
    case 1: return [-x, y];
    case 2: return [y, x];
    default: return [y, -x];
  }
}

const rect = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];

/** The member's section: the profile's outline, or a plain block of its size. */
export function memberOutline(kozijn, side, profiles = []) {
  const frame = kozijn.frame || {};
  const ref = [frame.leftProfile, frame.rightProfile, frame.topProfile, frame.bottomProfile ?? frame.sillProfile][side] || frame.profile;
  const found = ref && (profiles.find((p) => p.id === ref.id)??sections.get(ref.id));
  if (found?.crossSection?.length > 2) return { points: found.crossSection.map(([x, y]) => [x, y]), name: found.name, rebate: found.sponning };
  const w = num(found?.width, num(frame.frameWidth, 67)), d = num(found?.depth, num(frame.frameDepth, 114));
  return { points: rect(0, 0, w, d), name: ref?.name || null, schematic: true };
}

// The wall sides of the library: a mortar groove takes 10 deep with 20 of timber
// at each edge; a renovation rebate 13 deep behind a lip of 30 (the "..40" and
// "..32" figures of the maker's catalogue).
const KALK = { depth: 10, edge: 20 };
const RENOVATIE = { depth: 13, lip: 30 };

/**
 * The member with the wall side that was chosen. Only a member whose wall side
 * is a flat face (its first and last point stand on x = 0 at both ends) takes
 * it; a section that already has its own wall side keeps it.
 */
export function rebateSize(points, type, edge) {
  const D = Math.max(...points.map(p => p[1]));
  const reno = type === "renovatie";
  const depth = edge?.customRebate ? edge.randsponningDepth : reno ? RENOVATIE.depth : KALK.depth;
  const width = edge?.customRebate ? edge.randsponningWidth : D - (reno ? RENOVATIE.lip : KALK.edge * 2);
  return { depth, width, margin: (D - width) / (reno ? 1 : 2) };
}

export function withWallSide(points, type, edge) {
  const depth = Math.max(...points.map((p) => p[1]));
  const n = points.length;
  const at = points.findIndex((p, i) => p[0] === 0 && p[1] === depth && points[(i + 1) % n][0] === 0 && points[(i + 1) % n][1] === 0);
  if (at < 0 || !["kalksponning", "renovatie"].includes(type)) return points;
  const {depth:d,width,margin:m} = rebateSize(points,type,edge);
  if (!(d > 0 && width > 0 && m > 0) || points.some(([x]) => x > 0 && x <= d)) return points;
  const cut = type === "kalksponning"
    ? [[0, depth-m], [d, depth-m], [d,m], [0,m]]
    : [[d, depth], [d,m], [0,m]];
  return [...points.slice(0, at + 1), ...cut, ...points.slice(at + 1)];
}

/**
 * How far the wall side of the member lies from x = 0 over the stretch
 * y0..y1: the least that any part of the stretch is recessed. A carrier that
 * lies over a lip stays at the face; one that lies wholly in a rebate sits in
 * it. A stretch outside the member has none.
 */
export function wallSeat(points, y0, y1) {
  const depth = Math.max(...points.map((p) => p[1]));
  const from = Math.max(0, y0), to = Math.min(depth, y1);
  if (!(to > from)) return 0;
  const leftmost = (y) => {
    let left = Infinity;
    for (let i = 0; i < points.length; i += 1) {
      const [xa, ya] = points[i], [xb, yb] = points[(i + 1) % points.length];
      if (ya === yb || y < Math.min(ya, yb) || y >= Math.max(ya, yb)) continue;
      left = Math.min(left, xa + ((xb - xa) * (y - ya)) / (yb - ya));
    }
    return left;
  };
  let seat = Infinity;
  for (let y = from; y < to; y += 0.5) seat = Math.min(seat, leftmost(y + 0.01));
  return Number.isFinite(seat) ? mm(Math.max(0, seat)) : 0;
}

const DELIVERY = { fabriek: "fabriek", los: "los", derden: "derden", nvt: "nvt" };

/**
 * The drawing of one side as shapes and a legend.
 * shape: { kind, n, line, points, dash } — `line` is an open line, otherwise a
 * closed outline; `n` the number in the legend, or null.
 */
// Coordinates are taken from the same opening as the production glass list.
export function edgeFields(frame, cells, side, sill) {
  const width=side===3 && sill?.blocks?.length?sill.height:frame.frameWidth;
  return cells.filter(({rect:r}) => r && Math.abs([
    r.x, frame.outerWidth-r.x-r.width, r.y, frame.outerHeight-r.y-r.height,
  ][side]-width)<0.1).map(field=>side===1 && field.secondFit
    ? {...field,fit:field.secondFit} : field);
}

export function aansluitDoorsnede(kozijn, side, { profiles = [], edge = kozijn.frame?.edges?.[side], carrier, overig, field, dts } = {}) {
  const frame = kozijn.frame || {};
  const { wall = {}, supply = {} } = frame.aansluiting || {};
  const leaf=berduLeaf(kozijn);
  const study=side<2&&provixDoorStudy(kozijn);
  if(leaf||study){
    const floor=side===3;
    const profile=memberOutline(kozijn,side,profiles);
    const shapes=[],legend=[];
    function add(kind,detail,pts){
      const n=legend.length+1;
      legend.push({n,kind,detail});
      const points=pts.map(p=>turn(side,p));
      const tag=[0,1].map(i=>points.reduce((s,p)=>s+p[i],0)/points.length);
      shapes.push({kind,n,points,tag,line:false,dash:null});
    }
    if(floor)add("innerLeaf","Vloerpeil",rect(-8,0,0,102));
    else add("frame",profile.name,profile.points);
    if(study)add("sash","Referentieblad · proefmaten",[[53,0],[118,0],[118,79],[75,79],[75,64],[53,64]]);
    else if(leaf.standard)add("sash","Stomp "+leaf.thickness+" mm",rect(floor?leaf.gap:53,102-leaf.thickness,118,102));
    const box=side===1?{x0:-130,x1:15,y0:-12,y1:130}:side===3?
      {x0:-12,x1:118,y0:-132,y1:30}:{x0:-12,x1:134,y0:-12,y1:134};
    return {side,name:SIDE_NAMES[side],shapes,legend,notes:leaf?.standard?[]:["schematic"],dimensions:[],
      rebate:null,seat:0,glazingRebate:null,width:floor?0:67,depth:study?114:102,moving:study||leaf.standard,
      orientation:side<2?"plan":"vertical",box:{...box,width:box.x1-box.x0,height:box.y1-box.y0}};
  }
  const supplier=side===3 && dts?.blocks?.length;
  const member = supplier ? {points:dts.section,name:dts.supplier+" "+dts.series+" / "+dts.article} : memberOutline(kozijn, side, profiles);
  const door=kozijn.interior&&kozijn.studio?.doorFit&&!kozijn.layout&&kozijn.cells?.length===1&&kozijn.cells[0].panelType==="door"&&frame.shape?.shapeType==="rectangular";
  const opdek=kozijn.studio?.doorFit==="opdek";
  const out=kozijn.cells?.[0]?.openingDirection==="outward";
  const height=opdek?19.5:17, seatDepth=opdek?25.5:45;
  const foot=kozijn.studio?.base==="open"?0:["dust","wet"].includes(kozijn.studio?.base)?kozijn.studio.threshold??22:frame.frameWidth;
  if(door){
    const w=frame.frameWidth,d=frame.frameDepth;
    member.points=side===3?rect(0,0,foot,d):[[0,0],[w,0],[w,d-seatDepth],[w-height,d-seatDepth],[w-height,d],[0,d]].map(([x,y])=>[x,out?d-y:y]);
    member.rebate=null;
    member.name=side===3?"Onderzijde "+foot+" mm":kozijn.studio.doorFit+" · "+height+" × "+seatDepth+" mm";
  }
  const original = member.points;
  const kind = supplier ? "vlak" : edge?.randsponningType;
  member.points = withWallSide(original, kind, edge);
  const rebate = member.points !== original ? rebateSize(original, kind, edge) : null;
  const xs = member.points.map((p) => p[0]), ys = member.points.map((p) => p[1]);
  const W = Math.max(...xs), D = Math.max(...ys,supplier?dts.depth??0:0);
  const shapes = [], legend = [], notes = [];
  if (!rebate && ["kalksponning", "renovatie"].includes(kind)) notes.push("rebateConflict");
  if (member.schematic) notes.push("schematic");
  const push = (shape) => shapes.push({ n: null, line: false, dash: null, ...shape });
  const number = (entry) => { legend.push({ n: legend.length + 1, ...entry }); return legend.length; };
  const who = (cls) => DELIVERY[supply[cls]] || "derden";

  const c = carrier === undefined ? edge?.carrier : carrier;
  const loose = overig === undefined ? edge?.overig || [] : overig;
  const made = c && !["bestaande_lat", "bestaand_kozijn", "stalen_hoek"].includes(c.kind);
  const t = num(c?.height);
  const gap = Math.max(0, num(edge?.stelruimteMm, 5));
  // the opening face of the wall: beyond the carrier, and the setting room
  // where the member's wall side is over the stretch the carrier covers
  const seat = c ? wallSeat(member.points, num(c.offsetMm), num(c.offsetMm) + num(c.width)) : 0;
  const reveal = seat - (t + gap);

  // ── the wall, as far as it is known ──
  const outer = num(wall.outerLeafMm), cavity = num(wall.cavityMm), insulation = num(wall.insulationMm), inner = num(wall.innerLeafMm);
  const negge = num(wall.neggeMm);
  if (insulation > cavity) notes.push("insulation");
  if (c && (num(c.offsetMm) >= D || num(c.offsetMm) + num(c.width) <= 0)) notes.push("noSeat");
  const detail=kozijn.studio?.details?.[side];
  const finishes=finishRects(detail,side);
  const blocks=[...finishes,...(c?[{x:seat-t,z:num(c.offsetMm),t,d:num(c.width)}]:[]),
    ...loose.map(l=>({x:seat-t-num(l.height),z:num(l.offsetMm),t:num(l.height),d:num(l.width)}))];
  const gaps=Object.fromEntries(["outerLeaf","insulation","innerLeaf"].map(k=>[k,gapOf(detail,k,-reveal)]));
  const bands={},collisions=[];
  for(const [name,z,d,g] of [["buitenblad",-negge,outer,gaps.outerLeaf],["binnenblad",outer+cavity-negge,inner,gaps.innerLeaf]]){
    if(d>0&&blocks.some(b=>b.x<-g&&b.z<z+d&&b.z+b.d>z))collisions.push(name);
  }
  const far=70+Math.max(...Object.values(gaps),...blocks.map(b=>-b.x));
  if (outer || cavity || inner) {
    const innerAt=outer+cavity-negge;
    const layer=(kind,z,d)=>{
      if(!(d>0))return;
      const gap=gaps[kind];
      const slices=bands[kind]=wallBands(z,d,gap,kind==="insulation"?blocks:[]);
      push({kind,n:number({kind,detail:d+" mm · voeg "+mm(gap)+" mm"}),points:bandContour(slices,far)});
    };
    layer("outerLeaf",-negge,outer);
    const wool=Math.min(insulation,cavity);
    layer("insulation",innerAt-wool,wool);
    layer("innerLeaf",innerAt,inner);
    if (wall.neggeMm==null && outer) notes.push("negge");
  } else {
    notes.push("noWall");
  }

  // ── the member ──
  const index=shapes.length;
  if(door){
    const edgeX=side===3?foot+(kozijn.studio.gap??(opdek?20:22)):W-height+3;
    const z=D-seatDepth+2;
    const outline=opdek&&side!==3?[[edgeX,z],[W+60,z],[W+60,z+40],[edgeX-10,z+40],[edgeX-10,z+23],[edgeX,z+23]]:rect(edgeX,z,Math.max(W,edgeX)+60,z+40);
    push({kind:"doorLeaf",points:outline.map(([x,v])=>[x,out?D-v:v]),n:number({kind:"doorLeaf",detail:kozijn.studio.doorFit+" · 40 mm"})});
    notes.push("schematic");
  }
  const moving=supplier||door ? null : timberSection({kozijn,side,field,profiles,edge,member,W,D,push,number,notes});
  const frameKind=moving?.low?"threshold":"frame";
  shapes.splice(index,0,{kind:frameKind,n:number({kind:frameKind,detail:moving ? W+" × "+D+" mm" : member.name || `${W}×${D}`}),points:member.points});
  if(supplier){
    if(dts.backing?.length) push({kind:"frame",points:dts.backing});
    for (const points of dts.chambers) push({kind:"cavity",points});
    if(dts.hardware){
      push({kind:"frame",points:dts.track.rail});
      for(const [i,points] of dts.hardware.support.entries())push({kind:i?"cavity":"frame",points});
    }else if(dts.drain){
      const {inlet,outlet,diameter,angle}=dts.drain;
      const r=diameter/2/Math.cos(angle*Math.PI/180);
      for (const dh of [-r,r]) push({kind:"drain",line:true,points:[inlet,outlet].map(([h,z])=>[h+dh,z])});
    }else{
      const [outside,high]=dts.runoff;
      push({kind:"drain",line:true,points:[[high[0]+4,high[1]],[outside[0]+4,outside[1]],[outside[0]+8,outside[1]+6]]});
    }
  }

  const fit = field?.fit;
  const g = member.rebate;
  if (!door && fit && !fit.sashOuter && g?.width && g.depth) {
    const isOutside = g.position === "buiten" || (g.type ?? g.sponningType) === "buitensponning";
    const {day, glass, glassThickness:t, sealThickness:s} = fit;
    const model=beadModel(kozijn,side);
    const b=model?.width??fit.beadWidth,h=model?model.height+(model.rise||0):fit.beadHeight;
    const cover = mm([day.x-glass.x,glass.x+glass.width-day.x-day.width,
      day.y-glass.y,glass.y+glass.height-day.y-day.height][side]);
    const clearance = mm(g.depth-cover);
    const spare = mm(g.width-t-b-2*s);
    if (isOutside !== (fit.beadPosition === "buiten") || Math.abs(g.width-fit.rebateDepth)>0.1 ||
        !(cover>0 && clearance>=0 && t>0 && b>0 && h>0 && s>=0) || (spare<0&&!model)) {
      notes.push("glassConflict");
    } else {
      // Build from the fixed rebate shoulder towards the removable bead.
      const y = v => isOutside ? g.width-v : D-g.width+v;
      const part = (kind,x0,x1,y0,y1,detail) => push({kind,
        n: detail ? number({kind,detail}) : null,points:rect(x0,y(y0),x1,y(y1))});
      part("pane",W-cover,W+45,s,s+t,`V${field.cellIndex+1} · ${t} mm`);
      const timber=frame.material?.wood && (!kozijn.interior||model);
      if(timber){
        const seat=checkSeat({depth:D,pocket:g.width,height:g.depth,glass:t,seal:s,bead:b,outside:isOutside,clearance,bottom:side===3});
        if(!seat.ok||spare<0&&!model?.rise) notes.push("glazingSize");
        if(model?.rise)part("carrier",W-g.depth,W-g.depth+model.rise,t+2*s,t+2*s+Math.min(b,seat.bearing),"Neuslatblokje · 5 mm (doorsnede ter plaatse)");
        push({kind:"bead",n:number({kind:"bead",detail:(model?model.label+" · ":"")+b+" × "+(model?.height??h)+" mm · oplegging "+mm(seat.bearing)+" / min. "+seat.minSeat+" · achterhout "+mm(seat.remaining)+(seat.minBack?" / min. "+seat.minBack:"")+" mm"}),points:beadContour(W-g.depth,W-g.depth+h,h,b,v=>y(t+2*s+v),model)});
      }else part("bead",W-g.depth,W-g.depth+h,t+2*s,t+2*s+b,`${b} × ${h} mm`);
      if (s>0) {
        part("gasket",W-cover,W,0,s,null);
        part("gasket",W-cover,W-g.depth+h,t+s,t+2*s,null);
      }
      number({kind:"clearance",detail:`${clearance} mm`});
      number({kind:"cover",detail:`${cover} mm`});
      number({kind:"packing",detail:`${s} + ${t} + ${s} + ${b} = ${mm(t+2*s+b)} mm`});
      number({kind:"spare",detail:model?.rise?`Neus voorbij dorpel · ${-spare} mm`:`${spare} mm`});
    }
  } else if (!door && field && !fit?.sashOuter) notes.push("noFixed");

  // ── the carrier and the other timber ──
  if (c) {
    const width = num(c.width), off = num(c.offsetMm);
    const label = c.profile?.name || null;
    const detail = `${t} × ${width}${c.material ? ` ${c.material}` : ""}${label ? `, ${label}` : ""}`;
    if (made) {
      push({ kind: "carrier", n: number({ kind: "carrier." + c.kind, detail, delivery: who("drager") }), points: rect(seat - t, off, seat, off + width) });
    } else {
      push({ kind: "existing", n: number({ kind: "carrier." + c.kind, detail, delivery: "derden" }), points: rect(seat - t, off, seat, off + width), dash: "3 2" });
    }
  }
  loose.forEach((lat) => {
    const w = num(lat.width), h = num(lat.height), off = num(lat.offsetMm);
    push({
      kind: "lat",
      n: number({ kind: "lat." + (lat.kind || "overig"), detail: `${h} × ${w}${lat.material ? ` ${lat.material}` : ""}`, delivery: who("drager") }),
      points: rect(seat - t - h, off, seat - t, off + w),
    });
  });
  const base = seat - t - loose.reduce((most, lat) => Math.max(most, num(lat.height)), 0);

  for(const b of finishes){
    push({kind:"finish",finishIndex:b.index,points:rect(b.x,b.z,b.x+b.t,b.z+b.d),
      n:number({kind:"lat.aftimmerlat",detail:finishNames[b.kind]+" · "+b.t+" × "+b.d+" mm"})});
  }

  // ── the seal in each plane of the joint ──
  const seals = edge?.seals || {};
  const planes = sealPlanes(D);
  for (const plane of ["buiten", "midden", "binnen"]) {
    const type = seals[plane];
    if (!type || type === "geen") continue;
    push({ kind: "seal", seal: type, n: number({ kind: "seal." + type, detail: plane, delivery: who("afdichting") }), points: rect(base - gap, planes[plane][0], base, planes[plane][1]) });
  }

  // ── the water layer: along the face of the carrier, over its width ──
  const water = edge?.water;
  if (water && water.material && water.material !== "geen") {
    const along = c ? Math.min(num(water.widthMm, 150), num(c.width) || num(water.widthMm, 150)) : num(water.widthMm, 150);
    const start = c ? num(c.offsetMm) : 0;
    push({
      kind: "water", line: true,
      n: number({ kind: "water." + water.material, detail: `${num(water.widthMm, 150)} mm, ${water.fixing || "geniet"}`, delivery: water.material === "lood" ? who("lood") : who("folie") }),
      points: [[seat - t - 1.5, start + along], [seat - t - 1.5, start], [seat - 0.5, start]],
    });
  }

  // ── the foils across the joint, on the inside and the outside plane ──
  const folies = [["folieBuiten", -2, "buiten"], ["folieBinnen", D + 2, "binnen"]];
  for (const [key, y, place] of folies) {
    const type = edge?.[key];
    if (!type || type === "geen") continue;
    const option=kozijn.studio?.details?.[side]?.[key];
    const start=y+(option?.offset||0);
    const x=place==="buiten"?-gaps.outerLeaf-2:-gaps.innerLeaf-5;
    const target=option?.length>0?start+option.length*(option.reverse?-1:1):
        cavity>0?outer-negge+cavity*(place==="buiten"?.25:.75):start+(place==="buiten"?50:-50);
    push({
      kind: "folie", line: true,
      dash: type === "dampopen" ? "5 2" : type === "vochtvariabel" ? "1.5 2" : null,
      n: number({ kind: "folie." + type, detail: place+" · "+mm(Math.abs(target-start))+" mm", delivery: who("folie") }),
      points: [[0,start],[x,start],[x,target]],
    });
  }

  // ── what is put on the sheet ──
  const placed = shapes.map((shape) => ({ ...shape, points: shape.points.map((p) => turn(side, p).map(mm)) }));
  // Keep the membrane numbers clear of the seal numbers at the same joint.
  const tags = [];
  for (const shape of placed.filter(s=>s.n)) {
    const [x,y]=shape.kind==="threshold"
      ? turn(side,[edge.timberDetail.base/2,D*0.68]).map(mm)
      : [0,1].map(axis=>mm(shape.points.reduce((n,p)=>n+p[axis],0)/shape.points.length));
    const candidates=[[0,0],[-14,0],[14,0],[0,-14],[0,14],[-14,-14],[14,14],[-14,14],[14,-14]];
    const [dx,dy]=candidates.find(([a,b])=>tags.every(([u,v])=>Math.hypot(u-x-a,v-y-b)>12)) || [0,0];
    shape.tag=[x+dx,y+dy];
    if(dx || dy) shape.anchor=[x,y];
    tags.push(shape.tag);
  }
  const all = placed.flatMap((shape) => shape.points);
  const box = {
    x0: Math.min(...all.map((p) => p[0])) - 12, y0: Math.min(...all.map((p) => p[1])) - 12,
    x1: Math.max(...all.map((p) => p[0])) + 12, y1: Math.max(...all.map((p) => p[1])) + 12,
  };
  const dimensions = [];
  const dim = (a,b,offset,wallSide=false) => {
    const [x,y] = turn(side,a), [u,v] = turn(side,b);
    const horizontal = y === v;
    const pos = wallSide ? (horizontal ? box.y0 : box.x0)-offset : horizontal ? box.y1 + offset : box.x1 + offset;
    const start = horizontal ? x : y, end = horizontal ? u : v;
    const xy = (s,p) => horizontal ? [s,p] : [p,s];
    const [tx,ty] = xy((start+end)/2,pos-2);
    dimensions.push({tx,ty, angle: horizontal ? 0 : -90, label:mm(Math.abs(end-start)),
      path: 'M'+[x,y]+' L'+xy(start,pos+3)+' M'+[u,v]+' L'+xy(end,pos+3)+' M'+xy(start,pos)+' L'+xy(end,pos)
        +' M'+xy(start-2,pos+2)+' L'+xy(start+2,pos-2)+' M'+xy(end-2,pos+2)+' L'+xy(end+2,pos-2)});
  };
  dim([0,D],[W,D],16);
  dim([W,0],[W,D],16);
  if (outer || cavity || inner) {
    let start=-negge;
    for (const length of [outer,cavity,inner]) {
      if (length>0) dim([-far,start],[-far,start+length],1,true);
      start+=length;
    }
    if (side<2) box.x0-=16;
    else box.y0-=20;
  }
  if (rebate) {
    dim([rebate.depth,rebate.margin],[rebate.depth,rebate.margin+rebate.width],1);
    dim([0,rebate.margin],[rebate.depth,rebate.margin],1);
  }
  const glass = moving ? moving.glass : member.rebate;
  if(moving) {
    moving.dims.forEach(([a,b],i)=>dim(a,b,i<2?31:46));
    box.x1+=15;
    box.y1+=15;
  } else if (glass?.width > 0 && glass.depth > 0 && glass.depth < W && glass.width < D) {
    const outside = glass.position === "buiten" || (glass.type ?? glass.sponningType) === "buitensponning";
    const y = outside ? glass.width : D - glass.width;
    dim([W-glass.depth,y],[W,y],31);
    dim([W-glass.depth,y],[W-glass.depth,outside ? 0 : D],31);
  }
  box.x1 += 38;
  box.y1 += 38;
  return {
    side, name: SIDE_NAMES[side], shapes: placed, legend, notes, dimensions, rebate, seat, gaps,bands,collisions,
    glazingRebate: glass, width: W, depth: D, moving:!!moving,opdek:moving?.opdek,joint:moving?.joint,
    orientation: side < 2 ? "plan" : "vertical",
    box: { ...box, width: box.x1 - box.x0, height: box.y1 - box.y0 },
  };
}

const esc = (text) => String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
export const FILL = { finish:"#81b8a7", frame: "#d9b98a", carrier: "#b8864b", lat: "#b8864b", outerLeaf: "#b5654a", innerLeaf: "#9a9a9a", insulation: "#e6d36a", seal: "#4a90d9", existing: "none" };
const LINE = { water: ["#2b6a3a", 2.4], folie: ["#c0392b", 1.4] };
Object.assign(FILL, {pane:"#b6e4f5",bead:"#efcd91",gasket:"#253846"});
Object.assign(FILL,{doorLeaf:"#d78045",sash:"#de954a",leafPanel:"#bd895c",heel:"#00816f",threshold:"#8c9daa"});
Object.assign(FILL,{cavity:"#f2faff",spacer:"#82919b",tray:"#677987",panelBead:"#efcd91"});
Object.assign(LINE,{drain:["#0073b1",1.3],deflector:["#425463",2],level:["#00816f",1.1]});

/**
 * The section as a standalone SVG for print: drawn 1 unit = 1 mm, shown at
 * 1:`scale` on paper, with a title and the legend under it. `rows` are the
 * lines of the legend, already in the reader's language.
 */
export function aansluitSvg(section, { title = "", outside = "", rows = [], scale = 5, material = null } = {}) {
  const { box } = section;
  const hatches = section.shapes.map(shape => shape.line ? null : hatchOf(shape.kind, material));
  const rowHeight = 9, head = title ? 14 : 0, foot = rows.length * rowHeight + 8;
  const width = Math.max(box.width,120,title.length*6,...rows.map(row=>row.length*4.3)), total = head + box.height + foot;
  const path = (points, closed) => "M " + points.map(([x, y]) => `${x} ${y}`).join(" L ") + (closed ? " Z" : "");
  const parts = section.shapes.map((shape, i) => {
    if (shape.line) {
      const [stroke, w] = LINE[shape.kind] || ["#1f2933", 1.6];
      return `<path d="${path(shape.points, false)}" fill="none" stroke="${stroke}" stroke-width="${w}"${shape.dash ? ` stroke-dasharray="${shape.dash}"` : ""}/>`;
    }
    const hatch = hatches[i], d = path(shape.points, true);
    const lines = (hatch?.lines || []).map((_, j) => `<path d="${d}" fill="url(#${patternId(hatch, j)})" stroke="none"/>`).join("");
    return `<path d="${d}" fill="${hatch?.background || FILL[shape.kind] || "none"}" stroke="#222" stroke-width="0.5"${shape.dash ? ` stroke-dasharray="${shape.dash}"` : ""}/>${lines}`;
  });
  const tags = section.shapes.filter((s) => s.n).map((shape) => {
    const [cx,cy] = shape.tag;
    return `<circle cx="${cx}" cy="${cy}" r="5.5" fill="#fff" stroke="#d97706" stroke-width="0.8"/><text x="${cx}" y="${cy + 2.4}" font-size="6.5" text-anchor="middle">${shape.n}</text>`;
  });
  const legend = rows.map((row, i) => `<text x="${box.x0 + 2}" y="${box.y1 + 8 + i * rowHeight}" font-size="6.5">${esc(row)}</text>`);
  const lines = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${mm(width / scale)}mm" height="${mm(total / scale)}mm" viewBox="${box.x0} ${box.y0 - head} ${width} ${total}" font-family="Inter, Arial, sans-serif">`,
    title ? `<text x="${box.x0 + 2}" y="${box.y0 - 4}" font-size="9" font-weight="bold">${esc(title)}</text>` : "",
    `<defs>${patternDefs(hatches, scale)}</defs>`,
    `<g>${parts.join("")}${section.shapes.filter(s=>s.anchor).map(s=>`<line x1="${s.anchor[0]}" y1="${s.anchor[1]}" x2="${s.tag[0]}" y2="${s.tag[1]}" stroke="#805821" stroke-width="0.5"/>`).join("")}${tags.join("")}</g>`,
    ...(section.dimensions || []).map(d => `<path d="${d.path}" stroke="#345876" stroke-width="0.35" fill="none"/><text transform="translate(${d.tx} ${d.ty}) rotate(${d.angle})" text-anchor="middle" font-size="6" fill="#204866">${d.label}</text>`),
    outside ? `<text x="${box.x0 + 3}" y="${box.y0 + 8}" font-size="6.5" fill="#666">${esc(outside)}${section.orientation === "plan" ? " ↑" : " ←"}</text>` : "",
    ...legend,
    "</svg>",
  ];
  return lines.filter(Boolean).join("\n");
}
