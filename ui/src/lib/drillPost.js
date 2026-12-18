import {woodTargets,woodBlocks,checkPattern} from "./woodPost.js";
// Simulation blocks only. Local +Z points out of the setup face. No spindle or tool changes.
export function drillPost(parts,m){
  const setups=[],excluded=[],errors=[],warnings=[];
  const wood=woodTargets.includes(m.target);
  if(m.target===woodTargets[2]&&(!Number.isInteger(m.tool)||m.tool<=0||m.tool>9999))errors.push("Vul het boornummer voor Xilog in.");
  if(m.target===woodTargets[1]&&!["HOMAG","WEEKE"].includes(m.model))errors.push("Kies het woodWOP-machinemodel.");
  const linux=m.target==="LinuxCNC";
  const positive=v=>Number.isFinite(v)&&v>=.001&&v<=100000;
  if((!wood&&!linux&&m.target!=="Grbl 1.1")||![m.x,m.y,m.z,m.safe,m.feed,m.reach,m.diameter].every(positive))
    return {errors:["Kies een besturing en vul alle positieve machine- en gereedschapsmaten in."],setups,excluded,release:false};
  const dec=n=>String(+n.toFixed(3));
  for(const p of parts){
    const [a,b,t]=p.size;
    const ops=p.ops.flatMap((op,i)=>{
      if(op.kind!=="pz")return [op];
      const [x,y,z]=op.origin;
      const valid=op.pitch===16&&op.diameter===20&&["KH0130-01 fig. 25 p.30","IMO 324 DE v1 §9.3.3 p.78"].includes(op.source)&&
        p.ops.some(v=>v.kind==="handle"&&v.origin[0]===x&&v.origin[1]===y+69&&v.origin[2]===z&&v.depth===op.depth&&
          v.diameter===(op.source.startsWith("KH")?20:18));
      if(!valid){errors.push(p.id+" · ongeldige profielcilinder");return []}
      return [0,16].map(dy=>({...op,kind:"handle",pair:i,origin:[x,y-dy,z]}));
    });
    for(const [i,op] of ops.entries()){
      const id=p.id+" #"+(i+1),[x,y,z]=op.origin;
      const bottom=op.kind==="pilot";
      if(!bottom&&op.kind!=="handle"){excluded.push(id+" · "+op.kind);continue}
      // +X cross +Z = -Y for underside. +Y cross -X = +Z for inside stile.
      const [u,v,w,h,d]=bottom?[x,z,a,t,b]:[y,a-x,b,a,t];
      const face=bottom?"onderzijde · X,Z":"binnenzijde · Y,breedte−X";
      const r=op.diameter/2;
      if(![w,h,d,op.diameter,op.depth].every(positive)||![x,y,z].every(Number.isFinite)||
        (bottom?y!==0:z!==t)||Math.min(u,v,w-u,h-v)<=r||op.depth>=d||
        (p.outline&&(bottom?Math.min(u,w-u)<=op.depth+r:Math.min(u,w-u)<=Math.max(v,h-v)+r))){
        errors.push(id+" · rand, verstek of startvlak");continue;
      }
      for(const prev of ops.slice(0,i)){
        if(op.pair!=null&&op.pair===prev.pair)continue;
        if(prev.kind!==op.kind)continue;
        const [px,py,pz]=prev.origin;
        const distance=Math.hypot(px-x,bottom?pz-z:py-y);
        if(distance<(prev.diameter+op.diameter)/2&&[prev.diameter,op.diameter].includes(m.diameter))
          warnings.push(id+" · overlappende boringen, hartafstand "+dec(distance)+" mm. Controleer freeswijze en volgorde.");
      }
      if(op.diameter!==m.diameter){
        excluded.push(id+" · andere boor Ø"+op.diameter);continue;
      }
      if(w>m.x||h>m.y||m.safe+op.depth>m.z||op.depth>m.reach){
        errors.push(id+" · werkbereik of boordiepte");continue;
      }
      let setup=setups.find(s=>s.id===p.id&&s.face===face);
      if(!setup){
        setup={id:p.id,face,size:[w,h,d],groups:[],holes:[],blocks:["G21 G17 G90 G94 G80","G0 Z"+dec(m.safe)]};
        setups.push(setup);
      }
      if(op.pair!=null&&!setup.groups.some(g=>g.id===op.pair))
        setup.groups.push({id:op.pair,kind:"pz",source:op.source,indices:[setup.holes.length,setup.holes.length+1],pitch:16,overlap:4});
      setup.holes.push({x:u,y:v,depth:op.depth,diameter:op.diameter});
      if(wood)continue;
      const xy="X"+dec(u)+" Y"+dec(v),end="Z-"+dec(op.depth),feed="F"+dec(m.feed);
      if(linux)setup.blocks.push("G98 G81 "+xy+" "+end+" R"+dec(m.safe)+" "+feed,"G80");
      else setup.blocks.push("G0 "+xy,"G1 "+end+" "+feed,"G0 Z"+dec(m.safe));
    }
  }
  if(wood&&!errors.length)for(const setup of setups){
    try{
      setup.blocks=woodBlocks(setup,m);
      checkPattern(setup,m);
    }catch(e){errors.push(e.message)}
  }
  if(!setups.length&&!errors.length)errors.push("Geen boorwerk beschikbaar.");
  return {errors,excluded,warnings,setups:errors.length?[]:setups,release:false};
}
