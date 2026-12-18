// Vertical rectangular clear openings. Cb and Cu must come from the project study.
export function daylight(text){
  if(typeof text!=="string"||!text.trim())return {issue:"Geen openingen ingevoerd."};
  let value=0;
  const rows=[];
  for(const row of text.trim().split(/\r?\n/)){
    const parts=row.trim().split(/[;\t]/).map(s=>s.trim());
    const line=rows.length+1;
    const invalid={issue:"Controleer maten, hoek en factoren op regel "+line+"."};
    if(parts.length!==7||parts.some(s=>!/^\d+(?:[.,]\d+)?$/.test(s)))return invalid;
    const [w,b,t,d,a,cb,cu]=parts.map(s=>Number(s.replace(",",".")));
    if(!Number.isFinite(w+b+t+d+a+cb+cu)||!w||t<=b||a>90||cb>1||cu>1)return invalid;
    const ad=w*Math.max(0,t-Math.max(600,b))/1e6;
    const reason=d<2000?"afstand < 2 m":t<=600?"tot 600 mm":"";
    if(!reason&&a<20)return {issue:"Regel "+line+" vereist een Cb met minimaal 20° in elk segment."};
    const ae=reason?0:ad*cb*cu;
    value+=ae;
    if(!Number.isFinite(ad+value))return invalid;
    rows.push({line,ad,ae,reason});
  }
  return {value,rows};
}

export const extraRooms=[
  ["hall","Gemeenschappelijke verkeersruimte",.5],
  ["gas","Ruimte met gasmeter",1],
  ["lift","Schacht personenlift",3.2],
  ["waste","Opslag huishoudelijk afval",10],
  ["parking","Stalling motorvoertuigen",3]
];
export function aviationLimit(ke){
  if(!Number.isFinite(ke)||ke<36)return null;
  const points=[[36,30],[40,33],[41,33],[45,36],[46,36],[50,40]];
  for(let i=1;i<points.length;i++){
    const [x,y]=points[i], [a,b]=points[i-1];
    if(ke<=x)return b+(ke-a)*(y-b)/(x-a);
  }
  return 40;
}
export function rampRun(rise){
  if(!Number.isFinite(rise)||rise<=0||rise>1000)return null;
  return rise*(rise<=50?6:rise<=100?10:rise<=250?12:rise<=500?16:20);
}
export function accessStep(f,key,label,check,checks){
  const rise=f[key],option=f[key+"Method"];
  const name="Bbl 4.182 · "+label;
  if(!Number.isFinite(rise)||rise<=20){
    check(name+" zonder helling",rise,0,20);return;
  }
  if(option==="lift"&&f.access==="gedeeld"){
    const ref=f[key+"Lift"];
    checks.push({name:name+" · lift",limit:"bewijs",value:ref||null,status:typeof ref==="string"&&ref.trim()?"bewijs beoordelen":"open"});
    return;
  }
  if(option!=="ramp"){check(name+" zonder helling",rise,0,20);return}
  check(name+" · stijging",rise,0,1000);
  check(name+" · breedte helling",f[key+"W"],1100);
  check(name+" · horizontale lengte",f[key+"Run"],rampRun(rise));
  check(name+" · doorlopende geleiderand links",f[key+"Left"],40);
  check(name+" · doorlopende geleiderand rechts",f[key+"Right"],40);
  if(rise>=30){
    check(name+" · bordesbreedte",f[key+"TopW"],1400);
    check(name+" · bordeslengte",f[key+"TopL"],1400);
  }
}
// Bbl table 4.56, row 1c. Each entry is one direction of one separation.
export const smokeRoutes=[
  ["sub","Subbrandcompartiment naar ander subbrandcompartiment","4.61 lid 1","Ra"],
  ["protectedRoute","Subbrandcompartiment naar besloten beschermde vluchtroute","4.61 lid 2","Ra"],
  ["intoProtected","Subbrandcompartiment naar beschermd deel in ander subbrandcompartiment","4.61 lid 3","R200"],
  ["extraRoute","Subbrandcompartiment naar besloten extra beschermde vluchtroute of liftschacht uit 4.53 lid 1","4.61 lid 4","R200"],
  ["bothProtected","Beschermd subbrandcompartiment naar ander beschermd subbrandcompartiment","4.62 lid 1","R200"],
  ["outProtected","Beschermd subbrandcompartiment naar gewoon subbrandcompartiment","4.62 lid 3","Ra"],
  ["protectedExit","Beschermd subbrandcompartiment naar besloten beschermde of extra beschermde vluchtroute","4.62 lid 4","R200"]
];
export function housingChecks(f,checks,check,wood){
  function combination(label,key){
    const ed=f[key+"Ed"],rd=f[key+"Rd"];
    const ratio=Number.isFinite(ed)&&ed>=0&&Number.isFinite(rd)&&rd>0?ed/rd:null;
    check(label+" · Ed/Rd",ratio,0,1);
    proof(label+" · combinatie, eenheid en ontwerplevensduur","ja",key+"Doc","NEN-EN 1990 en 1991");
  }
  conditional("Bbl 4.17 lid 1 · vluchtroute","fireRouteLoad",()=>{
    check("Bbl 4.17 lid 1 · niet-bezwijken route min",f.fireRouteTime,30);
  });
  conditional("Bbl 4.17 lid 2 · andere brandruimte","fireStructure",()=>{
    const h=f.fireFloorHeight,q=f.firePermanent;
    const reduced=Number.isFinite(q)&&q>=0&&q<=500&&!!f.fireLoadDoc?.trim?.();
    const required=!Number.isFinite(h)?null:h>13000?120:h>7000?90:reduced?30:60;
    check("Bbl 4.17 tabel a · niet-bezwijken constructie min",f.fireMinutes,required);
    if(h<=7000&&q!=null){
      check("Bbl 4.17 lid 3 · permanente vuurbelasting MJ/m²",q,0);
      proof("Bbl 4.17 lid 3 · vuurbelasting","ja","fireLoadDoc","NEN 6090");
    }
  });
  if(f.fireStructure==="ja"||f.fireRouteLoad==="ja")
    proof("Bbl 4.18 · brandcombinaties en bepalingsmethode","ja","fireStabilityDoc","NEN-EN 1990 en materiaalnorm of NEN 6069");
  conditional("Bbl 4.53 · traject vanuit brandcompartiment","spread",()=>{
    const route=f.spreadTo;
    const known=["compartiment","extra","veiligheid","lift"].includes(route);
    const low=Number.isFinite(f.spreadHeight)&&f.spreadHeight>=0&&f.spreadHeight<=7000&&
      Number.isFinite(f.spreadLoad)&&f.spreadLoad>=0&&f.spreadLoad<=500&&!!f.spreadLoadDoc?.trim?.();
    const reduced=route==="extra"||(known&&route!=="veiligheid"&&low);
    check("Bbl 4.53 · WBDBO basiseis min",f.spreadMinutes,known?(reduced?30:60):null);
    if(low&&route!=="veiligheid"&&route!=="extra")
      proof("Bbl 4.53 lid 3 · permanente vuurbelasting","ja","spreadLoadDoc","NEN 6090");
    proof("Bbl 4.54 · traject en eventuele aanvullende hoogbouweisen","ja","spreadDoc","NEN 6068 en geldende projectversie");
    conditional("Bbl 4.54 · aangrenzend perceel","mirrorPlot",()=>{
      const mid=f.mirrorAxis==="hart",boundary=f.mirrorAxis==="grens";
      const offset=mid?f.plotWidth:boundary?0:null;
      const distance=f.plotDistance;
      const expected=Number.isFinite(distance)&&distance>=0&&Number.isFinite(offset)&&
        (mid?offset>0:boundary)?2*distance+offset:null;
      check("Bbl 4.54 lid 2 · loodrechte spiegelafstand mm",f.mirrorDistance,expected,expected);
      check("Bbl 4.54 lid 3 · aandeel eigen gevel min",f.ownMinutes,0);
      check("Bbl 4.54 lid 3 · aandeel spiegelgevel min",f.mirrorMinutes,0,
        Number.isFinite(f.ownMinutes)&&f.ownMinutes>=0?f.ownMinutes:null);
    });
  });
  // Table 4.42, ordinary residential use only. The door exception does
  // not extend to its fixed frame or remove the smoke requirement.
  function classification(name,value,order,limit){
    const known=order.includes(value);
    checks.push({name,value:known?value:null,limit:limit??"open",
      status:!known||!limit?"open":order.indexOf(value)<=order.indexOf(limit)?"binnen grens":"afwijking"});
  }
  const fireOrder=["A1","A2","B","C","D","E","F"];
  conditional("Bbl 4.43 · binnenzijde","insideClass",()=>{
    const route=f.classRoute;
    const door=f.innerDoorException==="ja"&&route==="extra"&&f.classElement==="deurblad";
    const limit=route==="extra"?(door?"D":"B"):route==="beschermd"?
      (f.apartment==="ja"?"B":f.apartment==="nee"?"D":null):route==="overig"?"D":null;
    classification("Bbl 4.43 · brandklasse binnen",f.innerFire,fireOrder,limit);
    classification("Bbl 4.43 · rookklasse binnen",f.innerSmoke,["s1","s2","s3"],"s2");
    proof("Bbl 4.43 · binnenzijde en toepassingsgebied","ja","innerDoc","NEN-EN 13501-1");
    if(door)proof("Bbl 4.43 lid 3 · inwendige deur op aangewezen route","ja","doorRouteDoc","routebewijs");
  });
  conditional("Bbl 4.44 · buitenzijde raam, deur of kozijn","outsideClass",()=>{
    classification("Bbl 4.44 lid 5 · brandklasse buiten",f.outerFire,fireOrder,"D");
    proof("Bbl 4.44 · toepassingsgebied buitenzijde","ja","outerDoc","NEN-EN 13501-1");
    if(!Number.isFinite(f.topClass)||f.topClass<0)check("Hoogte boven meetniveau mm",null,null);
    else if(f.topClass>30000)
      proof("Hoogbouw · controleer projectdatum, gebruiksfunctie en aanvullende eisen","ja","highDoc","projecttoets");
  });
  combination("Bbl 4.12 · fundamenteel","fund");
  conditional("Bbl 4.13 lid 1 · gevolgschade op afstand","collapse",()=>combination("Bbl 4.13 lid 1 · buitengewoon","collapse"));
  conditional("Bbl 4.13 lid 2 · dak of vloerafscheiding","impactScope",()=>combination("Bbl 4.13 lid 2 · stoot","impactScope"));
  proof("Bbl 4.14 · bepalingsmethode draagconstructie","ja","frameMethod",wood?"NEN-EN 1995":"materiaalroute lid 1 of 2");
  conditional("Bbl 4.14 · constructief glas","structGlass",()=>proof("Bbl 4.14 · glas","ja","glassMethod","NEN 2608"));
  const yes=v=>v==="ja"?1:v==="nee"?0:null;
  if(f.pathType==="woning"||f.pathType==="gebouw"){
    check("Bbl 4.192 · breedte verhard pad mm",f.pathWidth,f.pathType==="gebouw"?1100:850);
    check("Bbl 4.192 · verhard pad",yes(f.paved),1,1);
    conditional("Bbl 4.192 lid 6 · doorgang op buitenroute","pathGate",()=>{
      check("Bbl 4.192 · doorgang buiten breedte mm",f.gateW,850);
      check("Bbl 4.192 · doorgang buiten hoogte mm",f.gateH,2000);
    });
    const rise=f.pathRise;
    if(!Number.isFinite(rise)||rise<0)check("Bbl 4.192 · hoogteverschil buitenroute",null,null);
    else if(rise>20){
      check("Bbl 4.30 · stijging één hellingbaan mm",rise,0,1000);
      check("Bbl 4.30 · hellingbaan breedte mm",f.rampWidth,1100);
      check("Bbl 4.32 · geleiderand links mm",f.guideLeft,40);
      check("Bbl 4.32 · geleiderand rechts mm",f.guideRight,40);
      check("Bbl 4.30 · horizontale lengte mm",f.pathRun,rampRun(rise));
      if(rise>=30){
        check("Bbl 4.31 · bordesbreedte mm",f.landingW,1400);
        check("Bbl 4.31 · bordeslengte mm",f.landingL,1400);
      }
    }
  }else if(!["direct","geen"].includes(f.pathType))check("Bbl 4.192 · buitenroute bepalen",null,null);
  if(f.commonRoute==="ja"){
    check("Bbl 4.181 · gemeenschappelijke verkeersruimte breedte mm",f.corridorW,1200);
    check("Bbl 4.181 · gemeenschappelijke verkeersruimte hoogte mm",f.corridorH,2300);
    conditional("Bbl 4.181 · keerruimte vereist","turning",()=>{
      check("Bbl 4.181 · keerruimte breedte mm",f.turnW,1500);
      check("Bbl 4.181 · keerruimte lengte mm",f.turnL,1500);
    });
  }else if(f.commonRoute!=="nee")check("Bbl 4.181 · gemeenschappelijke verkeersruimte",null,null);
  if(f.airport==="militair"){
    const limit=aviationLimit(f.ke);
    check("Bbl 4.104 · militaire zone gebied dB",f.airG,limit);
    check("Bbl 4.104 · militaire zone ruimte dB",f.airR,limit==null?null:limit-2);
  }else if(f.airport==="burger"){
    check("Bbl 4.104 · karakteristiek binnenniveau gebied dB",f.airInside,0,33);
    const limit=Number.isFinite(f.airRequired)&&f.airRequired>2?f.airRequired:null;
    check("Bbl 4.104 · burgerluchtvaart gebied dB",f.airG,limit);
    check("Bbl 4.104 · burgerluchtvaart ruimte dB",f.airR,limit==null?null:limit-2);
  }else if(f.airport!=="geen")check("Bbl 4.104 · toepasselijke zone",null,null);
  if(["militair","burger"].includes(f.airport))
    proof("Bbl 4.104 · zonering en geluidwering","ja","airRef","NEN 5077");
  if(f.noise&&f.specialFacade==="maatregelen"){
    if(f.openParts==="nee")checks.push({name:"Bbl 4.103b lid 2a",status:"n.v.t.",limit:"geen overige te openen delen"});
    else if(f.openParts==="ja"){
      check("Bbl 4.103b lid 2b · hoogste geluid op relevante delen dB",f.openNoise,0,
        Number.isFinite(f.openLimit)&&f.openLimit>0?f.openLimit:null);
      proof("Bkl 5.78u · bron, maatregelen en grenswaarde","ja","openRef","projectbesluit");
    }else check("Bbl 4.103b · te openen delen",null,null);
  }
  // Table 4.212 row 1d only. Do not apply the exceptions for other functions.
  function conditional(name,key,run){
    if(f[key]==="ja")run();
    else if(f[key]==="nee")checks.push({name,status:"n.v.t.",limit:"volgens invoer"});
    else check(name,null,null);
  };
  conditional("Bbl 4.217 lid 4 · automatische deur of toegangscontrole","autoEscape",()=>{
    check("Bbl 4.217 lid 4 · vluchten onbelemmerd",yes(f.escapeClear),1,1);
  });
  conditional("Bbl 4.217 lid 5 · deur overdruktrappenhuis","pressureDoor",()=>{
    if(f.slidingEscape==="ja")checks.push({name:"Bbl 4.217 lid 5",status:"uitgezonderd",limit:"schuifdeur"});
    else check("Bbl 4.217 lid 5 · aanduiding hard duwen",f.slidingEscape==="nee"?yes(f.pushSign):null,1,1);
  });
  conditional("Bbl 4.218 · inwendige brand- of rookscheiding","firePart",()=>{
    const valid=["altijd","brand","geen"].includes(f.closing);
    check("Bbl 4.218 lid 1 · zelfsluitend",valid?Number(f.closing!=="geen"):null,1,1);
    if(f.entrance!=="nee")check("Bbl 4.218 lid 4 · woningtoegang alleen bij brand",
      valid&&f.entrance==="ja"?Number(f.closing==="brand"):null,1,1);
    proof("Brand- of rookscheiding · deurset en aansturing","ja","closureRef","testrapport");
  });
  conditional("Bbl 4.60–4.62 · compartimentscheiding","compartment",()=>{
    if(!smokeRoutes.some(([key])=>f[key+"Apply"]===true)&&f.protectedInside!=="ja")
      check("Bbl · bepaal de toepasselijke brand- en rooktrajecten",null,null);
    for(const [key,title,article,limit] of smokeRoutes){
      if(f[key+"Apply"]!==true)continue;
      const value=f[key+"Class"];
      const known=["Ra","R200","geen"].includes(value);
      const ref=typeof f[key+"Report"]==="string"?f[key+"Report"].trim():"";
      const passes=value===limit||limit==="Ra"&&value==="R200";
      checks.push({name:"Bbl "+article+" · "+title,value:known?value:null,limit,
        status:!known?"open":!passes?"afwijking":!ref?"open":"bewijs beoordelen"});
      proof("NEN 6075 · "+title,"ja",key+"Report","rapport scheiding");
    }
    if(f.intoProtectedApply===true){
      check("Bbl 4.60 lid 2 · branddoorslag, vlamdichtheid in minuten",f.fireSeal,20);
      proof("NEN 6068 · branddoorslag","ja","fireSealRef","rapport");
    }
    conditional("Bbl 4.60 lid 1 · vanuit beschermd deel binnen brandcompartiment","protectedInside",()=>{
      check("Bbl 4.60 lid 1 · WBDBO in minuten",f.wbdbo,30);
      proof("NEN 6068 · WBDBO","ja","wbdboRef","rapport");
    });
  });
  conditional("Bbl 4.120 · sanitaire scheiding","wetSurface",()=>{
    check("Bbl 4.120 · gemiddelde wateropname",f.absMean,0,.01);
    check("Bbl 4.120 · hoogste wateropname",f.absPeak,Number.isFinite(f.absMean)?Math.max(0,f.absMean):0,.2);
    check("Bbl 4.120 · hoogte behandelde zone mm",f.waterHeight,1200);
  conditional("Bbl 4.120 lid 2 · bij bad of douche","bathZone",()=>{
      check("Bbl 4.120 · lengte bij bad of douche mm",f.bathLength,3000);
      check("Bbl 4.120 · hoogte bij bad of douche mm",f.bathHeight,2100);
    });
  });
  if(f.stair==="ja")check("Bbl 4.216 lid 1 · draait tegen vluchtrichting",yes(f.against),0,0);
  else if(f.stair!=="nee")check("Bbl 4.216 lid 1 · deur naar trappenhuis",null,null);
  if(f.supply==="mechanisch"||f.mechanical)
    check("Bbl 4.124 lid 4 · handmatig uitschakelbaar",yes(f.manualOff),1,1);
  for(const [key,label,rate] of extraRooms){
    if(f[key+"Active"]!==true)continue;
    const area=f[key+"Area"];
    const name="Bbl 4.125 · "+label;
    if(!Number.isFinite(area)||area<=0){check(name,null,null);continue}
    if(key==="waste"&&area<=1.5){
      checks.push({name,status:"n.v.t.",limit:"alleen boven 1,5 m²",value:area});continue;
    }
    const need=Math.max(key==="gas"?2:0,area*rate);
    check(name+" dm³/s",f[key+"Flow"],need);
    check(label+" · niet-afsluitbaar",yes(f[key+"Fixed"]),1,1);
    if(key==="hall"||key==="waste"){
      check("Bbl 4.127 · "+label+" · directe toevoer buiten",yes(f[key+"In"]),1,1);
      check("Bbl 4.128 · "+label+" · directe afvoer buiten",yes(f[key+"Out"]),1,1);
    }
  }
  const road="Bbl 4.35 · geopend onderdeel";
  const known=["deur","nooddeur","raam"].includes(f.roadPart);
  if(f.road==="geen")checks.push({name:road,status:"n.v.t.",limit:"buiten zone"});
  else if(!known||!["auto","strook","overig"].includes(f.road))check(road,null,null);
  else if((f.road==="overig"&&f.roadPart==="nooddeur")||
    (f.roadPart!=="raam"&&Number.isFinite(f.roomArea)&&f.roomArea>0&&f.roomArea<.5)){
    checks.push({name:road,status:"uitgezonderd",limit:"lid 2 of 3"});
  }else{
    const min=f.road==="overig"?2200:4200;
    const value=Number.isFinite(f.roadHeight)?f.roadHeight:null;
    checks.push({name:road,value,limit:"> "+min+" mm",status:value==null?"open":value>min?"binnen grens":"afwijking"});
  }
  if(f.wet==="bad"||f.wet==="wc")check("Bbl 4.122 · ventilatie sanitair dm³/s",f.wetFlow,f.wet==="bad"?14:7);
  else if(f.wet!=="geen")check("Bbl 4.122 · sanitair",null,null);
  if(["wc","bad"].includes(f.wet))check("Bbl 4.128 · sanitair directe afvoer buiten",yes(f.wetOut),1,1);
  check("Bbl 4.131 · te openen ramen of geschikte deuren in verblijfsruimte",
    Number.isSafeInteger(f.spuiCount)?f.spuiCount:null,1);
  function proof(name,scope,key,limit){
    const ref=typeof f[key]==="string"?f[key].trim():"";
    const status=!ref?"open":scope==="nee"?"n.v.t.":scope==="ja"?"bewijs beoordelen":"open";
    checks.push({name,limit,value:ref||null,status});
    return scope==="ja"&&!!ref;
  }
  const security=proof("Bbl 4.100 · bereikbaarheid NEN 5087",f.reachable,"reachRef","onderbouwing toepasselijkheid");
  if(f.reachable==="ja")check("Bbl 4.100 · NEN 5096 opgegeven klasse",
    security&&Number.isInteger(f.resistance)&&f.resistance<=6?f.resistance:null,2);
  proof("Bbl 4.118 · waterdichtheid",f.envelope,"waterRef","NEN 2778 of motivatie");
}
