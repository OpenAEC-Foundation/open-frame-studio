import designs from "../../../profiles/wood/ontwerp.json" with {type:"json"};
import meranti from "../../../profiles/wood/meranti.json" with {type:"json"};
import {memberRef,sections} from "./supplierSections.js";

const known=new Map([...designs,...meranti,...sections.values()].map(p=>[p.id,p]));
// KVT 13.2 / 14.2 apply to insulating glass in external timber frames.
// Check every segment of the drainage path, not just the stated slope.
export function fallCheck(points){
  if(!points?.length)return null;
  const u=Math.max(...points.map(p=>p[0]));
  const start=points.findIndex(([a,v])=>v===0&&a>0);
  if(start<0)return null;
  let min=90,run=0;
  for(let i=start;i<points.length-1;i++){
    const [a,v]=points[i],[b,w]=points[i+1];
    if(w===v && b>a && run>0)break;
    if(w<v || b<a)return {clear:false};
    if(w===v)continue;
    run+=w-v;
    if(b===u && i===start)return {clear:false};
    min=Math.min(min,Math.atan2(b-a,w-v)*180/Math.PI);
  }
  return run>0?{clear:min>=9,angle:min,run}:null;
}
export function glassCheck(k,catalog=known){
  const f=k.frame;
  if(k.interior || !f.material?.wood || k.layout || !k.cells?.length ||
    !k.cells.every(c=>c.panelType==="fixed_glass") || f.shape?.shapeType!=="rectangular")return [];
  const checks=[];
  for(const side of ["left","right","top","bottom"]){
    const ref=memberRef(f,side),p=catalog.get(ref?.id);
    if(!p||p.material!=="wood"||p.supplierSection?.usage==="door")continue;
    const sp=p.sponning;
    if(!sp)continue;
    const inside=sp.type==="binnensponning";
    const bottom=side==="bottom",min=bottom?(inside?14:16):17;
    const name={left:"links",right:"rechts",top:"boven",bottom:"onder"}[side];
    const add=(what,ok)=>checks.push({side,what:"KVT "+(inside?"14":"13")+" · "+name+" · "+what,ok});
    add("sponninghoogte "+sp.depth+" mm ≥ "+min+" mm",sp.depth>=min);
    if(bottom){
      const fall=fallCheck(p.crossSection);
      add(fall?.clear?"doorlopend afschot "+fall.angle.toFixed(1)+"°":"controleer afwatering over de volle breedte en ≥ 9° afschot",!!fall?.clear);
    }
    if(side==="top"){
      const pts=p.crossSection??[];
      const recess=pts.some(([a,v],i)=>v>0&&v<Math.min(32,p.depth-sp.width)&&a<p.width-1&&a>p.width/2&&
        pts.some(([b,w],j)=>j<i&&b===p.width&&w<v)&&pts.some(([b,w],j)=>j>i&&b===p.width&&w>v));
      add(recess?"waterhol in contour":"verifieer waterhol, lekdorpel of beschermende voorziening",recess);
    }
  }
  return checks;
}
