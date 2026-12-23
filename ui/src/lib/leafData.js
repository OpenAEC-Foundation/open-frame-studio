// Free layouts may have a single placeholder cell in an imported grid.
export function leafNodes(tree){
 if(!tree)return [];
 if(tree.kind==="leaf")return [tree];
 return tree.children.flatMap(c=>leafNodes(c.node))
}
const motions={draai:"turn",draaikiep:"turn_tilt",valraam:"tilt",schuif:"sliding",uitzet:"top_hung",tuimel:"bottom_hung",hefschuif:"lift_slide",taats:"pivot",verticaalschuif:"sash_window"};
export function leafData(k){
 if(!k.layout)return k.cells;
 const nodes=leafNodes(k.layout);
 return nodes.map(({vulling:v},index)=>{
  const panelType=v.type==="deur"?"door":v.type==="raam"?motions[v.openType]??"turn":v.type==="glas"?"fixed_glass":v.type;
  const prior=nodes.length===k.cells.length&&k.cells[index].panelType===panelType?k.cells[index]:{};
  const hinge=v.hingeSide==="links"?"left":v.hingeSide==="rechts"?"right":null;
  const openingDirection=v.opensOutward===true?"outward":v.opensOutward===false?"inward":prior.openingDirection;
  return {...prior,panelType,openingDirection,hinge}
 })
}
export function movingIndices(cells){
 return cells.flatMap((c,j)=>["door","turn","tilt","turn_tilt","top_hung","bottom_hung","sliding","lift_slide","pivot","sash_window"].includes(c.panelType)?[j]:[])
}
