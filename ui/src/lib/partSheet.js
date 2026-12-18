import {supplierDrawing} from "./supplierSheet.js";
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
    label(14,27,cut.pieceId,8,"#18394a",700)+label(14,36,(cut.profileName+"   ·   "+cut.material+"   ·   "+(cut.supplier?.profile.manufacturer??plan.library?.supplier??"Geen leverancier")+"   "+(plan.library?.version??"")).slice(0,132))+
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
  }else if(cut.supplier){
    out+=supplierDrawing(cut,{label,path,rect});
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

// A full-size overlay to compare order inputs to the physical manufacturer's jig.
export function lockOverlay(cut,revision=""){
  const l=cut.supplier?.lock;
  if(!l)return "";
  const {spindle:s,screws:b,strike:c}=l,x=24;
  const teal="#00665f",ink="#16364b",red="#a3431d";
  const label=(u,v,t,size=3.7,color=ink)=>'<text x="'+u+'" y="'+v+'" fill="'+color+'" font-size="'+size+'">'+esc(t)+'</text>';
  const line=(u,v,w,h)=>'<path d="M'+u+' '+v+'h'+w+'v'+h+'" fill="none" stroke="#799097" stroke-width=".2"/>';
  const box=(u,v,w,h,r=0,fill="none")=>'<rect x="'+u+'" y="'+v+'" width="'+w+'" height="'+h+'" rx="'+r+'" stroke="'+teal+'" stroke-width=".25" fill="'+fill+'"/>';
  function centre(u,v,r){
    return '<circle cx="'+u+'" cy="'+v+'" r="'+r+'" stroke="'+red+'" stroke-width=".28" fill="none"/>'+
      line(u-r-2,v,2*r+4,0)+line(u,v-r-2,0,2*r+4);
  }
  let out='<svg xmlns="http://www.w3.org/2000/svg" width="420mm" height="297mm" viewBox="0 0 420 297" font-family="Arial,sans-serif">'+
    '<rect width="420" height="297" fill="white"/>'+label(x,18,"MAATCONTROLE    /    "+String(cut.pieceId).slice(0,30)+"    /    Nemef "+l.model,6.6,teal)+
    label(x,27,"A3 op 100%   ·   Controleer eerst de schaal   ·   Alle maten in mm   ·   Kop links",4)+
    label(298,14,"Schaalcontrole   /   100 mm",3.7,teal)+line(298,23,100,0)+line(298,19,0,8)+line(398,19,0,8)+
    label(x,42,"01    VOORPLAAT   /   harten vanaf plaatkop",4.4,teal)+box(x,49,l.length,25)+line(x,61.5,l.length,0);
  if(l.audit){
    const a=l.audit;
    out+=label(x,34,a.source+"   /   "+a.jigText,3.55,a.jig?ink:red)+
      label(298,35,a.nightText,3.55,l.bolts?.[1].throwMm===20?ink:red)+
      label(298,42,"Kastgat "+l.height+" × "+l.width+" × "+l.depth+" vanaf deurkant",3.55)+
      label(x,177,a.depthText,3.5,red);
    if(l.drawing)out+=label(x,82,"TEK · plaat Ø5,5 · h.o.h. "+(l.model==="4119"?154:213)+" mm · eerste hart op mal meten · as "+(l.model==="4119"?50:51)+" mm",3.4,red);
    if(l.bolts)out+=label(x,254,l.outlines?"CAD-vooraanzicht · constante doorsnede · passing getoetst op omhulling":"Rechthoekige omhulling · werkelijke schootcontour niet ingelezen",3.3,red);
    if(a.errors.length)out+=label(155,42,"AFWIJKING   /   "+a.errors[0],3.4,red);
  }
  if(b)out+=centre(x+b.upper,61.5,b.diameter/2)+centre(x+b.lower,61.5,b.diameter/2)+
    label(298,50,"Harten   "+b.upper+"  /  "+b.lower)+label(298,58,"Hartafstand   "+f(b.lower-b.upper))+
    label(298,66,"Voorboor Ø"+b.diameter+" × "+b.depth+" vanaf bodem")+
    label(298,74,"Vanaf deurkant "+f(b.depth+4)+" · hart vanaf voet "+f(l.length-b.lower))+
    label(298,82,"Orderinvoer · controle op fysieke mal vereist",3.3,red);
  if(s){
    const u=x+s.y-l.plateTop,v=98+s.dm;
    out+=label(x,91,"02    DEURVLAK   /   plaatkop links, sluitkant boven",4.4,teal)+
      box(x,98,l.length,72)+line(x,98+s.dm,l.length,0)+centre(u,v,9)+centre(u+s.pc,v,9)+
      centre(u+s.pc+s.tail,v,s.lower/2)+line(u+s.pc,v-s.lower/2,s.tail,0)+line(u+s.pc,v+s.lower/2,s.tail,0)+
      label(298,105,(s.jig?"Urlings "+s.jig:"TEK · as controleren")+"    /    PC"+s.pc,4,teal)+label(298,115,"Doorn "+s.dm+"   ·   kruk Ø18")+
      label(298,124,"Cilinder Ø18 en Ø"+s.lower+"   ·   h.o.h. "+s.tail)+label(298,133,"Vanaf plaatkop   "+f(u-x)+" / "+f(u-x+s.pc)+" / "+f(u-x+s.pc+s.tail))+
      label(298,143,"Vanaf bladkop   "+s.y+" / "+f(s.y+s.pc)+" / "+f(s.y+s.pc+s.tail))+
      label(298,152,"Hoogte opening "+f(s.tail+9+s.lower/2)+" · onderhart controleren",3.45,red);
  }
  if(c){
    out+=label(x,184,"03    SLUITKOM   /   eigen nulpunt bij komkop",4.4,teal)+box(x,191,192,25,12.5)+
      box(x+c.offset,203.5-c.width/2,c.length,c.width,c.width/2,"#e1f3ee")+
      label(298,188,(l.kit?"Set 4139/17":"VS4000-II")+"   /   kop op "+c.start+" vanaf bladkop",3.7,teal);
    if(c.zEnd!=null){
      const n=c.length-2*c.zEnd;
      out+=box(x+c.offset+c.zEnd,192.5,n,22,11,"#aedbd4")+box(x+c.offset,224,c.length,10)+box(x+c.offset+c.zEnd,224,n,26,0,"#aedbd4")+
        label(298,197,l.kit?"Nemef "+l.revision+" · Ø22":"Nemef D000088056/4    ·    Ø22")+
        label(298,205,(l.kit?"C / B / C    ":"Z / Y / Z    ")+c.zEnd+" / "+f(n)+" / "+c.zEnd)+
        label(298,213,"Diepte   10 / 26 / 10   ·   rand "+c.lip)+
        label(298,222,l.kit?"Komharten   "+f(c.offset+9.5)+" / "+f(c.offset+c.length-9.5):"Zonegrens en eindvorm toetsen",3.6,red);
      if(l.kit)for(const d of [c.offset+9.5,c.offset+c.length-9.5])out+=centre(x+d,203.5,1);
      if(l.fit)for(const [i,v] of l.fit.entries()){
        const a=l.bolts[i],u=x+l.plateTop+a.centre-c.start;
        out+=box(x+a.window-a.clearHeight/2,203.5+a.lateral-a.clearWidth/2,a.clearHeight,a.clearWidth)+
          (l.outlines?'<polygon points="'+l.outlines[i].map(([px,py])=>[x+l.plateTop-c.start+px,203.5+py].join(",")).join(" ")+'" fill="'+(v.free?"#38738d":"#c43e22")+'"/>':
            box(u-a.height/2,203.5-a.width/2,a.height,a.width,0,v.free?"#38738d":"#c43e22"))+
          label(228,237+i*9,v.text,3.15,v.free?teal:red);
      }
    }else out+=label(298,199,"Oude proefcontour   ·   niet vrijgegeven",3.7,red);
  }
  out+=label(x,258.5,l.order?
    "Artikel "+l.order.article+"   /   EAN "+l.order.ean+"   /   Lot "+l.order.lot+"   /   Productierevisie "+l.order.revision:
    "Lot en productierevisie niet vastgelegd",3.1,l.order?ink:red);
  const trace=(l.cad??[]).map((r,i)=>label(x+188*(i%2),268+4*Math.floor(i/2),
    [({plate:"Plaat",pilot:"Voorboring",pc:"Cilinder",bolts:"Schoten",case:"Kast",outline:"Contour"})[r.kind],r.article,r.revision.slice(0,30),"SHA256 "+r.sha256.slice(0,12)].join("  /  "),3)).join("");
  return out+line(x,260,374,0)+trace+label(x,trace?264:269,"Ordermal   "+(l.template||"onbekend")+"    /    revisie blad   "+String(revision).slice(0,24),4)+
    label(x,283,"ALLEEN MAATCONTROLE   /   Geen boormal of CNC-vrijgave. Controleer hartmaten en dieptes op de echte onderdelen.",4.2,red)+"</svg>";
}
