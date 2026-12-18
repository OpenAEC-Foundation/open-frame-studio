import models from "./beadModels.json" with {type:"json"};
export const beadModels=models;
export function beadModel(k,side){
 const key=k?.studio?.details?.[side]?.bead;
 return k?.frame?.material?.wood && Object.hasOwn(models,key)?models[key]:null;
}
// KVT 12.2. Bearing is limited by the actual seat, including both seals.
export function checkSeat({depth,pocket,height,glass,seal,bead,outside,clearance,bottom}){
 const bearing=Math.min(bead,pocket-glass-2*seal);
 const remaining=depth-pocket;
 const minBack=height===17?13:height===20?15:null;
 const minSeat=outside?15:13;
 const minHeight=bottom?(outside?16:14):17;
 return {bearing,remaining,minBack,minSeat,ok:bearing>=minSeat-1e-6&&clearance>=4.999&&height>=minHeight&&remaining>0&&(!minBack||remaining>=minBack)};
}
// Same 2 mm chamfer as frameGroup.ringSection, from gasket to free face.
export function beadContour(start,end,height,width,z,model){
 if(model)return model.points.map(([u,v])=>[start+u,z(v)]);
 const b=Math.min(2,height/2,width/2);
 return [[start,z(0)],[end,z(0)],[end,z(width-b)],[end-b,z(width)],[start,z(width)]];
}
