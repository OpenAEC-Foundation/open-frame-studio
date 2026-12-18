// All dimensions in mm. Positive Y is down from the plate or strike head.
// Single closed-door pose. Neither the edge bevel nor moving loads are inferred.
export const boltFields=[
  ["centre","Hart vanaf voorplaatkop"],["height","Schoothoogte"],["width","Schootbreedte"],
  ["throwMm","Uitsteek vanaf voorplaat"],["window","Hart vanaf komkop"],
  ["clearHeight","Vrije hoogte"],["clearWidth","Vrije breedte"],
  ["clearDepth","Vrije diepte vanaf komvlak"],["lateral","Zijdelingse afwijking kom"]
];
// Alternative datums on a measured jig. No automatic values from screw length.
export function measuredOrder({length,secondFromFoot,totalDepth,opening,lower}){
  const mm=n=>+n.toFixed(3);
  return {
    second:Number.isFinite(secondFromFoot)&&secondFromFoot>0&&secondFromFoot<length?mm(length-secondFromFoot):null,
    pilot:Number.isFinite(totalDepth)&&totalDepth>4&&totalDepth<=50?mm(totalDepth-4):null,
    tail:Number.isFinite(opening)&&opening>=18+lower/2?mm(opening-9-lower/2):null
  };
}
export function boltFit(l){
  const pair=l.bolts,c=l.strike;
  if(!Array.isArray(pair)||pair.length!==2||!c)return null;
  const results=[];
  for(const [i,b] of pair.entries()){
    if(!b||!boltFields.every(([key])=>Number.isFinite(b[key]))||
      b.height<=0||b.width<=0||b.width>=25||b.throwMm<=0||b.throwMm>60||
      b.centre<=b.height/2||b.centre+b.height/2>=l.length||b.clearWidth<=0||
      b.clearWidth>25||b.clearHeight<=0||b.clearDepth<=0||b.clearDepth>26||
      b.window<=b.clearHeight/2||b.window+b.clearHeight/2>=192||
      Math.abs(b.lateral)+b.clearWidth/2>12.5)return null;
    const dy=l.plateTop+b.centre-c.start-b.window;
    const reach=b.throwMm-3; // leaf at u=53, seat at u=50, both flush
    const vertical=(b.clearHeight-b.height)/2;
    const margins={boven:vertical+dy,onder:vertical-dy,
      zijkant:(b.clearWidth-b.width)/2-Math.abs(b.lateral),bodem:b.clearDepth-reach};
    // Check the limiting corner against the actual rounded wood pocket too.
    const local=l.plateTop+b.centre-c.start;
    const stages=c.zEnd==null?[[0,24]]:[[0,10],[c.zEnd,26]];
    let wood=-Infinity;
    for(const [end,depth] of stages){
      if(reach>depth)continue;
      const r=c.width/2;
      const overshoot=Math.max(0,Math.abs(local-c.offset-c.length/2)+b.height/2-(c.length/2-end-r));
      wood=Math.max(wood,Math.min(depth-reach,r-Math.hypot(overshoot,b.width/2)));
    }
    margins.hout=Number.isFinite(wood)?wood:(c.zEnd==null?24:26)-reach;
    const free=reach>0&&Object.values(margins).every(v=>v>0);
    const fmt=v=>Math.abs(v)<.000001?"0":String(+v.toFixed(3));
    results.push({name:i?"Nacht":"Dag",margins,free,reach,dy,
      text:(i?"Nacht":"Dag")+" · "+(free?"vrij in model":reach<=0?"geen ingrijping":"contact")+" · in "+fmt(reach)+" · "+Object.entries(margins).map(([k,v])=>k+" "+fmt(v)).join(" · ")});
  }
  const [a,b]=pair;
  if(b.centre-a.centre<=(a.height+b.height)/2||b.window-a.window<=(a.clearHeight+b.clearHeight)/2)return null;
  return results;
}
