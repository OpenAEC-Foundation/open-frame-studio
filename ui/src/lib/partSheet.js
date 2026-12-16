import qr from "qrcode-generator";
import {operations} from "./partPlan.js";

const esc=v=>String(v??"").replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&apos;"}[c]));
const f=n=>+n.toFixed(3);
export const description=op=>op.kind==="pz"?"2× Ø20 · ΔY −16":op.diameter?"Ø"+op.diameter:op.points?op.points.length+" punten":op.width+" × "+op.length;

export function sheet(plan,cut,revision){
  const part=plan.parts.find(p=>p.id===cut.pieceId);
  const code=qr(0,"M");
  code.addData([plan.frame,encodeURIComponent(cut.pieceId),encodeURIComponent(revision.slice(0,40)),plan.library?.id||"-"].join("/"));
  code.make();
  const label=(x,y,t,size=3.4,color="#18394a",weight=400)=>'<text x="'+x+'" y="'+y+'" font-size="'+size+'" fill="'+color+'" font-weight="'+weight+'">'+esc(t)+'</text>';
  const rect=(x,y,w,h,fill,stroke="none",r=0)=>'<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="'+r+'" fill="'+fill+'" stroke="'+stroke+'" stroke-width=".28"/>';
  const path=(d,c="#597380")=>'<path d="'+d+'" stroke="'+c+'" stroke-width=".28" fill="none"/>';
  const tag=code.createSvgTag({cellSize:1,margin:4,scalable:true}).replace("<svg ",'<svg x="372" y="6" width="36" height="36" ');
  let out='<svg xmlns="http://www.w3.org/2000/svg" width="420mm" height="297mm" viewBox="0 0 420 297" font-family="Arial,sans-serif">'+
    rect(0,0,420,297,"#fff")+rect(0,0,420,3,"#078879")+tag+
    label(14,14,"OPEN FRAME STUDIO   /   "+plan.mark+"   /   "+(revision||"Werkstand"),3.6,"#00796c",700)+
    label(14,27,cut.pieceId,8,"#18394a",700)+label(14,36,(cut.profileName+"   ·   "+cut.material+"   ·   "+(plan.library?.supplier??"Geen leverancier")+"   "+(plan.library?.version??"")).slice(0,132))+
    rect(14,45,392,17,"#e7f2f1");
  const values=[["Netto",cut.netLengthMm],["Bruto",cut.unknownGross?"open":cut.grossLengthMm],["Begin",cut.miterLeftDeg+"°"],["Einde",cut.miterRightDeg+"°"],["Aantal",(cut.quantity??1)*plan.count]];
  values.forEach(([key,v],i)=>{out+=label(19+i*76,55,key+"   "+(v??"—"),4,"#18394a",700)});
  if(part){
    const [a,b,t]=part.size,vertical=b>a,L=Math.max(a,b),W=Math.min(a,b);
    const scale=[1,2,5,10,20,50,100].find(n=>L/n<=300&&Math.max(W,t)/n<=28)??Math.ceil(L/28);
    const u=1/scale;
    out+=label(14,73,(vertical?"Stijl   ·   onderzijde links op blad":"Regel   ·   links in buitenaanzicht")+"   /   1:"+scale+"   /   mm",4,"#00796c",700);
    out+=path("M18 88v-7m0 3h"+L*u+"v-3m0 3v4")+label(18+L*u/2-5,82,f(L));
    out+=part.outline?path("M"+part.outline.map(([x,y])=>[18+(vertical?y:x)*u,90+(vertical?x:W-y)*u].join(" ")).join("L")+"Z"):rect(18,90,L*u,W*u,"#f0f3f5","#45616e");
    out+=rect(18,128,L*u,t*u,"#f0f3f5","#45616e");
    out+=label(18,124,"Buitenaanzicht met projectie van bewerkingen",3)+label(18,162,vertical?"Langszijde · Z vanaf buiten":"Onderzijde · Z vanaf buiten",3);
    const detailScale=Math.max(W,t)<=106?2:5;
    out+=label(341,83,"Doorsnede 1:"+detailScale+" · proefprofiel",3)+rect(341,90,W/detailScale,t/detailScale,"#e9efed","#18394a")+label(341,95+t/detailScale,W+" × "+t);
    for(const op of part.ops){
      const [x,y,z]=op.origin,c="#007f77";
      if(op.kind==="handle"||op.kind==="pz"){
        if(op.kind==="pz")out+='<circle cx="'+(18+(y-op.pitch)*u)+'" cy="'+(90+x*u)+'" r="'+10*u+'" fill="#b04412"/>';
        out+='<circle cx="'+(18+y*u)+'" cy="'+(90+x*u)+'" r="'+op.diameter*u/2+'" fill="#b04412"/>';
      }else if(op.kind==="lock"||op.kind==="disc"||op.kind==="cup"){
        const half=op.length/2,sz=op.kind==="cup"?op.width:op.depth;
        const off=op.kind==="cup"?x-sz/2:Math.min(x,x+op.side*sz);
        out+=rect(18+(y-half)*u,90+off*u,op.length*u,sz*u,"#0a8c7c40",c);
        out+=rect(18+(y-half)*u,128+(op.kind==="cup"?0:z-op.width/2)*u,op.length*u,(op.kind==="cup"?op.depth:op.width)*u,"#0a8c7c40",c,op.kind==="lock"?op.width*u/2:0);
      }else if(op.kind==="groove"){
        const lo=Math.max(0,x),hi=Math.min(a,x+op.length);
        out+=vertical?rect(18,90+lo*u,op.depth*u,(hi-lo)*u,"#0a8c7c40",c):rect(18+lo*u,128+(z-op.width/2)*u,(hi-lo)*u,op.width*u,"#0a8c7c40",c);
      }else if(op.kind==="pilot"){
        out+=vertical?path("M18 "+(90+x*u)+"h"+op.depth*u,"#b04412"):'<circle cx="'+(18+x*u)+'" cy="'+(128+z*u)+'" r="'+op.diameter*u/2+'" fill="#b04412"/>';
      }else if(op.points)out+=path("M"+op.points.map(([x,,z])=>[18+x*u,128+z*u].join(" ")).join("L")+"Z",c);
    }
    out+=label(14,175,"Bewerkingen   /   X vanaf links · Y vanaf onder · Z vanaf buiten   /   per onderdeel",4,"#00796c",700);
    const headers=["Nr.","Bewerking","X / Y / Z","Maat","Diep"];
    for(let i=0;i<2;i++)headers.forEach((v,j)=>out+=label(14+i*198+[0,12,56,120,165][j],184,v,3.2,"#18394a",700));
    part.ops.forEach((op,i)=>{
      const x=14+198*Math.floor(i/11),y=191+i%11*6;
      [i+1,operations[op.kind],op.origin.join(" / "),description(op),op.depth].forEach((v,j)=>out+=label(x+[0,12,56,120,165][j],y,v,3.1));
    });
    if(!part.ops.length)out+=label(14,193,"Geen gemodelleerde hefschuifbewerkingen op dit deel.");
    out+=label(14,259,"Projecties schematisch. Kast en kom op hart, groef vanaf begin volle contour. Begrens doorlopende groeven op de deelrand.",3.1);
  }else{
    out+=label(14,78,"Zaagstaat   /   mm   ·   geen freesgeometrie op dit blad",5,"#00796c",700);
    out+=label(14,91,"Stuktype   "+cut.memberType+"    ·    "+(cut.arc?"Gebogen deel, zie boogtekening":"Zie profieltekening voor de doorsnede"));
    const mates=[cut.startReceiver,cut.endReceiver,...cut.mortises.map(m=>m.id)].filter(Boolean);
    out+=label(14,104,"Verbindingen met   "+(mates.join(" / ")||"—").slice(0,142));
    if(cut.mortises.length){
      out+=label(14,118,"Gaten   /   X en Y vanaf linkerbovenhoek kozijn · diepteband vanaf binnenzijde",4,"#00796c",700);
      cut.mortises.slice(0,15).forEach(({id,tenon:t},i)=>{
        const w=t.tip?Math.hypot(t.tip[1][0]-t.tip[0][0],t.tip[1][1]-t.tip[0][1]):t.crossRangeMm[1]-t.crossRangeMm[0];
        out+=label(14,129+i*8,id+"   X/Y "+t.shoulderCenter.map(f).join(" / ")+"   B "+f(w)+"   Diep "+f(t.mortiseDepthMm)+"   Bodemspeling "+f(t.bottomClearanceMm)+"   Z "+t.zFromInsideMm.map(pair=>pair.map(f).join("–")).join(" / "));
      });
      if(cut.mortises.length>15)out+=label(14,255,"Vervolg in controle-JSON. Aantal gaten "+cut.mortises.length);
    }else if(plan.shape?.shapeType==="polygon"&&plan.shape.polygonPoints?.length){
      const [a,b]=plan.outer,k=Math.min(315/a,115/b);
      out+=label(14,118,"Overzicht buitencontour · ontwikkelde lengte apart controleren",4,"#00796c",700);
      out+=path("M"+plan.shape.polygonPoints.map(([x,y])=>[16+x*k,127+y*k].join(" ")).join("L")+"Z");
    }else{
      const length=cut.netLengthMm;
      if(length>0)out+=rect(20,155,360,22,"#edf5f5","#45616e")+path("M20 149v-8m0 4h360v4m0-4v-4")+
        label(189,141,f(length)+" mm")+label(20,186,"Begin   "+cut.miterLeftDeg+"°")+label(345,186,"Einde   "+cut.miterRightDeg+"°")+
        label(20,203,"Lengteschema · niet op schaal");
    }
  }
  out+=rect(14,266,392,18,"#fff3dc")+label(18,273,"CONTROLEBLAD   /   GEEN CNC-VRIJGAVE   ·   "+plan.warnings.length+" aandachtspunten   ·   schaal bij afdruk op A3 op 100%",3.5,"#8c470f",700)+
    label(18,280,(plan.warnings[0]??"Controleer profiel, gereedschap en passing.").slice(0,148),3.2,"#8c470f");
  return out+"</svg>";
}
