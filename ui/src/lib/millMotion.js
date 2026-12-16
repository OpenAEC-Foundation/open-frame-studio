// Offline stock coordinates. Segment bounds enclose the complete sweep,
// including oblique links. They may flag false positives near corners.
const round=n=>+n.toFixed(6);
const axisOf=face=>"UVW".indexOf(face[0]);
const pos=n=>Number.isFinite(n)&&n>0;
export const cornerTool={code:"Lie-Nielsen 3/8",edge:9.525,bladeApprox:146.05,steel:"A2",source:"https://www.lie-nielsen.com/products/corner-chisel-3-8?path=corner-chisels"};
export const motionDefaults={holderD:32,holderL:45,stickout:55,clampRise:12,
  approach:25,clearance:2,cornerBevel:4.1,centreCut:true,squareStops:true,cornerEdge:4,cornerReach:40};

function finish(path,item,r,bevel){
  const [lo,hi]=path.box,axis=axisOf(path.face);
  const [x,y]=[0,1,2].filter(k=>k!==axis);
  const [L,H,t]=item.setup.size;
  // Extend only over free edges or into a previously cleared cheek.
  const ends=(k,max)=>{
    const freeV=axis===0&&lo[1]>0&&hi[1]<H&&k===1;
    return [lo[k]+(lo[k]===0||freeV?0:r),hi[k]-(hi[k]===max||freeV?0:r)];
  };
  const [a,b]=ends(x,[L,H,t][x]),[c,d]=ends(y,[L,H,t][y]);
  const corners=Number(a>lo[x])+Number(b<hi[x]);
  const residual=corners*(Number(c>lo[y])+Number(d<hi[y]));
  path.finish={radius:r,corners:residual,remainingArea:round(residual*r*r*(1-Math.PI/4))};
  for(const pass of path.passes){
    pass.perimeter=[[a,c],[b,c],[b,d],[a,d],[a,c]].map(([u,v])=>{
      const p=[...pass.points[0]];p[x]=round(u);p[y]=round(v);return p;
    });
    pass.reliefs=[];
    // Only after all five roughing windows of the end have been processed.
    if(axis!==0||!path.label.endsWith("wang 5")||!bevel)continue;
    for(const op of item.setup.steps.filter(s=>s.kind==="pen behouden"&&s.face===path.face)){
      const [base,top]=op.coords;
      if(2*bevel>=Math.min(top[1]-base[1],top[2]-base[2]))
        throw Error("Afschuining neemt de volledige penrand weg.");
      for(const sy of [1,-1])for(const sz of [1,-1]){
        const v=sy===1?base[1]:top[1],w=sz===1?base[2]:top[2];
        const e=r/Math.SQRT2;
        pass.reliefs.push([[0,bevel],[bevel,0]].map(([dy,dz])=>
          [pass.points[0][0],round(v+sy*(dy-e)),round(w+sz*(dz-e))]));
      }
    }
  }
}

export function sweptGap(p,q,axis,sign,start,end,radius,[lo,hi]){
  let gap=-Infinity;
  for(let k=0;k<3;k++){
    const a=k===axis?(sign>0?start:-end):-radius;
    const b=k===axis?(sign>0?end:-start):radius;
    gap=Math.max(gap,lo[k]-Math.max(p[k],q[k])-b,Math.min(p[k],q[k])+a-hi[k]);
  }
  return gap;
}

export function simulateMotion(item,m,mill){
  const {holderD,holderL,stickout,clampRise,approach,clearance,cornerBevel,centreCut,margin}=m;
  if(![holderD,holderL,stickout,clampRise,approach,clearance].every(pos)||
     !Number.isFinite(margin)||margin<0||!Number.isFinite(cornerBevel)||cornerBevel<0||
     stickout<mill.tool.reach||holderD<mill.tool.diameter||approach<=clampRise+clearance)
    throw Error("Controleer houder, uitsteek, vrije hoogte, klemhoogte en hoekmaat.");
  const [L,H,t]=item.setup.size,ext=item.joinery.ends[0],r=mill.tool.diameter/2;
  const stock=[[-ext,0,0],[L+ext,H,t]];
  const jaws=item.setup.zones.map(([a,b])=>[[a+margin,-clampRise,-clampRise],[b-margin,H+clampRise,t+clampRise]]);
  const pads=mill.clamps.map(c=>[[c.u[0],c.v[0],c.face==="W+"?t:-clampRise],
    [c.u[1],c.v[1],c.face==="W+"?t+clampRise:0]]);
  const report={release:false,holderD,holderL,stickout,clampRise,approach,clearance,cornerBevel,centreCut:centreCut===true,
    jaws,pads,minGap:Infinity,segments:0,entries:0,links:0,reliefs:0,hits:[],hitCount:0};
  report.changes=[];
  let previous=null;
  for(const path of mill.paths){
    finish(path,item,r,cornerBevel);
    const axis=axisOf(path.face),sign=path.face[1]==="+"?1:-1;
    const fixtures=path.phase==="langs"?pads:jaws;
    const outer=stock[sign>0?1:0][axis]+sign*approach;
    const clear=p=>p.map((v,k)=>k===axis?outer:v);
    const group=path.phase+path.face;
    path.minGap=Infinity;
    function segment(p,q,stage){
      report.segments++;
      const test=(label,gap)=>{
        path.minGap=Math.min(path.minGap,gap);
        if(gap+1e-8<clearance){
          report.hitCount++;
          if(report.hits.length<24)report.hits.push({path:path.label,stage,label,gap:round(gap),p,q});
        }
      };
      const holder=box=>sweptGap(p,q,axis,sign,stickout,stickout+holderL,holderD/2,box);
      const cutter=box=>sweptGap(p,q,axis,sign,0,stickout,r,box);
      test("houder / werkstuk",holder(stock));
      if(stage==="verplaatsen")test("frees / werkstuk",cutter(stock));
      fixtures.forEach((box,i)=>{
        test("houder / klem "+(i+1),holder(box));
        test("frees / klem "+(i+1),cutter(box));
      });
    }
    const park=p=>p.map((v,k)=>k===axis?outer+sign*(holderL+stickout+clampRise):v);
    if(previous&&previous.group!==group){
      const entry=clear(path.passes[0].points[0]),restart=park(entry);
      segment(restart,entry,"herstart");
      report.changes.push({from:previous.group,to:group,kind:previous.phase===path.phase?"omkeren":"omspannen",
        retract:[previous.exit,previous.park],resume:[restart,entry],release:false});
    }
    for(const pass of path.passes){
      pass.moves=[];
      report.reliefs+=pass.reliefs.length;
      for(const [index,points] of [pass.points,pass.perimeter,...pass.reliefs].entries()){
        const entry=clear(points[0]),exit=clear(points.at(-1));
        const from=previous?.group===group?previous.exit:null;
        if(from){segment(from,entry,"verplaatsen");report.links++}
        segment(entry,points[0],"inloop");report.entries++;
        for(let i=1;i<points.length;i++)segment(points[i-1],points[i],index===0?"ruwen":index===1?"omtrek":"afschuinen");
        segment(points.at(-1),exit,"terugtrekken");
        pass.moves.push({from,entry,exit});
        previous={group,exit,phase:path.phase,park:park(exit)};
      }
    }
    const next=mill.paths[mill.paths.indexOf(path)+1];
    if(!next||next.phase+next.face!==group)segment(previous.exit,previous.park,"parkeren");
    path.minGap=round(path.minGap);
    report.minGap=Math.min(report.minGap,path.minGap);
  }
  if(report.hitCount)mill.issues.push(report.hitCount+" onderschrijdingen van de vrije afstand. Controleer de gesimuleerde bewegingen.");
  if(!report.centreCut)mill.issues.push("Axiale inloop vereist een daarvoor geschikte frees.");
  if(!item.joinery.host&&cornerBevel<r)mill.issues.push("Penhoek niet passend bij de gesimuleerde gatradius.");
  if(item.joinery.host){
    const path=mill.paths.find(p=>p.phase==="langs");
    if(path?.finish.corners===2){
      const [lo,hi]=path.box,depth=hi[2]-lo[2],plus=path.face==="W+";
      const v=lo[1]===0?hi[1]:lo[1],dv=lo[1]===0?-r:r;
      const catalogue=m.catalogueChisel===true;
      const edge=catalogue?cornerTool.edge:m.cornerEdge;
      const valid=m.squareStops===true&&pos(m.cornerReach)&&m.cornerReach>=depth&&
        (catalogue?edge>=r&&m.cornerReach<=cornerTool.bladeApprox:edge===r)&&hi[0]-lo[0]>=2*edge&&hi[1]-lo[1]>=edge&&
        (lo[1]===0||hi[1]===H)&&(plus?hi[2]===t:lo[2]===0);
      path.finish.afterArea=path.finish.remainingArea;
      if(valid){
        // The square is tangent to the circular tool envelope. Only the
        // material outside the quarter circle remains for the bench.
        report.tool=catalogue?cornerTool:null;
        report.benchEvidence=m.benchReport?.trim?.()||null;
        if(!report.benchEvidence)mill.issues.push("Meetrapport van bruikbaar bereik, snede en proefhoek ontbreekt.");
        report.stops=[lo[0],hi[0]].map((u,i)=>{
          const du=i?-r:r;
          return {face:path.face,corner:[u,v,plus?t:0],arcCentre:[u+du,v+dv],
            bottom:plus?lo[2]:hi[2],edge,cutEnds:[[u+(i?-edge:edge),v],[u,v+Math.sign(dv)*edge]],reach:m.cornerReach,
            volume:round(depth*r*r*(1-Math.PI/4)),release:false};
        });
        path.finish.afterArea=0;
        report.changes.push({kind:"werkbank",from:previous.group,to:"hoekbeitel"+path.face,
          retract:[previous.exit,previous.park],resume:null,release:false});
        mill.issues.push("Hoekbeitel op aparte werkbank. Controleer opspanning, diepte en beide hoeken op proefstuk.");
      }else mill.issues.push("Binnenradius van gestopte sponning blijft staan. Controleer beitelmaat en bereik.");
    }else mill.issues.push("Gestopte sponning niet herkend. Controleer de eindvorm.");
  }
  report.changes.forEach((c,i)=>{
    c.id=item.id+"/"+(i+1);
    c.required=["stilstand","vrije positie",c.kind,"opspanning","nulpunt","gereedschap","proefstuk"];
  });
  mill.issues.push("Controleer passing, opspanning, asbereik, spil en herpositionering tussen vlakken op de installatie.");
  return report;
}
