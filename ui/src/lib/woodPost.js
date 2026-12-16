// Offline inspection of top-face blind drilling only. Never send directly to a controller.
export const woodTargets=["Biesse Rover · CIX","HOMAG / WEEKE · woodWOP","SCM / Morbidelli · Xilog Plus","SCM Accord · Maestro XCS"];
const mm=n=>String(+n.toFixed(3));
export function woodBlocks(s,m){
  const [a,b,c]=s.size.map(mm);
  const target=woodTargets.indexOf(m.target);
  if(target===0){
    // Top face, corner 1. Y increases from the rear edge.
    const lines=["BEGIN ID CID3"," REL=5.0","END ID","BEGIN MAINDATA"," LPX="+a," LPY="+b," LPZ="+c,"END MAINDATA"];
    for(const [i,h] of s.holes.entries()){
      const values={SIDE:0,CRN:'"1"',X:mm(h.x),Y:mm(s.size[1]-h.y),Z:0,DP:mm(h.depth),DIA:mm(h.diameter),THR:0,ID:'"P'+(i+1)+'"'};
      lines.push("BEGIN MACRO"," NAME=BG",...Object.entries(values).map(([k,v])=>" PARAM,NAME="+k+",VALUE="+v),"END MACRO");
    }
    return lines;
  }
  if(target===1){
    const attrs=o=>Object.entries(o).map(([k,v])=>k+'="'+v+'"');
    const lines=["[H",...attrs({VERSION:"4.0",INCH:0,MAT:m.model}),"[001",...attrs({L:a,W:b,T:c}),
      "<100 \\WerkStck\\",...attrs({LA:"L",BR:"W",DI:"T",FNX:0,FNY:0})];
    for(const h of s.holes)lines.push("<102 \\BohrVert\\",...attrs({XA:mm(h.x),YA:mm(h.y),BM:"LS",TI:mm(h.depth),DU:mm(h.diameter),F_:"STANDARD"}));
    return [...lines,"!"];
  }
  if(target===2)return ["H DX"+a+" DY"+b+" DZ"+c+" -A *MM /DEF",
    ...s.holes.map(h=>"B X"+mm(h.x)+" Y"+mm(h.y)+" Z"+mm(h.depth)+" T"+m.tool)];
  if(target===3)return ['CreateFinishedWorkpieceBox("OFS",'+[a,b,c].join(",")+');','SelectWorkplane("Top");',
    ...s.holes.map((h,i)=>'CreateDrill("B'+(i+1)+'",'+[h.x,h.y,h.depth,h.diameter].map(mm).join(",")+');')];
  throw Error("Onbekend houtformaat.");
}

// Recover the projected hole pattern independently of the block writer.
export function readPattern(lines,m){
  const text=lines.join("\n");
  const values=(s,re)=>Object.fromEntries(Array.from(s.matchAll(re),a=>[a[1],Number(a[2])]));
  const target=woodTargets.indexOf(m.target);
  if(target===0){
    const {LPX,LPY,LPZ}=values(text,/ (LP[XYZ])=([\d.]+)/g);
    const holes=Array.from(text.matchAll(/BEGIN MACRO\n NAME=BG\n([\s\S]*?)END MACRO/g),match=>{
      const v=values(match[1],/PARAM,NAME=(\w+),VALUE="?([\d.]+)/g);
      if(v.SIDE!==0||v.CRN!==1||v.Z!==0||v.THR!==0)throw Error("Ander CIX-vlak of type boring.");
      return [v.X,LPY-v.Y,v.DIA,v.DP];
    });
    return {size:[LPX,LPY,LPZ],holes};
  }
  if(target===1){
    const [head,...rows]=text.split("<102 \\BohrVert\\");
    const attrs=s=>values(s,/^(\w+)="([\d.]+)"$/gm);
    const {L,W,T}=attrs(head);
    return {size:[L,W,T],holes:rows.map(r=>{
      if(!r.includes('BM="LS"'))throw Error("Geen blinde boring.");
      const {XA,YA,DU,TI}=attrs(r);
      return [XA,YA,DU,TI];
    })};
  }
  if(target===3){
    if(lines[1]!=='SelectWorkplane("Top");')throw Error("Ander Maestro-vlak.");
    const args=line=>line.slice(line.indexOf(",")+1,-2).split(",").map(Number);
    return {size:args(lines[0]),holes:lines.slice(2).map(line=>{
      const [x,y,depth,d]=args(line);return [x,y,d,depth];
    })};
  }
  if(target!==2)throw Error("Geen ondersteund formaat.");
  const {DX,DY,DZ}=values(lines[0],/ (D[XYZ])([\d.]+)/g);
  return {size:[DX,DY,DZ],holes:lines.slice(1).map(line=>{
    const {X,Y,Z,T}=values(line,/ ([XYZT])([\d.]+)/g);
    if(T!==m.tool)throw Error("Ander boornummer.");
    return [X,Y,m.diameter,Z];
  })};
}
export function checkPattern(s,m){
  const p=readPattern(s.blocks,m);
  const same=(a,b)=>a.length===b.length&&a.every((v,i)=>Number.isFinite(v)&&Math.abs(v-b[i])<.00051);
  if(!same(p.size,s.size)||s.holes.length!==p.holes.length||s.holes.some(({x,y,diameter,depth},i)=>
    !same(p.holes[i],[x,y,diameter,depth])))throw Error("Teruggelezen boorbeeld wijkt af.");
}
