// Supplier DXF coordinates are (depth,height,bulge). Keep arc primitives on
// round trip. Separate review layers deliberately carry no toolpath metadata.
export function sillControlDxf(d) {
  if((!d?.cad && !d?.drain && !d?.lift) || d.issue || !d.blocks?.length) throw new Error("Geen geldige CAD-doorsnede");
  return controlDrawing(d,null);
}
export function studyDxf(h){
  if(!h || h.issue)throw new Error("Geen geldig beslagdetail");
  return controlDrawing(null,h);
}
function controlDrawing(d,study){
  const out=[];
  const put=(...args)=>out.push(...args);
  const decimal=n=>{
    if(!Number.isFinite(n))throw new Error("Ongeldige CAD-maat");
    return Number(n.toFixed(10)).toString();
  };
  const clean=s=>String(s).replace(/[^ -~]/g," ");
  put(0,"SECTION",2,"HEADER",9,"$ACADVER",1,"AC1015",9,"$INSUNITS",70,4,0,"ENDSEC");
  const layers={VRIJE_CONTOUR:30,WAGENGROEF:4,ORDERMAL:3,PROFIEL:7,KAMERS:5,NEUT:3,ASSEN:2,CONTROLE:1,INFO:7,ONDERZIJDE:4,BOVENWAND:6,AFVOER:4,VAST:3,ACHTERHOUT:30,GREEP:2,KOM:4,KAST:30,SLUITPEN:1,PROEFSTUK:5,OPBOUW:3,LOOPRAIL:30,BESLAG:2,VULSTRIP:3};
  put(0,"SECTION",2,"TABLES",0,"TABLE",2,"LAYER",5,"2",330,"0",100,"AcDbSymbolTable",70,Object.keys(layers).length);
  for(const [name,color] of Object.entries(layers))
    put(0,"LAYER",100,"AcDbSymbolTableRecord",100,"AcDbLayerTableRecord",2,name,70,0,62,color,6,"CONTINUOUS");
  put(0,"ENDTAB",0,"ENDSEC",0,"SECTION",2,"ENTITIES");
  function entity(type,layer,cls){put(0,type,100,"AcDbEntity",8,layer,100,cls)}
  function loop(layer,points){
    entity("LWPOLYLINE",layer,"AcDbPolyline");
    put(90,points.length,70,1);
    for(const [x,y,b=0] of points)put(10,decimal(x),20,decimal(y),42,decimal(b));
  }
  function text(x,y,value,layer="INFO"){
    entity("TEXT",layer,"AcDbText");put(10,x,20,y,40,4,1,clean(value),100,"AcDbText");
  }
  function cross(x,y,layer){
    for(const [u,v] of [[7,0],[0,7]]){
      entity("LINE",layer,"AcDbLine");
      put(10,decimal(x-u),20,decimal(y-v),11,decimal(x+u),21,decimal(y+v));
    }
  }
  function circle(x,y,diameter,layer){
    entity("CIRCLE",layer,"AcDbCircle");
    put(10,decimal(x),20,decimal(y),40,decimal(diameter/2));
  }
  if(study){
    const h=study;
    text(0,182,h.title+" / FB "+h.input.fb+" / FH "+h.input.fh+" / CONTROLE - GEEN CNC","CONTROLE");
    text(0,171,h.source);
    text(0,160,"Greepas lokaal 0,0 / GH "+h.gh+" vanaf "+h.datum);
    const rect=(layer,x,y,w,l)=>loop(layer,[[x,y],[x+w,y],[x+w,y+l],[x,y+l]]);
    const slot=(layer,x,y,w,l)=>{
      const r=w/2,a=(l-w)/2;
      loop(layer,[[x+r,y-a],[x+r,y+a,1],[x-r,y+a],[x-r,y-a,1]]);
    };
    if(h.installed){
      const m=h.installed,r=m.moving;
      // Model space: upper left frame origin, DXF positive Y points up.
      const x=m.handle_x,y=-m.handle_y,edge=m.left?r.x:r.x+r.width,sign=m.left?1:-1;
      for(const leaf of [r,m.fixed])for(const s of [0,m.stile]){
        rect("PROFIEL",leaf.x+s,-leaf.y-leaf.height+s,leaf.width-2*s,leaf.height-2*s);
      }
      cross(x,y,"ASSEN");
      for(const [dy,d] of h.holes)circle(x,y+dy,d,"GREEP");
      if(h.cup)slot("KOM",x,y,h.cup[0],h.cup[1]);
      const right=Math.max(r.x+r.width,m.fixed.x+m.fixed.width)+120;
      rect("PROFIEL",right-m.depth/2,-r.y-r.height,m.depth,r.height);
      if(h.pocket){
        const [w,l,d,dy]=h.pocket;
        if(h.input.system==="si"){
          const angle=Math.acos(.38),reach=Math.sqrt(100**2-38**2);
          loop("KAST",[[edge,y-70-reach,sign*Math.tan(angle/4)],[edge+sign*d,y-70],[edge+sign*d,y+30,sign*Math.tan(angle/4)],[edge,y+30+reach]]);
          rect("KAST",right-w/2,y+dy-l/2,w,l);
        }else slot("KAST",right,y+dy,w,l);
      }
      if(h.mills){
        const [a,b,c]=h.mills;
        for(const [u,l] of [[0,a],[a+c,b]]){
          const start=m.left?edge+u:edge-u-l;
          if(h.input.mount.roller_slot)rect("KAST",start,-r.y-r.height,l,h.input.mount.roller_slot[1]);
          else for(const station of [start,start+l])cross(station,-r.y-r.height,"ASSEN");
        }
      }
      if(h.tooling){
        const t=h.tooling,baseline=-r.y-r.height-200,at=u=>edge+sign*u;
        rect("PROFIEL",r.x,baseline-m.depth/2,r.width,m.depth);
        text(r.x,baseline+m.depth/2+22,"Onderzijde / X vanaf sluitkant / Z positief naar binnen");
        for(const [i,{points,depth}] of (t.contours??[]).entries()){
          loop("VRIJE_CONTOUR",points.map(([x,z])=>[at(x),baseline+z]));
          text(at(points[0][0]),baseline-m.depth/2-9,"F"+(i+1)+" diep "+depth);
        }
        for(const [u,l,w,d] of t.pockets){
          const a=Math.min(at(u),at(u+l)),b=a+l,k=w/2;
          const openA=Math.abs(a-r.x)<.001,openB=Math.abs(b-r.x-r.width)<.001;
          const x1=openA?a:a+k,x2=openB?b:b-k;
          loop("WAGENGROEF",[[x1,baseline-k],[x2,baseline-k,openB?0:1],[x2,baseline+k],[x1,baseline+k,openA?0:1]]);
          text(a,baseline-m.depth/2-20,"B "+w+" / diep "+d);
        }
        for(const [u,z,d,total] of t.drills){
          circle(at(u),baseline+z,d,"ORDERMAL");
          text(at(u),baseline+m.depth/2+8,"D"+d+" diep "+total);
        }
        for(const u of t.axes)cross(at(u),baseline,t.drills.length?"ASSEN":"CONTROLE");
        for(const u of t.review)cross(at(u),baseline,"CONTROLE");
        const ref=h.input.mount.jig?.reference??"Geen ordermal. CONTROLE is geen boorlaag.";
        text(r.x,baseline-m.depth/2-40,ref,"CONTROLE");
        t.hold.forEach((s,i)=>text(r.x,baseline-m.depth/2-55-i*12,s,"CONTROLE"));
      }
      text(0,40,m.member+" / "+h.title+" / GEEN CNC","CONTROLE");
      text(0,29,"Nulpunt linksboven / DXF Y omhoog / X "+x+" Y "+y+" Z vanaf buiten "+m.axis);
      text(0,18,m.source);
      text(right-50,18,"Sluitkant / SI toont slag zonder uitloop");
      [...h.rows,...h.holds].forEach((row,i)=>text(right+130,-20*i,row,i>=h.rows.length?"CONTROLE":"INFO"));
      put(0,"ENDSEC",0,"EOF");
      return out.join("\r\n")+"\r\n";
    }
    for(const [dy,diam] of h.holes)circle(0,dy,diam,"GREEP");
    if(h.cup){
      const [w,l]=h.cup;
      slot("KOM",0,0,w,l);
      const [b,t,,cy]=h.pocket;
      text(70,130,"Kast / apart aanzicht / Y0 = GH");
      if(h.mills)slot("KAST",100,cy,b,t);
      else rect("KAST",100-b/2,cy-t/2,b,t);
    }else{
      rect("BESLAG",-5,-5,10,10);
      rect("BESLAG",-37.5,-100,22,200);
      text(25,75,"U-rail en stift / productmaten");
    }
    if(h.mills){
      const [a,b,c]=h.mills;
      rect("ASSEN",0,-253,h.input.fb,24);
      rect("KAST",0,-253,a,4);rect("KAST",a+c,-253,b,4);
      text(0,-267,"Alleen lengte / hoogte symbolisch");
    }
    [...h.rows,...h.holds].forEach((row,i)=>text(0,-135-i*10,row,i>=h.rows.length?"CONTROLE":"INFO"));
    put(0,"ENDSEC",0,"EOF");
    return out.join("\r\n")+"\r\n";
  }
  (d.cad?.rings??[d.section.map(([h,z])=>[z,h])]).forEach((r,i)=>loop(i?"KAMERS":"PROFIEL",r));
  if(d.hardware){
    const h=d.hardware, t=d.track;
    const origin=320,sign=d.slideLeft?1:-1;
    const xc=origin+sign*45.5;
    text(0,122,"HAUTAU 500436D / "+t.direction+" / VECTOR PDF / GEEN CNC","CONTROLE");
    text(0,110,"Profiel en rail ter controle / H50 / LS23");
    loop("LOOPRAIL",t.rail.map(([v,z])=>[z,v]));
    for(const group of h.support)loop("OPBOUW",group.map(([v,z])=>[z,v]));
    text(216,162,"Greep / GH "+h.gh+" / lokaal Y0 / sluitkant X320");
    for(const [v,diam] of h.bore)circle(xc,v-h.gh,diam,"GREEP");
    const angle=Math.acos(.38),reach=Math.sqrt(100**2-38**2);
    loop("KAST",[[origin,-70-reach,sign*Math.tan(angle/4)],[origin+sign*62,-70],[origin+sign*62,30,sign*Math.tan(angle/4)],[origin,30+reach]]);
    text(216,-185,"Kast D200 / breedte 22 / controleer diepte en aanzet");
    loop("KOM",[[487,-33,1],[513,-33],[513,33,1],[487,33]]);
    text(450,66,"Buitenkom / 26x92x14 op GH");
    text(625,0,"Sluitpennen D10 / X610 / Y0 bovenzijde rail");
    for(const v of h.bolts)circle(610,v,10,"SLUITPEN");
    text(0,-222,"500300 / LOS PROEFSTUK / GEEN BORING IN DORPEL","CONTROLE");
    for(const [i,row] of h.drainSample.entries()){
      text(0,-245-55*i,"Rij "+(i+1)+" D8 / X lokaal");
      for(const x of row)circle(x,-260-55*i,8,"PROEFSTUK");
    }
    d.releaseHolds.forEach((s,i)=>text(0,-350-i*10,s,"CONTROLE"));
    put(0,"ENDSEC",0,"EOF");
    return out.join("\r\n")+"\r\n";
  }
  if(d.backing?.length)loop("ACHTERHOUT",d.backing.map(([h,z])=>[z,h]));
  if(d.cad?.fixed?.length){
    loop("VAST",d.cad.fixed.map(([z,h,t])=>[z+185,h,t]));
    text(185,78,(d.slideLeft?"Vast rechts vanaf X":"Vast links tot X")+decimal(d.split)+" / doorsnede +185 mm");
  }
  if(d.track){
    const t=d.track;
    loop("LOOPRAIL",d.cad?.rail?.length?d.cad.rail:t.rail.map(([h,z])=>[z,h]));
    if(t.strip.length)loop("VULSTRIP",t.strip.map(([h,z])=>[185+z,h]));
    text(0,118,t.direction+" / "+t.source+" / X "+t.span.join(" - ")+" / railas Z"+t.axis);
    text(0,108,t.fixing,"CONTROLE");
    if(t.strip.length)text(185,78,"Optie DPS201R / vulstrip +185 mm");
    const line=(layer,x,y,u,v)=>{entity("LINE",layer,"AcDbLine");put(10,x,20,y,11,u,21,v)};
    line("LOOPRAIL",t.span[0],t.axis-150,t.span[1],t.axis-150);
    for(const x of t.rollers)loop("BESLAG",[[x-15,t.axis-160],[x+15,t.axis-160],[x+15,t.axis-140],[x-15,t.axis-140]]);
    text(0,-174,"Loopwagens schematisch / geen boorpunten. "+t.drainage,"CONTROLE");
    const [[h,z],[k,v]]=d.runoff;
    line("AFVOER",v,k+4,z,h+4);
    for(const dy of [-2,2])line("AFVOER",z,h+4,z+5,h+4+dy);
  }
  text(0,98,"CONTROLE / GEEN CNC-VRIJGAVE / mm","CONTROLE");
  text(0,88,d.cad?d.cad.source+" / "+d.cad.sha.slice(0,12):d.lift?"DTS "+d.article+" / HS-neutoverzicht / maatmodel":"DTS "+d.article+" / maatmodel 20676/24 / geen bron-DXF");
  text(0,78,"Doorsnede Z,H vanaf buitenzijde stijlhout");
  text(0,-3,"Neuten in bovenaanzicht X,Z - Z0 op Y=-150 - assen "+d.fixing);
  for(const b of d.blocks){
    const right=b.x+b.width===d.length;
    const distinct=right&&d.cad?.right?.length;
    const path=distinct?d.cad.right:right||b.x===0?d.cad?.end:b.width===90?d.cad?.wide:d.cad?.mid;
    const points=path?.length?path.map(([x,z,t])=>[b.x+(right&&!distinct?b.width-x:x),z-150,right&&!distinct?-t:t])
      :b.plan.map(([x,z])=>[x+b.x,z-150]);
    loop("NEUT",points);
    text(b.x,-163,b.article);
    for(const [x,z] of b.axes){
      cross(x,z-150,"ASSEN");
      if(d.drain){
        circle(x,z-150,d.bores[0].diameter,"ONDERZIJDE");
        circle(x,z-150,d.bores[2].diameter,"NEUT");
      }
      if(d.isostone){
        circle(x,z-150,d.isostone.neutBore,"NEUT");
        circle(x,z-150,d.isostone.accessDiameter,"ONDERZIJDE");
        circle(x,z-150,d.isostone.upperBore,"BOVENWAND");
      }
    }
    for(const z of d.isostone?.auxiliaryZ??[])cross(b.x+b.width/2,z-150,"CONTROLE");
  }
  if(d.drain){
    const f=d.drain;
    for(const x of f.positions)cross(x,f.inlet[1]-150,"AFVOER");
    for(const side of [-1,1]){
      const offset=side*f.diameter/2/Math.cos(f.angle*Math.PI/180);
      entity("LINE","AFVOER","AcDbLine");
      put(10,0,20,decimal(f.outlet[0]+offset),11,f.inlet[1],21,decimal(f.inlet[0]+offset));
    }
    text(0,-175,"AFVOER D"+f.diameter+" / "+f.angle+" graden. Controleer uitloop en boormal.");
  }
  if(d.isostone)text(0,-175,"Neutschroef Z"+d.isostone.auxiliaryZ.join(" / ")+" ter controle. Geen booropdracht.","CONTROLE");
  (d.releaseHolds??[]).forEach((msg,i)=>text(0,-185-i*9,"STOP "+msg,"CONTROLE"));
  put(0,"ENDSEC",0,"EOF");
  return out.join("\r\n")+"\r\n";
}
