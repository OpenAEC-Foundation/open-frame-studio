import { Brush, Evaluator, SUBTRACTION } from "three-bvh-csg";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
// The same section and plan coordinates as the workshop sheet, in mm.
// Sweep each depth interval separately so that the underside of the block
// follows both the slope and the vertical shoulders of the selected sill.
export function addDts(T, group, d, height) {
  const mat = color => new T.MeshStandardMaterial({color,roughness:0.75,emissive:color,emissiveIntensity:0.16});
  const sill=mat(d.article.startsWith("Premax")?0x736f6a:0x536571), block=mat(0x778893), seal=mat(0x171d24);
  const water=mat(0x00cce8);
  const start=d.timberStart??97, sealH=d.seal??1;
  const depth=d.depth??114;
  const iso=d.isostone;
  const buva=d.supplier==="BUVA IsoStone" || !!iso;
  const checkAxes=iso?.auxiliaryZ??[];
  function subtract(blank,cutters){
    const tools=mergeGeometries(cutters);
    const evaluator=new Evaluator();
    evaluator.useGroups=false;
    evaluator.useCDTClipping=true;
    blank.clearGroups();
    const result=evaluator.evaluate(new Brush(blank,sill),new Brush(tools,sill),SUBTRACTION);
    for(const item of [blank,tools,...cutters]) item.dispose();
    return result.geometry;
  }
  const gold=mat(0xe4a440), plug=mat(0xce6131), blue=mat(0x38aac8);
  const mesh=(geo,m,role,article,x,y,z,offset=0,inspect=false)=>{
    const part=new T.Mesh(geo,m);
    part.name=role+" "+article;
    part.userData={role,article,offset,inspect,baseY:y-height};
    part.position.set(x,y-height,z-depth/2);
    part.visible=!inspect;
    group.add(part);
  };
  // CAD rings can have either winding. CSG requires outward-facing walls.
  function ring(points,clockwise=true){
    const vs=points.map(([a,b])=>new T.Vector2(a,b));
    return T.ShapeUtils.isClockWise(vs)===clockwise?vs:vs.reverse();
  }
  function sweep(points,x,length,m,role,id,offset){
    const shape=new T.Shape(ring(points));
    if(role==="dts-sill"||role==="dts-support") for(const loop of (role==="dts-support"?d.hardware.support.slice(1):d.chambers??[]))
      shape.holes.push(new T.Path(ring(loop,false)));
    const geo=new T.ExtrudeGeometry(shape,{depth:length,bevelEnabled:false});
    geo.applyMatrix4(new T.Matrix4().set(0,0,1,0, 1,0,0,0, 0,1,0,0, 0,0,0,1));
    if(role==="dts-sill" && iso){
      // 1353 D01 group sections distinguish tool access from the upper bore.
      const tools=d.blocks.flatMap(b=>b.axes.flatMap(([u,z])=>[
        new T.CylinderGeometry(iso.accessDiameter/2,iso.accessDiameter/2,12,48).translate(u,3,z),
        new T.CylinderGeometry(iso.upperBore/2,iso.upperBore/2,38,48).translate(u,41,z)
      ]));
      mesh(subtract(geo,tools),m,role,id,x,0,0,offset);
    }else mesh(geo,m,role,id,x,0,0,offset);
  }
  function crossings(points,z){
    const hits=[];
    points.forEach(([x0,z0],i)=>{
      const [x1,z1]=points[(i+1)%points.length];
      if ((z0<z)!==(z1<z)) hits.push(t=>x0+(x1-x0)*(t-z0)/(z1-z0));
    });
    return hits.sort((a,b)=>a(z)-b(z));
  }
  // Split through the exact section and plan breakpoints, then across
  // circular cuts. Keep the two diameters independent at each shoulder.
  function drilled(part,b,m,role,id,offset){
    const xyz=[];
    const quad=(a,b,c,d)=>xyz.push(...a,...b,...c,...a,...c,...d);
    const centres=b?[b.x+b.width/2]:d.blocks.map(v=>v.x+v.width/2);
    for(const op of d.bores.filter(o=>o.part===part)){
      const radius=op.diameter/2;
      const stops=[...d.section,...(b?.plan??[])].map(p=>p[1]);
      for(const depth of d.depths) for(let j=0;j<=24;j++)
        stops.push(depth+radius*Math.cos(j*Math.PI/24));
      const cuts=[...new Set(stops)].sort((a,b)=>a-b);
      for(let i=1;i<cuts.length;i++){
        const z0=cuts[i-1],z1=cuts[i],mid=(z0+z1)/2;
        if(z1-z0<1e-7) continue;
        const [base,top]=crossings(d.section,mid);
        const low=z=>Math.max(op.bottom,b?top(z):base(z));
        const high=z=>Math.min(op.top,b?96:top(z));
        if(high(mid)<=low(mid)) continue;
        const [left,right]=b?crossings(b.plan,mid).map(f=>b.x+f(mid)):[0,d.length];
        const depth=d.depths.find(z=>Math.abs(mid-z)<radius);
        const half=z=>Math.sqrt(Math.max(0,radius**2-(z-depth)**2));
        function span(l,r){
          const a=[l(z0),low(z0),z0],c=[r(z0),low(z0),z0];
          const e=[l(z1),low(z1),z1],g=[r(z1),low(z1),z1];
          const up=([x,,z])=>[x,high(z),z];
          const [u,v,w,t]=[a,c,e,g].map(up);
          quad(a,c,g,e);quad(u,w,t,v);quad(a,e,w,u);
          quad(c,v,t,g);quad(a,u,v,c);quad(e,g,t,w);
        }
        let l=()=>left;
        if(depth!==undefined) for(const x of centres){
          span(l,z=>x-half(z)); l=z=>x+half(z);
        }
        span(l,()=>right);
      }
    }
    const geo=new T.BufferGeometry();
    geo.setAttribute("position",new T.Float32BufferAttribute(xyz,3));
    geo.computeVertexNormals();
    mesh(geo,m,role,id,0,0,0,offset);
  }
  if(d.hardware)return hautau(T,group,d,height,mesh,sweep,subtract,sill,block,seal,gold,water);
  const sillOffset=-240;
  if(d.drain){
    // Closed stepped cutters for the mounting holes and angled cylinders
    // for the drain channels. One boolean avoids cutting coincident slabs.
    const cutters=[];
    const turn=d.drain.angle*Math.PI/180;
    const h0=d.drain.outlet[0], end=d.drain.inlet[1]+6;
    function channel(radius){
      return new T.CylinderGeometry(radius,radius,(end+6)/Math.cos(turn),28)
        .rotateX(Math.PI/2-turn);
    }
    for (const x of d.drain.positions){
      const z=(end-6)/2,h=h0+z*Math.tan(turn);
      cutters.push(channel(d.drain.diameter/2).translate(x,h,z));
      mesh(channel(1.7),water,"dts-drain","",x,h,z,sillOffset,true);
    }
    const [wide,narrow]=d.bores;
    const contour=[[0,-2],[wide.diameter/2,-2],[wide.diameter/2,wide.top],
      [narrow.diameter/2,wide.top],[narrow.diameter/2,70],[0,70]].map(p=>new T.Vector2(...p));
    for(const b of d.blocks) for(const [x,z] of b.axes)
      cutters.push(new T.LatheGeometry(contour,32).translate(x,0,z));
    const blank=new T.ExtrudeGeometry(new T.Shape(d.section.map(p=>new T.Vector2(...p))),{depth:d.length,bevelEnabled:false});
    blank.applyMatrix4(new T.Matrix4().set(0,0,1,0, 1,0,0,0, 0,1,0,0, 0,0,0,1));
    mesh(subtract(blank,cutters),sill,"dts-sill",d.article,0,0,0,sillOffset);
  }
  else if(d.bores.length) drilled("Dorpel",null,sill,"dts-sill",d.article,sillOffset);
  else if(d.fixedSection?.length){
    sweep(d.slideLeft?d.section:d.fixedSection,0,d.split,sill,"dts-sill",d.article+(d.slideLeft?" schuif":" vast"),sillOffset);
    sweep(d.slideLeft?d.fixedSection:d.section,d.split,d.length-d.split,sill,"dts-sill",d.article+(d.slideLeft?" vast":" schuif"),sillOffset);
  }else sweep(d.section,0,d.length,sill,"dts-sill",d.article,sillOffset);
  if(d.backing?.length) sweep(d.backing,0,d.length,mat(0xb27c4b),"dts-backing","Achterhout",sillOffset);
  if(d.track){
    const t=d.track,[a,b]=t.span;
    const alloy=mat(0xc8d1dc);
    sweep(t.rail,a,b-a,alloy,"dts-track",t.source,sillOffset+55);
    // DPS201R strip is an alternative to the fixed door, not a second rail.
    if(t.strip.length){
      sweep(t.strip,t.fixed[0],t.fixed[1]-t.fixed[0],block,"dts-strip","Optie DPS201R",sillOffset+100);
      const option=group.children.at(-1);
      option.visible=false;option.userData.inspect=true;
    }
    const radius=Math.min(13,(t.sliding[1]-t.sliding[0])/14);
    for(const x of t.rollers){
      const h=t.crest+radius;
      const offset=sillOffset+94;
      mesh(new T.BoxGeometry(2*radius+16,3,20),alloy,"dts-carrier","Wagenplaat",x,t.crest+27.5,t.axis,offset);
      // The axle is normal to the travel direction. No machining implied.
      mesh(new T.CylinderGeometry(radius,radius,10,40).rotateX(Math.PI/2),seal,"dts-wheel","Loopwiel indicatief",x,h,t.axis,offset);
      mesh(new T.CylinderGeometry(4,4,24,24).rotateX(Math.PI/2),gold,"dts-axle","As",x,h,t.axis,offset);
      for(const sign of [-1,1]) mesh(new T.BoxGeometry(2*radius+10,32-radius,3),alloy,"dts-truck","Loopwagen",x,t.crest+13+radius/2,t.axis+sign*8,offset);
    }
    if(buva){
      // Single section sample, deliberately no drill pattern.
      const x=(t.sliding[1]+t.sliding[0])/2;
      mesh(new T.CylinderGeometry(2,2,18,16),gold,"dts-track-screw","21.81.832 controle",x,42,t.axis,sillOffset+75,true);
      mesh(new T.CylinderGeometry(4,2,2,16),gold,"dts-track-head","SPPK 4x20",x,52,t.axis,sillOffset+75,true);
    }
  }
  if(iso){
    for (const [x,sign] of [[0,-1],[d.length-50,1]]) for(const loop of d.chambers){
      sweep(loop,x,50,seal,"dts-end",iso.endSet??"PE35 controleren",sillOffset);
      group.children.at(-1).userData.endShift=sign*76;
    }
  }
  function cadNeut(b){
    // Extrude the rounded plan and remove the actual upper silhouette. Use
    // the outer shell only: the neut does not fill the hollow webs.
    const plan=new T.Shape(ring(b.plan.map(([x,z])=>[x,-z])));
    if(buva) for(const [x,z] of b.axes){
      const hole=new T.Path();
      hole.absarc(x-b.x,-z,(iso?.neutBore??12)/2,0,Math.PI*2,false);
      plan.holes.push(hole);
    }
    const slab=(lo,hi)=>new T.ExtrudeGeometry(plan,{depth:hi-lo,bevelEnabled:false,curveSegments:24})
      .rotateX(-Math.PI/2).translate(0,lo,0);
    const section=(d.slideLeft?b.x>0:b.x===0) && d.fixedSection?.length ? d.fixedSection:d.section;
    // The front face of the hybrid part leans by <0.003 mm.
    // Extend only the cutter beyond the plan to prevent a foil at Z0.
    const cutter=d.backing?.length?section.map(([h,z])=>[h,z<0.003 && h<44?-0.01:z]):section;
    const tool=new T.ExtrudeGeometry(new T.Shape(ring(cutter)),
      {depth:b.width+24,bevelEnabled:false});
    tool.applyMatrix4(new T.Matrix4().set(0,0,1,-12, 1,0,0,0, 0,1,0,0, 0,0,0,1));
    // The recessed underside of the hybrid shell reaches H25. Start
    // inside its solid envelope to avoid cutting a second, loose lower plate.
    mesh(subtract(slab(d.backing?.length?27:15,start-sealH),[tool]),block,"dts-neut",b.article,b.x,0,0,-95);
    mesh(slab(start-sealH,start),seal,"dts-seal","",b.x,0,0,-10);
    if(checkAxes.length){
      const warning=mat(0xe74428);
      for(const z of checkAxes)
        mesh(new T.BoxGeometry(15,1.2,1.2),warning,"dts-conflict","Z"+z,b.x+b.width/2,start-sealH+0.9,z,-95,true);
    }
  }
  for(const b of d.blocks){
    if(d.bores.length) drilled("Neut",b,block,"dts-neut",b.article,-95);
    if(d.cad || d.lift) cadNeut(b);
    const breaks=d.cad||d.lift?[]:[...new Set([...d.section,...b.plan].map(p=>p[1]))].sort((a,b)=>a-b);
    for(let i=1;i<breaks.length;i++){
      const lo=breaks[i-1],hi=breaks[i],mid=(lo+hi)/2;
      const top=crossings(d.section,mid).at(-1);
      const [l,r]=crossings(b.plan,mid).map(f=>f(mid));
      if(!d.bores.length) sweep([[top(lo),lo],[top(hi),hi],[start-sealH,hi],[start-sealH,lo]],b.x+l,r-l,block,"dts-neut",b.article,-95);
      sweep([[start-sealH,lo],[start-sealH,hi],[start,hi],[start,lo]],b.x+l,r-l,seal,"dts-seal","", -10);
    }
    for(const [x,z] of b.axes??d.depths.map(z=>[b.x+b.width/2,z])){
      if(d.supplier==="Holonite"||buva){
        const stop=iso&&b.x>0&&b.x+b.width<d.length;
        const radius=buva?3:2;
        const seat=iso?iso.screwSeats[z===(d.depths?.[0]??30)?0:1]:0;
        const mid=iso?seat+50:start/2;
        mesh(new T.CylinderGeometry(radius,radius,iso?100:start,24),gold,"dts-axis",d.fixing,x,mid,z,-121-mid,!iso);
        if(iso)mesh(new T.CylinderGeometry(6.95,6.95,1.3,36),gold,"dts-head","50.04.380",x,seat-0.65,z,-121-mid);
        if(d.pilot) mesh(new T.CylinderGeometry(d.pilot/2,d.pilot/2,buva?52:42,24),plug,"dts-plug",d.fixing,x,buva?start+26:32,z,buva?32-start-26:0,!buva);
        if(stop)mesh(new T.CylinderGeometry(9.5,9.5,17,28),seal,"dts-cap","19x17",x,8.5,z,sillOffset-18);
        continue;
      }
      if(d.lift){
        mesh(new T.CylinderGeometry(2,2,start,24),gold,"dts-axis",d.fixing,x,start/2,z,-155,true);
        continue;
      }
      // Bore envelope, not a model of proprietary screw thread or plug.
      mesh(new T.CylinderGeometry(7,7,75,28),plug,"dts-plug",464441,x,134.5,z,-91,true);
      mesh(new T.CylinderGeometry(7,7,97,28),gold,"dts-axis",464440,x,48.5,z,-155,true);
      if(!d.bores.length) mesh(new T.CylinderGeometry(7,7,0.6,28),gold,"dts-centre",464440,x,0,z,sillOffset);
    }
  }
  for(const x of d.anchors){
    if(buva){
      mesh(new T.CylinderGeometry(2,2,15,12),blue,"dts-batten","",x,-8,depth/2,sillOffset,true);
    }else{
      mesh(new T.BoxGeometry(24,3,depth),blue,"dts-anchor","",x,-2,depth/2,sillOffset,true);
      mesh(new T.BoxGeometry(24,42,3),blue,"dts-bracket","",x,-23,depth-1.5,sillOffset,true);
    }
  }
  if(!d.drain && d.supplier){
    const [outside,high]=d.runoff;
    const rise=high[0]-outside[0],run=high[1]-outside[1];
    const spans=d.track ? [d.track.sliding,...(d.fixedSection?.length?[]:[d.track.fixed])] : null;
    const xs=spans?spans.map(([a,b])=>(a+b)/2):d.blocks.slice(0,-1).map(b=>b.x+b.width+25);
    for (const x of xs){
      const flow=new T.CylinderGeometry(1.5,1.5,Math.hypot(run,rise),16).rotateX(Math.PI/2-Math.atan2(rise,run));
      mesh(flow,water,"dts-runoff","",x,outside[0]+rise/2+3,outside[1]+run/2,sillOffset,true);
      if(d.track){
        // Reference path over the exterior lip. No unverified holes in the section.
        const end=outside[1]-16;
        mesh(new T.CylinderGeometry(1.5,1.5,16,16).rotateX(Math.PI/2),water,"dts-runoff","Uitloop vrijhouden",x,outside[0]+3,end+8,sillOffset,true);
        mesh(new T.CylinderGeometry(1.5,1.5,19,16),water,"dts-runoff","Uitloop",x,outside[0]-6,end,sillOffset,true);
        mesh(new T.ConeGeometry(4,10,16).rotateX(Math.PI),water,"dts-runoff","Uitloop",x,outside[0]-20,end,sillOffset,true);
      }else mesh(new T.ConeGeometry(4,10,16).rotateX(-Math.PI/2),water,"dts-runoff","",x,outside[0]+3,outside[1]+2,sillOffset,true);
    }
  }
}

export function inspectDts(group,on){
  for(const part of group.children){
    if(part.userData.role==="wall") part.visible=!on;
    if(!on&&part.userData.role==="frame-member")part.visible=true;
    const {baseY,offset,inspect}=part.userData;
    if(baseY===undefined || !part.userData.role?.startsWith("dts-")) continue;
    part.position.y=baseY+(on?offset:0);
    if(part.userData.pull){
      part.userData.closedZ??=part.position.z;
      part.position.z=part.userData.closedZ+(on?part.userData.pull:0);
    }
    if(part.userData.endShift){
      part.userData.closedX??=part.position.x;
      part.position.x=part.userData.closedX+(on?part.userData.endShift:0);
    }
    part.visible=!inspect||on;
  }
}
// HAUTAU 500436D. Angles/positions without a machine datum are review geometry.
function hautau(T,group,d,height,mesh,sweep,subtract,sill,alloy,seal,gold,water){
  const h=d.hardware,t=d.track, sign=d.slideLeft?1:-1;
  const edge=h.handleX-sign*45.5, y=50+h.gh;
  const box=(x,y,z)=>new T.BoxGeometry(x,y,z);
  const fixedStart=d.slideLeft?d.length-56.5-h.buildUp:56.5;
  sweep(d.section,5,h.sill,sill,"dts-sill","TT2.1",-245);
  sweep(h.support[0],fixedStart,h.buildUp,alloy,"dts-support","Opbouwprofiel",-177);
  sweep(t.rail,t.span[0],t.span[1]-t.span[0],alloy,"dts-track","LS23",-182);
  for(const x of [2.5,d.length-2.5])mesh(box(5,50,164),seal,"dts-end","Eindkap",x,25,82,-245);
  // Two carriages, each with a tandem wheel pair. Only their transverse fit is dimensioned.
  for(const [i,x] of t.rollers.entries()){
    for(const delta of [-100,100]){
      mesh(new T.CylinderGeometry(22,22,9,48).rotateX(Math.PI/2),seal,"dts-wheel","302311",x+delta,84.5,t.axis,-116);
      mesh(new T.CylinderGeometry(4,4,22,24).rotateX(Math.PI/2),gold,"dts-axle","As",x+delta,84.5,t.axis,-116);
    }
    for(const side of [-1,1]) mesh(box(266,33,2),alloy,"dts-truck",i?"Volgwagen":"Greepwagen",x,88,t.axis+side*9,-116);
    mesh(box(266,2,20),alloy,"dts-carrier","Wagenplaat",x,106,t.axis,-116);
  }
  mesh(box(h.rod,11,8),gold,"dts-rod","Verbindingsstang",edge+sign*h.fb/2,88,t.axis,-116);
  for(const x of t.rollers) mesh(box(44,14,12),alloy,"dts-link","Koppeling",x+sign*(x===t.rollers[0]?148:-148),88,t.axis,-116);
  const part=(geo,m,role,name,x,H,z,pull=0)=>{
    mesh(geo,m,role,name,x,H,z,0);
    group.children.at(-1).userData.pull=pull;
  };
  part(box(3,h.drive,22),alloy,"dts-drive","Voorplaat",edge+sign*1.5,107+h.drive/2,127,77);
  part(box(57,172,18),seal,"dts-case","Slotkast",edge+sign*31,y-20,127,77);
  for(const v of h.bolts){
    part(new T.CylinderGeometry(5,5,74,24).rotateZ(Math.PI/2),gold,"dts-bolt",v===250?"Ventilatiepen":"Sluitpen",edge-sign*28,v+65,127,38);
  }
  part(box(32,162,9),alloy,"dts-handle","246227",h.handleX,y,168.5,105);
  part(new T.CylinderGeometry(10,10,57,24).rotateX(Math.PI/2),alloy,"dts-spindle","Kruk",h.handleX,y,201,105);
  part(box(20,178,21),alloy,"dts-lever","Kruk gesloten",h.handleX,y+85,226,105);
  for(const [v,diam] of h.bore){
    mesh(new T.CylinderGeometry(diam/2,diam/2,23,32).rotateX(Math.PI/2),gold,"dts-bore","Greep D"+diam,h.handleX,v+50,152.5,0,true);
  }
  const cup=capsule(T,14);
  const hollow=capsule(T,13,10);
  part(subtract(cup,[hollow.translate(0,0,-1)]),alloy,"dts-cup","Buitenkom",h.handleX,y,96,-92);
  // Isolated drilling sample 500300. Never cut into the assembly section.
  const length=h.buildUp;
  const sample=box(length,18,114).translate(length/2,0,57);
  const drills=[];
  for(const x of h.drainSample[0]){
    drills.push(new T.CylinderGeometry(4,4,114,32).rotateX(Math.PI/2-.05).translate(x,0,53));
  }
  for(const x of h.drainSample[1]) drills.push(new T.CylinderGeometry(4,4,18,32).translate(x,5,24.5));
  // Disjoint cutter sets are handled separately when a station coincides.
  const row=drills.splice(h.drainSample[0].length);
  mesh(subtract(subtract(sample,drills),row),water,"dts-drain-sample","500300 proefstuk",fixedStart,0,-135,-300,true);
}
function capsule(T,depth,r=13){
  const path=new T.Shape();
  path.moveTo(-r,-33);path.lineTo(-r,33);
  path.absarc(0,33,r,Math.PI,0,true);
  path.lineTo(r,-33);path.absarc(0,-33,r,0,-Math.PI,true);
  return new T.ExtrudeGeometry(path,{depth,bevelEnabled:false,curveSegments:18});
}

// Local origin is the centre of a 92 x 68 stile. Use the spindle as vertical datum.
export function ttTimber(T,part,d,isStile,isLock){
  const h=d.hardware,sign=d.slideLeft?1:-1;
  const cut=(tools)=>{
    const blank=part.geometry;
    const merged=mergeGeometries(tools);
    const evaluator=new Evaluator();
    evaluator.useGroups=false;
    evaluator.useCDTClipping=true;
    blank.clearGroups();
    part.geometry=evaluator.evaluate(new Brush(blank,part.material),new Brush(merged,part.material),SUBTRACTION).geometry;
    for(const g of [blank,merged,...tools])g.dispose();
  };
  // Bottom track groove. Transverse axis 127, 3 mm towards the exterior.
  cut([new T.BoxGeometry((isStile?92:h.fb)+2,58,22).translate(0,-(isStile?h.fh:92)/2+28,-3)]);
  if(!isLock)return;
  const x=-sign*.5,y=h.gh-h.fh/2;
  cut([capsule(T,15).translate(x,y,-35)]);
  // Diameter 200 side cutter, 62 mm reach, 22 mm wide, centres GH-70 and GH+30.
  const path=new T.Shape();
  path.moveTo(-100,-70);
  path.absarc(0,-70,100,Math.PI,2*Math.PI,false);
  path.lineTo(100,30);
  path.absarc(0,30,100,0,Math.PI,false);
  const slot=new T.ExtrudeGeometry(path,{depth:22,bevelEnabled:false,curveSegments:36});
  cut([slot.translate(-sign*84,y,-14)]);
  cut(h.bore.map(([v,diam])=>new T.CylinderGeometry(diam/2,diam/2,32,40).rotateX(Math.PI/2).translate(x,v-h.fh/2,21)));
}
