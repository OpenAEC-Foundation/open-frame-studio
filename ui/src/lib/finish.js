export function finish(k,role,idx,side="outside"){
 return k.studio?.cells?.[idx]?.colors?.[role]?.[side]||k.studio?.colors?.[role]?.[side]||
 k.studio?.colors?.frame?.[side]||k.frame[side==="outside"?"colorOutside":"colorInside"];
}
