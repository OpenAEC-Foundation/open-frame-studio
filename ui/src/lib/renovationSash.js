// Renoraam section studies. u is measured from the sash edge towards
// the glass, v from outside to inside. All coordinates in mm.
// See docs/Raamhout-en-sectionbox.md for dimensioned vs inferred details.
export function renovationStock(profile,outward,outside,width,depth){
  if(outside||width!==80||!profile?.crossSection?.length)return null;
  if(profile.id==="raamhout-studie-67x80"&&!outward&&depth===67)return "dk";
  if(profile.id==="raamhout-studie-57x80"&&outward&&depth===57)return "out";
  return null;
}
export function sideContour(profile,mode,side,hinge){
  const pts=profile.crossSection;
  if(mode==="dk"&&side===3){
    // Bottom rail: outside weathering rebate, drainage groove and
    // semicircular relief at the heel of the glazing pocket.
    return [...pts.slice(0,14),[30,16],[33,15],[33,12],[30,11],[30,5],[40,5],
      [40,1.5],[40.45,.45],[41.5,0],[75,0],[80,14],[63,14],[63,22],
      [60.17,23.17],[59,26],[60.17,28.83],[63,30],...pts.slice(24)];
  }
  if(mode==="out"&&side===3){
    return [...pts.slice(0,6),[63,19],[60.17,20.17],[59,23],[60.17,25.83],[63,27],
      ...pts.slice(6),[0,26],[6,23],[6,16],[0,13]];
  }
  const lock=hinge==="left"||hinge==="links"?1:hinge==="right"||hinge==="rechts"?0:-1;
  if(mode==="out"&&side===lock){
    // 87° closing stile. The hinge stile is square.
    return pts.map(([u,v])=>[u<3?+(u+Math.max(0,40-v)*Math.tan(Math.PI/60)).toFixed(3):u,v]);
  }
  return pts;
}
// Fit the local stop to the chosen host. The original drawing shows a
// renovation frame, not a machining specification for a 67 × 114 host.
export function stockJoint(mode,W,D,overlap,side){
  if(!mode||D<65||overlap<6||overlap>18)return null;
  const face=W-overlap;
  if(mode==="out"){
    const z=-8, seat=z+45;
    return {z,stop:[[face-4,0],[face-4,seat],[W,seat],[W,D]],
      seal:[face+4,z+40,W-1,seat],joint:"Kader 40 + 5 + 12 mm"};
  }
  const z=D-52;
  const x=face+5.5;
  const stop=side===3?[[W-4,0],[W,z-1],[W,z+22],[x,z+22],[x,D]]:
    [[W,0],[W,z+22],[x,z+22],[x,D-3],[x-1,D-1],[x-3,D]];
  return {z,stop,seal:[x,z+22,face+37,z+27],joint:"Overslag 15 mm · beslaggroef"};
}
