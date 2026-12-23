import {renovationStock,sideContour,stockJoint} from "./renovationSash.js";
import {checkSeat,beadContour,beadModel} from "./woodGlazing.js";
// Local x runs towards the daylight opening. y runs from outside to inside.
// Principles from KVT 12.05, 13.02, 14.02. No machining paths or product ratings.
export const detailDefaults = {
  gap:0.8, stops:16, slope:10, channel:"small", sill:"wood", base:20,
  aboveWater:null, ventilation:"slots", protectedHead:false,
};
import { countLeaves } from "./layout.js";
const mm = n => Math.round(n*100)/100;
const rect = (x,y,u,v) => [[x,y],[u,y],[u,v],[x,v]];

function leafId(node,index) {
  if(node.kind==="leaf") return node.id;
  for(const child of node.children){
    const n=countLeaves(child.node);
    if(index<n) return leafId(child.node,index);
    index-=n;
  }
}

// Measured at hanging, not the clearance between the sash and the profile.
// KVT 20.4.1 table 20.3 and 28.5.1 table 28.1.
export function hangingGap(k,field,cell,side,outward,door) {
  const v=field.vulling;
  const type=v?.openType ?? cell?.panelType;
  const pair=(!!field.secondFit && v?.doorKind!=="vouw") || v?.doorKind==="dubbel";
  const key=(k.layout ? leafId(k.layout,field.cellIndex) : k.partIds?.cells?.[field.cellIndex]) ?? "vak-"+field.cellIndex;
  if(!door && ["turn_tilt","draaikiep"].includes(type)) return {key,kind:"hardwareGap"};
  if(["tilt","valraam","top_hung","uitzet"].includes(type)) {
    const bottomOut=side===3 && ["top_hung","uitzet"].includes(type);
    return {key,kind:"jointGap",nominal:bottomOut?6:2};
  }
  if(side>=2) return {key,kind:"jointGap",nominal:side===2?2:outward?6:3};
  const hinge=v?.hingeSide ?? (["left","right"].includes(cell?.openingDirection)
    ? cell.openingDirection : cell?.hardwareSet?.hinges?.side);
  if(!pair && !["left","right","links","rechts"].includes(hinge)) return {key,kind:"unknownGap"};
  const hanging=pair || (side===0)===["left","links"].includes(hinge);
  return {key,kind:hanging?"hingeGap":"lockGap",nominal:hanging?2:3};
}

export function ventPlan(length, method) {
  // KVT 12.4. Area and spacing are both checked. No coordinates are sent to CNC.
  if (!(length>=125) || !["slots","holes"].includes(method)) return null;
  const hole = method==="holes";
  const area = hole ? 16*Math.PI : 6*25;
  const inset = Math.min(75,Math.max(50,(length-25)/2));
  const span = length-2*inset;
  const count = Math.max(2,Math.ceil(length*0.3/area),hole ? Math.ceil(span/180)+1 : 0);
  return {count, inset, pitch:mm(span/(count-1)), area:mm(area*count), required:mm(length*0.3)};
}

// Preserve the catalogue contour (including grooves) on the glazing side.
// Only remove the square corner needed for an inward closing rebate.
function fittedContour(profile,width,depth,glassHeight,pocket,outside,outward,cutX,cutY){
  const pts=profile?.crossSection;
  if(!pts?.length||profile.width!==width||profile.depth!==depth||
      profile.sponning?.width!==pocket||profile.sponning?.depth!==glassHeight)return null;
  const external=profile.sponning.position==="buiten"||profile.sponning.type==="buitensponning";
  const path=pts.map(([x,z])=>[x,external===outside?z:depth-z]);
  if(outward)return path;
  const i=path.findIndex(([x,z])=>x===0&&z===0);
  if(i<0)return null;
  const a=path[(i+path.length-1)%path.length], b=path[(i+1)%path.length];
  const corner=[[0,cutY],[cutX,cutY],[cutX,0]];
  if(a[0]===0&&a[1]>=cutY&&b[1]===0&&b[0]>=cutX)path.splice(i,1,...corner);
  else if(b[0]===0&&b[1]>=cutY&&a[1]===0&&a[0]>=cutX)path.splice(i,1,...corner.reverse());
  else return null;
  return path;
}

export function timberSection({kozijn:k,side,field,profiles,edge,member,W,D,push,number,notes}) {
  const f=k.frame;
  const model=beadModel(k,side);
  const fit=model&&field?.fit?{...field.fit,beadHeight:model.height,beadWidth:model.width}:field?.fit;
  const moving=!!fit?.sashOuter;
  const bottom=side===3;
  const opt={...detailDefaults,...edge?.timberDetail};
  const add=(kind,detail)=>number({kind,detail});
  const solid=(kind,points,detail)=>push({kind,points,n:detail ? add(kind,detail) : null});
  const line=(kind,points,dash)=>push({kind,points,line:true,dash});
  const dims=[];
  if (!moving) return null;
  const cell=(!k.layout || countLeaves(k.layout)===k.cells?.length) ? k.cells?.[field.cellIndex] : null;
  const v=field.vulling;
  const type=v?.type || cell?.panelType;
  const door=["deur","door"].includes(type);
  if (!f.material?.wood || fit.systemSeals || ["sliding","lift_slide","pivot","bottom_hung","sash_window"].includes(type)
      || ["schuif","hefschuif","vouw","taats","tuimel"].includes(v?.doorKind || v?.openType)) {
    notes.push("otherSystem");
    return null;
  }
  const outward=fit.contours?.sashOpensOutward ?? (v ? v.opensOutward ?? (v.openType==="uitzet")
    : cell?.openingDirection==="outward" || (type==="top_hung" && cell?.openingDirection!=="inward"));
  const outsideGlass=fit.beadPosition==="buiten";
  const joint=hangingGap(k,field,cell,side,outward,door);
  const measured=opt.measuredGaps?.[joint.key];
  add(joint.kind,(joint.nominal ? joint.nominal+" ± 1 mm · " : "")+"KVT "+(door?"28.5.1":"20.4.1"));
  if(measured!=null) {
    add("measured",measured+" mm");
    if(joint.nominal && Math.abs(measured-joint.nominal)>1) notes.push("hangingGap");
  }
  if((field.secondFit || v?.doorKind==="dubbel") && joint.kind!=="hardwareGap") add("meeting","4 ± 1 mm");
  if(door && joint.kind==="lockGap") add("bevel",(fit.sashOuter.width<600?"4,5":"3")+"° ± 0,5°");
  const stockId=cell?.sashProfile?.id || (door?"deurhout-studie-114x67":"raamhout-69x90");
  const profile=profiles.find(p=>p.id===stockId);
  const sash=fit.sashOuter, r=field.rect;
  const overlap=mm(fit.contours?.sashOverlap ?? [r.x-sash.x,sash.x+sash.width-r.x-r.width,
    r.y-sash.y,sash.y+sash.height-r.y-r.height][side]);
  const width=mm(fit.contours?.sashWidth ?? (sash.width-fit.day.width)/2);
  const depth=cell?.sashDepth || profile?.depth || (door ? (width===114?67:114) : 90);
  const face=mm(W-overlap), end=mm(face+width);
  const clearance=fit.contours?.sashClearance ?? f.profileSnapshot?.sashClearance ??
    profiles.find(p=>p.id===f.profile?.id)?.aanslagSponning?.clearance ?? 4;
  const panel=door && cell?.panelType==="door" ? cell.panelFilling : null;
  const glassHeight=mm((fit.rebate.width-fit.day.width)/2);
  const pocket=fit.rebateDepth ?? profile?.sponning?.width;
  const thickness=panel?.thicknessMm ?? fit.glassThickness;
  const seal=fit.sealThickness;
  const low=bottom && opt.sill!=="wood";
  const slope=bottom ? Math.tan(opt.slope*Math.PI/180) : 0;
  // Measure z towards the opening side. Mirror the stop only, never the glazing.
  const y=z=>mm(outward ? D-z : z);
  const project=points=>points.map(([x,z])=>[mm(x),y(z)]);
  const stock=renovationStock(profile,outward,outsideGlass,width,depth);
  const study=!low&&stockJoint(stock,W,D,overlap,side);
  const start=study&&!outward?study.z:D+8-depth;
  const lip=profile?.sponning?.opdekWidth ?? profile?.sponning?.opdek_width;
  const points=profile?.crossSection;
  const step=points?.find(([x,z])=>x===0 && z>0 && z<depth)?.[1];
  const opdek=!outward && !outsideGlass && lip>0 && step>0 && depth===profile.depth &&
    width===profile.width && profile.sponning.width===pocket && profile.sponning.depth===glassHeight;
  const first=start-(outward?3:opt.gap), second=opdek ? start+step : first+opt.stops+3;
  const land=face-clearance;
  const split=opdek ? face+lip-1 : face+overlap*0.52;
  const foot=low ? opt.base : land;
  const drop=outward ? (D-first)*slope : first*slope;
  const wallEnd=member.points.findIndex(([x,z])=>x===0 && z===D);
  if (!(width>glassHeight+5 && overlap>5 && first>1 && (outward || second+4<D) && split<W && foot>0 && foot<=land &&
      (!outward || foot>drop+1) && W-drop>0 && wallEnd>=0 && clearance>0 && D>40)) {
    notes.push("joinConflict");
    return null;
  }
  // Keep the existing wall side, including any mortar or renovation rebate.
  const back=member.points.slice(wallEnd+1);
  if (back.some(([x])=>x>=foot-(outward?drop:0))) {
    notes.push("joinConflict");
    return null;
  }
  if (!edge?.timberDetail || !cell?.sashDepth && !profile || (lip && !opdek)) notes.push("principle");
  if (fit.contours?.day?.segments?.some(s=>s.kind==="arc")) notes.push("curved");
  const wet=[];
  if (!study && bottom && !outward && opt.channel!=="none") {
    const wide=opt.channel==="large", size=wide?15:10;
    if (first>=size+2 && W-size>0) {
      const near=first-size-1;
      wet.push([W-drop+slope*near,near],[W-size-1,near],[W-size-1,near+size],[W-slope,near+size]);
      line("drain",[[W-size,near+size/2],[W-size-2,-7],[W-size-4,-4]],"2 1");
      add("channel",size+" × "+size+" mm · "+size*size+" mm²");
    } else if (low && W-size-3>0) {
      // Separate projecting drainage tray for a low threshold with no room
      // to recess the selected channel into the exterior shoulder.
      solid("tray",[[W-size-2,0],[W-size-2,-size],[W-2,-size],
        [W-2,-size-2],[W-size-4,-size-2],[W-size-4,0]]);
      line("drain",[[W-size-1,-size/2],[W-size-4,-size-8],[W-size-6,-size-4]],"2 1");
      add("channel",size+" × "+size+" mm · "+size*size+" mm²");
    } else notes.push("channelSpace");
  }
  if (side===2 && !opt.protectedHead) {
    // A projecting rain deflector, outside the member.
    line("deflector",[[W-12,0],[W-12,-12],[W-6,-15]]);
    add("deflector","KVT "+(outward?"13.5":"14.5"));
  }
  const stop=outward
    ? [[W,0],[W,first],[face-clearance,first],[foot,first],[foot-(D-first)*slope,D]]
    : [[W-drop,0],...wet,[W,first],[split,first],[split,second-3],[face,second-3],[land,second-3],[foot,second-3],[foot,D]];
  const outline=project(stop);
  if (outward) outline.reverse();
  member.points=[[0,0],...(study?study.stop:outline),[0,D],...back];
  if(study){
    const [x,z,u,v]=study.seal;
    const lip=Math.min(u-x,4);
    solid("gasket",[[x,z],[u,z],[u,v],[x+lip,v],[x+lip,z+2],[x,z+1]]);
    add("sash",study.joint+" · referentiedetail");
  }else if (outward) {
    solid("gasket",project(rect(face+1,first,split,start)));
  } else {
    solid("gasket",project(rect(face,second-3,split-1,second)));
    const distance=mm(second-3-first);
    if (distance<15) notes.push("stops");
    if (opt.gap<0.5 || opt.gap>1) notes.push("freeGap");
    add("stops",distance+" mm · "+opt.gap+" mm");
  }
  const left=outward ? [[face,start],[face,D+8]] : [[face,D+8],[face,second],[split+1,second],[split+1,start]];
  const minY=study?study.z:outward?-8:start, maxY=minY+depth;
  const usable=pocket>0 && pocket<depth && glassHeight>0 && end-glassHeight>split+1;
  const right=!usable ? [[end,minY],[end,maxY]] : outsideGlass
    ? [[end-glassHeight,minY],[end-glassHeight,minY+pocket],[end,minY+pocket],[end,maxY]]
    : [[end,minY],[end,maxY-pocket],[end-glassHeight,maxY-pocket],[end-glassHeight,maxY]];
  // Trace the inner edge from inside to outside, then return along the pocket.
  const hinge=k.studio?.cells?.[field.cellIndex]?.hinge??v?.hingeSide??cell?.hardwareSet?.hinges?.side??cell?.openingDirection;
  const contour=study?sideContour(profile,stock,side,hinge):opdek?points:!lip&&fittedContour(profile,width,depth,glassHeight,pocket,outsideGlass,outward,split+1-face,second-start);
  solid(door?"doorLeaf":"sash",contour?contour.map(([x,z])=>[mm(face+x),mm(minY+z)]):[...project(left),...right],
    "V"+(field.cellIndex+1)+" · "+width+" × "+depth+" mm · "+(outward?"naar buiten":"naar binnen")+(contour?" · "+profile.name:" · principe"));
  add(outward?"outward":"inward","KVT "+(outward?"13.02":"14.02"));
  add("overlap",overlap+" mm · "+clearance+" mm");
  dims.push([[face,maxY],[end,maxY]],[[end,minY],[end,maxY]]);
  if (bottom&&!study) {
    add("slope",opt.slope+"°");
    if(!low && opt.slope<9) notes.push("slope");
    if(!outward && opt.channel==="none") notes.push("drainage");
    if(low) {
      add("threshold."+opt.sill,opt.base+" mm");
      notes.push("supplier");
    }
    if(opt.aboveWater==null) notes.push("waterLevel");
    else {
      add("waterLevel",opt.aboveWater+" mm");
      if(!low && opt.aboveWater<50) notes.push("lowWood");
      else if(!low && opt.aboveWater<300) notes.push("durability");
      if(Math.abs(opt.aboveWater)<=180) line("level",[[-opt.aboveWater,-35],[-opt.aboveWater,-3]],"4 2");
    }
  }
  const cover=mm((fit.glass.width-fit.day.width)/2);
  if(!usable || !(thickness>0 && fit.beadWidth>0 && fit.beadHeight>0 && cover>0 && cover<=glassHeight)
     || !model&&thickness+2*seal+fit.beadWidth>pocket+0.001) {
    notes.push(panel?"panelConflict":"glassConflict");
    return {dims,low,joint,opdek};
  }
  const z=v=>outsideGlass ? minY+pocket-v : maxY-pocket+v;
  const beadEnd=end-glassHeight+fit.beadHeight+(model?.rise||0);
  const fillEnd=seal+thickness;
  solid(panel?"leafPanel":"pane",rect(end-cover,z(seal),end+32,z(fillEnd)),
    (panel?.material || cell?.glazing?.glassType || "")+" · "+thickness+" mm");
  if(!panel) {
    const panes=cell?.glazing?.panes;
    if(panes?.length===2 && panes.every(p=>p.thicknessMm>0) && panes[0].thicknessMm+panes[1].thicknessMm<thickness) {
      const lower=z(seal+panes[0].thicknessMm), upper=z(fillEnd-panes[1].thicknessMm);
      solid("cavity",rect(end-cover+5,lower,end+32,upper));
      solid("spacer",rect(end-cover,lower,end-cover+5,upper));
    }
  }
  const seat=checkSeat({depth,pocket,height:glassHeight,glass:thickness,seal,bead:fit.beadWidth,outside:outsideGlass,clearance:glassHeight-cover,bottom});
  if(!panel&&model?.rise)solid("carrier",rect(end-glassHeight,z(fillEnd+seal),end-glassHeight+model.rise,z(fillEnd+seal+seat.bearing)),"Neuslatblokje · 5 mm");
  solid(panel?"panelBead":"bead",panel?rect(end-glassHeight,z(fillEnd+seal),beadEnd,z(fillEnd+seal+fit.beadWidth)):
    beadContour(end-glassHeight,beadEnd,fit.beadHeight,fit.beadWidth,v=>z(fillEnd+seal+v),model),
    (model?model.label+" · ":"")+fit.beadWidth+" × "+fit.beadHeight+" mm"+(panel||k.interior?"":" · oplegging "+mm(seat.bearing)+" / min. "+seat.minSeat+" · achterhout "+mm(seat.remaining)+(seat.minBack?" / min. "+seat.minBack:"")+" mm"));
  solid("gasket",rect(end-cover,z(0),end,z(seal)));
  solid("gasket",rect(end-cover,z(fillEnd),beadEnd,z(fillEnd+seal)));
  if(!panel) {
    add("clearance",mm(glassHeight-cover)+" mm");
    add("cover",cover+" mm");
    if (!k.interior && !seat.ok) notes.push("glazingSize");
    if(!outsideGlass) {
      solid("heel",rect(end-glassHeight,z(fillEnd),end-glassHeight+3,z(fillEnd+seal)));
      add("heel","KVT 12.12");
      if(bottom) {
        const plan=ventPlan(fit.rebate.width,opt.ventilation);
        if(!plan) notes.push("vent");
        else {
          const method=opt.ventilation==="holes"?"Ø 8":"6 × 25";
          add("vents",plan.count+" × "+method+" mm · "+plan.area+" mm²");
          add("pitch",plan.pitch+" mm · "+plan.inset+" mm");
          line("drain",[[end-glassHeight+1,z(seal+thickness/2)],[end-glassHeight-7,minY-3]],"2 1");
        }
      }
    }
  }
  dims.push([[end-glassHeight,z(0)],[end,z(0)]],[[end-glassHeight,z(0)],[end-glassHeight,z(pocket)]]);
  return {dims,low,opdek,joint,glass:panel?null:{width:pocket,depth:glassHeight}};
}
