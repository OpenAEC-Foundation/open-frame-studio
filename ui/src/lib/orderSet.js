// Offline inspection of explicitly mapped production records. No controller output.
import {operationAudit} from "./nativeOperations.js";
export const orderColumns=[
  ["article","Artikel"],["barcode","Barcode"],["count","Aantal"],["length","Brutolengte"],
  ["width","Brutobreedte"],["height","Brutohoogte"],["netHeight","Bos-machinehoogte incl. kop"]
];
export function recordPaths(rows){
  const paths=new Set();
  for(const {path} of rows){
    paths.add(path);
    if(path.startsWith("/"))for(const match of path.matchAll(/\[\d+\]/g))
      paths.add(path.slice(0,match.index)+"[*]"+path.slice(match.index+match[0].length));
  }
  return [...paths];
}
function extract(rows,map){
  const fields=Object.entries(map);
  const values=new Map(rows.map(r=>[r.path,r.value]));
  const groups=new Map();
  let parent;
  for(const [key,path] of fields){
    const parts=path.split("[*]");
    if(parts.length>2)throw Error("Gebruik één herhaalde XML-laag.");
    const repeated=parts.length===2;
    const prefix=repeated?parts[0]:"";
    if(parent!==undefined&&parent!==prefix)throw Error("Gebruik voor alle velden dezelfde herhaalde XML-laag.");
    parent=prefix;
    if(!repeated){
      if(!groups.has(0))groups.set(0,{});
      groups.get(0)[key]=values.get(path);
      continue;
    }
    for(const row of rows){
      if(!row.path.startsWith(prefix+"["))continue;
      const m=row.path.slice(prefix.length).match(/^\[(\d+)\](.*)$/);
      if(!m)continue;
      if(!groups.has(m[1]))groups.set(m[1],{});
      if(m[2]===parts[1])groups.get(m[1])[key]=row.value;
    }
  }
  return groups;
}
const finite=n=>Number.isFinite(n)&&n>0;
const decimal=s=>/^\d+(?:[.,]\d+)?$/.test(s)?Number(s.replace(",",".")):null;
export function orderSet(batch,refs,config){
  const bos=batch.model.family==="bos",issues=[],records=[],files=[];
  const map=Object.fromEntries(orderColumns.filter(([key])=>(bos||key!=="netHeight")&&config[key])
    .map(([key])=>[key,config[key]]));
  if(config.detailFields===true){
    const keys=bos?["startProjection","endProjection"]:["handing","groupCount"];
    for(const key of keys){
      if(!config[key])issues.push("Ontbrekend detailveld · "+key);
      else map[key]=config[key];
    }
    if(!bos&&(!config.leftCode?.trim()||!config.rightCode?.trim()||config.leftCode===config.rightCode))
      issues.push("Kies twee verschillende codes voor links en rechts.");
  }
  if(!bos&&config.repos===true){
    if(config.modePath)map.mode=config.modePath;
    else issues.push("Koppel de sponningklemmodus van repos-easy.");
    if(!["2","3"].includes(config.mode))issues.push("Bevestig de sponningklemmodus 2 of 3.");
  }
  const result={format:"OFS-ordercontrole-1",release:false,line:batch.line,model:batch.model.name,
    version:batch.version,mark:batch.mark,direction:batch.direction,units:batch.units,holds:batch.holds,
    mapping:map,expectedMode:!bos&&config.repos===true?config.mode:null,originalV1:bos&&config.originalV1===true,files,records,issues};
  // An independent file list checks identity only. It cannot certify the issuer.
  const manifest=new Map();
  if(config.verifyFiles){
    for(const line of String(config.manifest??"").split(/\r?\n/)){
      if(!line.trim())continue;
      const [name,hash,...extra]=line.split(/[;\t]/).map(s=>s.trim());
      if(!name||extra.length||!/^([a-f0-9]{64})$/i.test(hash)||manifest.has(name)){
        issues.push("Ongeldige of dubbele bestandsregel in leverancierslijst.");continue;
      }
      manifest.set(name,hash.toLowerCase());
    }
    result.source=config.origin?.trim();
    if(!manifest.size||!result.source)issues.push("Leverancierslijst of herkomst ontbreekt.");
  }
  const header=config.checkHeader===true;
  if(header){
    const target=config.headerValue?.trim();
    result.header={path:config.headerPath,target,kind:bos?"WindowMaster-opstelling":"Conturex-II opdrachtnummer"};
    if(!config.headerPath||!target||bos&&!/^[1-4]$/.test(target))
      issues.push("Kies een exact veldpad en geldige waarde voor de orderkop.");
    if(bos&&batch.interfaceRef?.setup!=null&&String(batch.interfaceRef.setup)!==target)
      issues.push("WindowMaster-opstelling wijkt af van de gekozen installatie.");
    if(!bos&&!config.dbRef?.trim())issues.push("Referentie van de database-uitgifte ontbreekt.");
    if(!bos)result.header.dbRef=config.dbRef;
  }
  if(!batch.version?.trim())issues.push("Besturing en protocolversie ontbreken.");
  if(!refs.length)issues.push("Geen orderbestanden.");
  const paths=Object.values(map);
  if(new Set(paths).size!==paths.length)issues.push("Dubbele veldkoppeling.");
  for(const [key,label] of orderColumns)if((bos||key!=="netHeight")&&!map[key])issues.push(label+" niet gekoppeld.");
  if(!bos&&map.barcode&&!map.barcode.startsWith("[DRUCK]/"))issues.push("Controleer het barcodeveld in [DRUCK] voor deze Nexus-proef.");
  // Match exact strings from an independent label list. Never parse codes as numbers.
  const labels=new Map(),labelCodes=new Set();
  if(!config.labels?.trim())issues.push("Onafhankelijke etikettenlijst ontbreekt. Alleen barcodevorm en dubbelen gecontroleerd.");
  else for(const [i,line] of config.labels.trim().split(/\r?\n/).entries()){
    const [article,code,...extra]=line.split(/[;\t]/).map(s=>s.trim());
    if(!article||!code||extra.length||labels.has(article)||labelCodes.has(code)){
      issues.push("Etikettenlijst · ongeldige of dubbele regel "+(i+1));continue;
    }
    labels.set(article,code);labelCodes.add(code);
  }
  const scans=new Map();
  if(bos&&config.ics===true){
    if(!config.scanRows?.trim())issues.push("Maatcontrole geselecteerd zonder meetregels.");
    else for(const [i,line] of config.scanRows.trim().split(/\r?\n/).entries()){
      const [code,...dims]=line.split(/[;\t]/).map(s=>s.trim());
      const values=dims.map(decimal);
      if(!code||values.length!==3||!values.every(finite)||scans.has(code)){
        issues.push("Maatcontrole · dubbele of ongeldige regel "+(i+1));continue;
      }
      scans.set(code,values);
    }
  }
  const items=new Map(batch.billets.map(b=>[b.id,b])),seen=new Set(),codes=new Set(),hashes=new Set();
  for(const id of labels.keys())if(!items.has(id))issues.push("Onbekend artikel in etikettenlijst · "+id);
  if(items.size!==batch.billets.length)issues.push("Dubbele artikelnummers in het model.");
  for(const ref of refs){
    const {name,hash,encoding,rows}=ref;
    const marker=bos?rows.filter(r=>/\/(?:[^/]+:)?(?:Protrusion|SuctionCups)(?:\[|\/|$)/.test(r.path)).map(r=>r.path):
      rows.filter(r=>r.path.startsWith("[DRUCK]/")).map(r=>r.path);
    const metadata={name,hash,encoding,marker};
    if(config.verifyFiles){
      metadata.expectedHash=manifest.get(name);
      if(!metadata.expectedHash||hash!==metadata.expectedHash)issues.push(name+" · bestandsnaam of SHA-256 wijkt af.");
      manifest.delete(name);
    }
    if(header){
      const matches=rows.filter(r=>r.path===config.headerPath);
      metadata.headerValue=matches[0]?.value;
      if(matches.length!==1||!metadata.headerValue||metadata.headerValue!==result.header.target)
        issues.push(name+" · "+result.header.kind+" ontbreekt of wijkt af.");
    }
    files.push(metadata);
    if(hashes.has(hash))issues.push(name+" · identieke bestandsinhoud.");
    hashes.add(hash);
    if(!bos&&!marker.length)issues.push(name+" · sectie [DRUCK] ontbreekt.");
    let groups;
    try{groups=extract(rows,map)}catch(e){issues.push(e.message);break}
    if(!groups.size)issues.push(name+" · geen passende records.");
    for(const [index,row] of groups){
      const id=row.article,part=items.get(id);
      const errors=[];
      const expected={article:part?.id,count:part?.quantity,...part?.fit?.stock};
      expected.barcode=labels.get(id);
      if(labels.size&&(!expected.barcode||expected.barcode!==row.barcode))errors.push("Barcode ontbreekt of wijkt af van etikettenlijst.");
      if(bos)expected.netHeight=part?.allowance?.netHeight;
      if(!part)errors.push("Artikel onbekend of ontbreekt.");
      if(seen.has(id))errors.push("Dubbele artikelregel. Groepeer kopieën per artikel.");
      seen.add(id);
      if(!row.barcode)errors.push("Barcode ontbreekt.");
      else{
        if(result.originalV1&&!/^\d{7}$/.test(row.barcode))errors.push("WindowMaster v1 vereist zeven cijfers.");
        if(codes.has(row.barcode))errors.push("Dubbele barcode.");
        codes.add(row.barcode);
      }
      if(part){
        if(config.operations===true){
          expected.operations=operationAudit(rows,index,part,batch,config);
          errors.push(...expected.operations.errors);
        }
        if(config.detailFields===true){
          if(bos){
            const projection=part.fit?.grip?.projection;
            for(const [i,key] of ["startProjection","endProjection"].entries()){
              expected[key]=projection?.[i];
              if(!Number.isFinite(expected[key])||decimal(row[key])!==expected[key])
                errors.push("Uitsteek "+(i?"einde":"begin")+" onbekend of afwijkend.");
            }
          }else{
            expected.handing=batch.direction==="L"?config.leftCode:batch.direction==="R"?config.rightCode:null;
            expected.groupCount=part.nexus?.groups?.length;
            if(!expected.handing||row.handing!==expected.handing)errors.push("Richting ontbreekt of wijkt af.");
            if(!Number.isInteger(expected.groupCount)||!/^\d+$/.test(row.groupCount)||Number(row.groupCount)!==expected.groupCount)
              errors.push("Aantal Nexus-vlakgroepen onbekend of afwijkend.");
          }
        }
        if(part.shortage>0)errors.push("Zaagstuk "+part.shortage+" mm te kort voor proefmaat.");
        if(part.joinery)expected.connectionStudy={role:part.role,ends:part.joinery.ends,release:false};
        if(part.geometryOnly)errors.push("Alleen geometrie. Materiaal niet bevestigd voor houtlijn.");
        if(bos&&config.ics===true){
          const scan=scans.get(row.barcode);
          expected.scan=scan;
          if(!scan)errors.push("Geen meetregel voor deze barcode.");
          else if(["length","width","height"].some((key,j)=>scan[j]!==expected[key]||scan[j]!==decimal(row[key])))
            errors.push("Maatafwijking tussen meetregel, order of model.");
        }
        if(!bos&&config.repos===true&&(!["2","3"].includes(row.mode)||row.mode!==config.mode))
          errors.push("Afwijkende sponningklemmodus repos-easy.");
        if(!part.setup)errors.push("Opstelling ontbreekt.");
        if(!/^\d+$/.test(row.count)||!Number.isSafeInteger(part.quantity)||part.quantity<1||Number(row.count)!==part.quantity)
          errors.push("Aantal ontbreekt of wijkt af.");
        for(const [key,label] of orderColumns.slice(3)){
          if(key==="netHeight"&&!bos)continue;
          if(!finite(expected[key])||decimal(row[key])!==expected[key])errors.push(label+" onbekend of afwijkend.");
        }
      }
      records.push({name,index,row,expected,errors});
    }
  }
  for(const name of manifest.keys())issues.push("Bestand uit leverancierslijst ontbreekt · "+name);
  for(const code of scans.keys())if(!codes.has(code))issues.push("Meetregel zonder orderbarcode · "+code);
  for(const id of items.keys())if(!seen.has(id))issues.push("Ontbrekend artikel · "+id);
  if(config.operations===true&&!records.some(r=>r.expected.operations?.records.length))
    issues.push("Geen gekoppelde bewerkingen voor deze variant.");
  if(!records.length)issues.push("Geen onderdelen vergeleken.");
  return result;
}
