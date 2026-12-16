import {ivanaPattern} from "./supplierSections.js";
// A3 in mm. Profile datum u=0 wall edge, v=0 outside or side A.
// Project hinge rebates on the stop face. No machine compensation is baked into the pocket.
export function supplierDrawing(cut,helpers){
  const {label,path,rect}=helpers;
  const {profile:p,side,originY,route:r,leaf,interior,notes}=cut.supplier;
  const name={left:"Linkerstijl",right:"Rechterstijl",top:"Bovendorpel"}[side];
  const info=p.supplierSection;
  const green="#006e66",ink="#18394a",red="#a3431d",from=interior?"A":"buiten";
  const x=35,y=99,W=p.width,D=p.depth,m=p.sponning.width,h=p.sponning.depth;
  const left=side==="left",top=side==="top";
  const xy=([u,v])=>top?[x+v,y+u]:[x+(left?u:W-u),y+v];
  const line=(u,v,a,b)=>path("M"+xy([u,v]).join(" ")+"L"+xy([a,b]).join(" "));
  const outline=p.crossSection.map(point=>xy(point).join(",")).join(" ");
  let out=label(14,75,name+"  /  "+p.manufacturer+"  ·  "+info.detail,4.4,green,700)+
    label(14,83,"Doorsnede 1:1   /   mm   ·   "+from+(top?" links":" boven"),3.5)+
    '<polygon points="'+outline+'" fill="#efe4d2" stroke="'+ink+'" stroke-width=".32"/>';
  function dim(a,b,offset,vertical=false){
    const len=b-a;
    const points=vertical?[[offset,a],[offset,b]]:[[a,offset],[b,offset]];
    const [start,end]=points;
    const [mx,my]=xy([(start[0]+end[0])/2,(start[1]+end[1])/2]);
    out+=line(...start,...end);
    for(const [u,v] of points)out+=line(u-1,v-1,u+1,v+1);
    out+=label(mx+(top!==vertical?2:-2.6),my+(top!==vertical?1:-1.6),len,3.3,ink,700);
  }
  dim(0,W,-6);dim(0,D,-9,true);dim(W-h,W,D+6);if(p.sponning.type==="buitensponning")dim(0,m,W+6,true);else dim(D-m,D,W+6,true);
  out+=label(16,231,"Sponning "+m+" × "+h+" mm · zicht "+p.sightline+" mm",3.7,green,700);
  info.grooves.forEach((g,i)=>out+=label(16,239+i*6,g,3.3));
  out+=label(16,257,"PDF "+info.sha256.slice(0,12)+"  ·  nominale contour",3);
  const a=169;
  const lock=cut.supplier.lock;
  if(lock){
    const y=108,cy=y+(lock.caseTop-lock.plateTop)/2,edge=103+lock.axis-12.5;
    out+=label(a,75,"Sluitzijde deurblad · Nemef "+lock.model,4.5,green,700)+
      label(a,84,"Vanaf bladkop · Y "+lock.top+" vanaf kozijnbovenkant",3.4)+
      label(a,99,"Kantaanzicht 1:2",3.4)+
      rect(190-25/4,y,25/2,lock.length/2,"#eee3d2",ink)+
      rect(190-lock.width/4,cy,lock.width/2,lock.height/2,"#fbd4b2",red)+
      label(232,99,"Snede 1:1 · sluitkant links · "+(interior?"B":"buiten")+" boven · rand "+lock.thickness+" mm",3.6,green,700)+
      rect(232,103,lock.depth+10,lock.thickness,"#eee3d2",ink)+
      path("M232 "+edge+"h4v"+((25-lock.width)/2)+"h"+(lock.depth-4)+"v"+lock.width+"h"+(4-lock.depth)+"v"+((25-lock.width)/2)+"h-4Z",red);
    out+='<polygon fill="white" stroke="'+red+'" stroke-width=".28" points="'+
      [[0,0],[4,0],[4,(25-lock.width)/2],[lock.depth,(25-lock.width)/2],[lock.depth,(25+lock.width)/2],[4,(25+lock.width)/2],[4,25],[0,25]].map(([x,y])=>[232+x,edge+y].join(",")).join(" ")+'"/>';
    const {spindle:s,screws:b,strike:c}=lock;
    const circle=(x,y,r)=>'<circle cx="'+x+'" cy="'+y+'" r="'+r+'" fill="white" stroke="'+green+'" stroke-width=".28"/>';
    if(s){
      const boreX=124+s.dm/2,ky=y+(s.y-lock.plateTop)/2,pc=ky+s.pc/2;
      out+=label(125,99,"Deurvlak 1:2",3.4)+rect(124,y,42,lock.length/2,"#f1efe9",ink)+
        path("M"+boreX+" "+y+"v"+lock.length/2)+circle(boreX,ky,4.5)+circle(boreX,pc,4.5)+
        circle(boreX,pc+s.tail/2,s.lower/4)+rect(boreX-s.lower/4,pc,s.lower/2,s.tail/2,"white")+
        path("M"+(boreX-s.lower/4)+" "+(pc+(s.lower===18?0:Math.sqrt(11.25)))+"V"+(pc+s.tail/2)+"M"+(boreX+s.lower/4)+" "+(pc+(s.lower===18?0:Math.sqrt(11.25)))+"V"+(pc+s.tail/2),green);
    }
    if(b)for(const dy of [b.upper,b.lower])out+=circle(190,y+dy/2,b.diameter/4);
    if(c){
      const yy=108;
      out+=label(207,99,"Kom 1:2",3.4)+rect(214-6.25,yy,12.5,96,"#e4f2ee",green,6.25)+
        rect(214-c.width/4,yy+c.offset/2,c.width/2,c.length/2,"white",green,c.width/4);
      if(c.zEnd!=null){
        const len=c.length-2*c.zEnd;
        out+=rect(208.5,yy+(c.offset+c.zEnd)/2,11,len/2,"#b7d9d4",green,5.5)+
          label(205,211,"Komkop",3)+label(205,216,"eigen nulpunt",3)+
          label(345,104,"Kom · dieptes 1:2",3.4,green,700)+
          rect(345,109,5,c.length/2,"#e4f2ee",green)+rect(345,109+c.zEnd/2,13,len/2,"#b7d9d4",green)+
          label(362,115,lock.kit?"C   10 mm":"Z   10 mm",3.3)+label(362,109+c.length/4,lock.kit?"B   26 mm":"Y   26 mm",3.3)+label(362,107+c.length/2,lock.kit?"C   10 mm":"Z   10 mm",3.3)+
          label(124,244,lock.kit?"Nemef "+lock.revision+" · boor Ø22 · fig. 7.1":"Nemef D000088056/4 · boor Ø22 · aannames voor eindvorm",3.35,green,700)+
          label(124,251,(lock.kit?"C / B / C   ":"Z / Y / Z   ")+c.zEnd+" / "+(+len.toFixed(3))+" / "+c.zEnd+(lock.kit?" mm · komharten uit order":" mm · zonegrens uit order"),3.3,red);
      }
    }
    out+=label(124,260,(lock.cad?.length?"CAD · "+lock.cad[0].article+" · "+lock.cad.length+" meetgroepen":"Ordermal · "+(lock.template||"onbekend"))+" · geen vrijgave",3.25,red);
    ["Hoogte × breedte × diepte in mm",
     "Kastgat "+lock.height+" × "+lock.width+" × "+lock.depth+" · vanaf bladkop "+lock.caseTop,
     "Voorplaat "+lock.length+" × 25 × 4 · vanaf bladkop "+lock.plateTop,
     "As "+lock.axis+" vanaf "+(interior?"zijde B":"buiten")+" · dieptes vanaf sluitkant",
     s?(s.jig?"Urlings "+s.jig:"TEK")+" · as "+s.dm+" · PC"+s.pc+" · kruk Ø18 op "+s.y+" vanaf bladkop":"Geen PC-boringen",
     s?"Cilinder Ø18 / Ø"+s.lower+" op "+(s.y+s.pc)+" / "+(s.y+s.pc+s.tail)+" vanaf bladkop · door en door":"",
     b?"Plaat Ø"+b.diameter+" × "+b.depth+" vanaf bodem · harten "+b.upper+" / "+b.lower+" vanaf plaatkop":"Geen plaatboringen",
     c?(lock.kit?"Kom 4139/17 · vanaf bladkop ":"VS4000-II · 192 × 25 × 24 · vanaf bladkop ")+c.start+" · randdiepte "+c.lip:"Geen sluitkom",
     c?"Komgat "+c.length+" × "+c.width+" · begin "+c.offset+" vanaf komkop"+(c.zEnd!=null?" · 10 / 26 diep":" · oude proef 24 diep"):"",
     s?"Opening "+(+(s.tail+9+s.lower/2).toFixed(3))+" mm hoog · "+(s.tail+s.lower/2<24.5?"te kort voor Ø17 × 33":"onderhart toetsen aan mal"):"Controleer de boormal.",
     ...(lock.fit?lock.fit.map(v=>v.text):["Plaatboringen en kompositie zijn ordermaten."]),
     interior?"Controleer geschiktheid voor dit deurblad.":"Provix · pasmodel met proefmaten"].forEach((t,i)=>out+=label(232,176+6.85*i,t,3.35,i>=8?red:ink));
  } else if(r){
    const scale=[10,20,25,50].find(n=>cut.netLengthMm/n<225)??100;
    out+=label(a,75,"Scharnierfrezingen   /   Urlings "+r.jig,4.5,green,700)+
      label(a,83,"Hart Y vanaf bovenzijde kozijn · V vanaf "+from+" · langsaanzicht 1:"+scale,3.4)+
      rect(a,90,cut.netLengthMm/scale,D/scale,"#e7efef",ink)+
      label(a,109,"Begin stijl bij Y "+originY,3)+label(a+cut.netLengthMm/scale-12,109,"Onder",3);
    const pocket=(cx,base,s,width=r.width)=>{
      const w=r.length*s/2,b=width*s,R=r.radius*s;
      return path("M"+(cx-w)+" "+base+"v"+(R-b)+"a"+R+" "+R+" 0 0 1 "+R+" "+(-R)+"h"+(2*w-2*R)+"a"+R+" "+R+" 0 0 1 "+R+" "+R+"v"+(b-R),red);
    };
    const door=r.leafPocket;
    r.centres.forEach((c,i)=>{
      const projection=pocket(a+(c-originY)/scale,r.outside?90:90+D/scale,1/scale);
      out+=(r.outside?'<g transform="translate(0 180) scale(1 -1)">'+projection+'</g>':projection)+
        label(a,122+i*6,(i+1)+"   Y "+c+"    ·    "+(c-r.length/2)+" – "+(c+r.length/2)+" mm    ·    vanaf stijl "+(c-originY)+" mm"+(door?"   ·   deur "+door.localCentres[i]+" mm":""),door?3.2:3.6);
    });
    const base=219;
    out+=pocket(219,base,1)+path("M169 "+base+"h100",ink)+
      path("M219 "+(base-r.width-4)+"V"+(base+4))+
      label(170,229,"Stijl 1:1 · open rand onder",3.3);
    if(door){
      out+=pocket(341,base,1,door.width)+path("M291 "+base+"h100",ink)+
        path("M341 "+(base-door.width-4)+"V"+(base+4))+
        label(292,229,"Deur 1:1 · open rand onder",3.3)+
        label(304,119,(leaf.study?"Pasmodel · rand ":"Deurblad ")+leaf.width+" × "+leaf.height+" × "+leaf.thickness+" mm",3.7,green,700);
      ["Hart deur vanaf bladkop bij Y "+leaf.top,"Lengte "+r.length+" · R"+r.radius+" · frees Ø"+r.cutter+" · ring Ø"+r.ring,
        "Stijl "+r.width+" × "+r.depth+" mm · achterhout "+(+r.remaining.toFixed(3)),
        "Deur "+door.width+" × "+door.depth+" mm · achterhout "+door.remaining,
        "Breedte × diepte · ringcorrectie "+r.offset+" mm",
        "Oranje · afname op scharnierhoogte"].forEach((t,i)=>out+=label(304,125+i*6,t,3.35,i===5?red:ink));
    }else{
    out+=
      label(282,125,"Ordermaten in mm",4,green,700);
    ["Lengte "+r.length+" · breedte "+r.width,"Freesdiepte "+r.depth+" · R"+r.radius,
      "V "+r.v0+" – "+r.v1,"Achterhout "+(+r.remaining.toFixed(3)),
      "Frees Ø"+r.cutter+" · ring Ø"+r.ring,"Ringcorrectie "+r.offset+" per zijde",
      "Controleer mal en aanslag"].forEach((s,i)=>out+=label(282,136+9*i,s,3.6));
    }
    const [u,v]=xy([r.seat-r.depth,r.v0]),[u2,v2]=xy([r.seat,r.v1]);
    out+=rect(Math.min(u,u2),v,r.depth,v2-v,"#d77944",red);
    if(!door)out+=label(282,209,"Oranje · afname op scharnierhoogte",3.4,red);
    if(r.ivana&&door){
      for(const [x,w] of [[219,r.width],[341,door.width]])for(const [dy,inset] of ivanaPattern){
        out+='<circle cx="'+(x+dy)+'" cy="'+(base-w+inset)+'" r="'+(r.ivana.diameter/2)+'" fill="#006e66"/>';
      }
      out+=label(14,264,"Ivana 46679/80 · Ø"+r.ivana.diameter+" × "+r.ivana.depth+" vanaf freesbodem · Y ±34 / ±18 · 22 / 10 vanaf gesloten rand"+(r.ivana.receiverDepth?" · pen Ø10 op 14,2 · opname Ø18 × "+r.ivana.receiverDepth+" op 13,25 · asverschil "+r.ivana.delta+" mm":" · dievenklauw apart"),3.3,green,700);
      if(r.ivana.receiverDepth){
        for(const [x,w,inset,radius] of [[219,r.width,13.25,9],[341,door.width,14.2,5]])
          out+='<circle cx="'+x+'" cy="'+(base-w+inset)+'" r="'+radius+'" stroke="'+green+'" fill="'+(radius===5?green:"white")+'" stroke-width=".32"/>';
      }
    }
    notes.forEach((s,i)=>out+=label(a,239+i*6,s,3.3,red));
  } else {
    out+=label(a,75,"Profielcontrole",4.4,green,700)+label(a,87,"Zaaglengte "+cut.netLengthMm+" mm   ·   "+p.name,3.6);
    if(leaf)out+=label(a,100,leaf.standard?"Deurblad "+leaf.width+" × "+leaf.height+" × "+leaf.thickness+" mm   ·   onderruimte "+leaf.gap+" mm":"Maat buiten de Berdu-tabel · deurblad niet vrijgegeven",3.6);
    out+=label(a,115,"Geen scharniermal op dit deel vastgelegd.",3.5);
    out+=label(a,134,"Groeven en afrondingen zijn onderdeel van de profielcontour.",3.4);
    out+=label(a,142,"Controleer gereedschapsradius en eindbewerkingen op de ordertekening.",3.4);
    (cut.supplier.checks??[]).forEach(({what,ok},i)=>out+=label(a,179+9*i,what,3.8,ok?green:red));
    if(p.id.startsWith("provix-"))out+=label(a,223,"Uitsluitend dit artikel. Aansluitende profielen en dorpel afzonderlijk verifiëren.",3.3,red);
    if(cut.mortises?.length)out+=label(a,160,"Verbindingsgaten in controle-JSON · "+cut.mortises.length,3.5,red);
  }
  return out;
}
