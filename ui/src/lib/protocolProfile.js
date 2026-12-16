import {readFields,expectedFields,compareFields} from "./lineInterface.js";

export function decodeOrder(bytes,encoding="utf-8"){
  if(bytes.length>2000000)throw Error("Bestand groter dan 2 MB.");
  if(bytes[0]===255&&bytes[1]===254)encoding="utf-16le";
  if(bytes[0]===254&&bytes[1]===255)encoding="utf-16be";
  if(bytes[0]===239&&bytes[1]===187&&bytes[2]===191)encoding="utf-8";
  const decoder=new TextDecoder(encoding,{fatal:true});
  const text=decoder.decode(bytes);
  const declared=text.match(/^\s*<\?xml\s[^?]*encoding\s*=\s*["']([^"']+)["']/i)?.[1];
  if(declared&&!(declared.toLowerCase()==="utf-16"&&encoding.startsWith("utf-16"))&&
    new TextDecoder(declared).encoding!==decoder.encoding)throw Error("XML-declaratie en tekencodering verschillen.");
  return {text,encoding:decoder.encoding,rows:readFields(text)};
}

export function signature(item,batch,ref){
  const {orientation,stop,steps}=item.setup;
  return JSON.stringify([batch.line,batch.model.name,batch.version,batch.units,batch.direction,batch.interfaceRef??null,
    orientation,stop,item.role,item.material,item.setup.mitre,item.geometryOnly,ref.encoding,steps.map(s=>[s.kind,s.face,(s.footprint??s.coords).length,s.openStart,s.openEnd]),
    expectedFields(item,batch).map(([name])=>name)]);
}
function validate(batch,rows,keys){
  if(!batch.version?.trim())throw Error("Vul besturing en protocolversie in.");
  const mapped=keys.filter(Boolean);
  const paths=new Set(rows.map(r=>r.path));
  if(!mapped.length||mapped.some(p=>!paths.has(p))||new Set(mapped).size!==mapped.length)
    throw Error("Koppel minstens één bestaand veld en gebruik elk pad slechts één keer.");
}
export function saveProfile(item,batch,ref,paths){
  const keys=expectedFields(item,batch).map((_,i)=>paths[i]||"");
  validate(batch,ref.rows,keys);
  return {format:"OFS-veldprofiel-1",release:false,hash:ref.hash,signature:signature(item,batch,ref),
    keys,rows:ref.rows,baseline:compareFields(expectedFields(item,batch),ref.rows,keys).map(c=>c.status)};
}
export function useProfile(profile,item,batch,ref){
  const fields=expectedFields(item,batch);
  if(profile?.format!=="OFS-veldprofiel-1"||profile.release!==false||
    !/^[a-f0-9]{64}$/.test(profile.hash)||!Array.isArray(profile.keys)||profile.keys.length!==fields.length||
    profile.keys.some(p=>typeof p!=="string")||!Array.isArray(profile.rows)||!Array.isArray(profile.baseline)||
    profile.baseline.length!==fields.length||profile.signature!==signature(item,batch,ref))
    throw Error("Profiel past niet bij machine, versie, codering, ligging, richting of bewerkingen.");
  validate(batch,ref.rows,profile.keys);
  if(profile.rows.length!==ref.rows.length||profile.rows.some((r,i)=>r?.path!==ref.rows[i].path||typeof r.value!=="string"))
    throw Error("Veldstructuur of volgorde wijkt af van de eerste order.");
  const used=new Set(profile.keys);
  const changed=ref.rows.filter((r,i)=>!used.has(r.path)&&r.value!==profile.rows[i].value).map(r=>r.path);
  const different=ref.rows.some((r,i)=>r.value!==profile.rows[i].value)&&ref.hash!==profile.hash;
  return {keys:[...profile.keys],different,changed,hash:profile.hash,
    baselineEqual:profile.baseline.every(s=>s==="gelijk"),release:false};
}

// Preserve decimal convention and precision. No implied scaling or rounding.
function format(target,original){
  if(typeof target==="number"){
    const m=original.match(/^-?(\d+)(?:([.,])(\d+))?$/);
    if(!m||!Number.isFinite(target))throw Error("Onbekend getalformaat.");
    const n=m[3]?.length??0;
    if(n>12||Math.abs(target)>=1e21)throw Error("Getal buiten bereik.");
    const fixed=Math.abs(target).toFixed(n);
    if(Number(fixed)!==Math.abs(target))throw Error("Bronveld heeft te weinig decimalen.");
    const [int,dec]=fixed.split(".");
    const padded=m[1].startsWith("0")?int.padStart(m[1].length,"0"):int;
    return (target<0?"-":"")+padded+(dec?m[2]+dec:"");
  }
  if(typeof target!=="string"||!target.trim()||/[\x00-\x1f]/.test(target))throw Error("Ongeldig tekstveld.");
  return target;
}
export function roundTrip(item,batch,ref,keys){
  if(item.mill?.motion&&item.joinery?.host&&!item.mill.motion.stops)
    throw Error("Gestopte sponning mist een passende nabewerking.");
  if(item.mill&&(!item.mill.motion||item.mill.motion.hitCount||!item.mill.motion.centreCut||
     !batch.interfaceRef?.installation||!batch.interfaceRef?.tool||!batch.interfaceRef?.holder||!batch.interfaceRef?.macro))
    throw Error("Terugleesproef geblokkeerd. Controleer houder, inloop, installatie en gereedschapcodes.");
  if(item.geometryOnly)throw Error("Alleen geometrie. Geen terugleesproef voor dit materiaal op de houtlijn.");
  const fields=expectedFields(item,batch);
  validate(batch,ref.rows,keys);
  const comparison=compareFields(fields,ref.rows,keys);
  if(comparison.some(c=>/^(Bos|Nexus) (aantal wissels|wissel )/.test(c.name)&&c.status!=="gelijk"))
    throw Error("Wisselvolgorde of lokale posities wijken af. Controleer het installatiebestand.");
  if(comparison.some(c=>c.status==="open"||c.status==="dubbel")||keys.length!==fields.length||
     keys.length!==ref.rows.length)throw Error("Koppel alle bron- en doelvelden één op één voor de terugleesproef.");
  const replacements=new Map(comparison.map(c=>[c.path,format(c.target,c.value)]));
  const preview=readFields(ref.text,replacements);
  const rows=readFields(preview);
  if(rows.length!==ref.rows.length||rows.some((r,i)=>r.path!==ref.rows[i].path)||
     compareFields(fields,rows,keys).some(c=>c.status!=="gelijk"))throw Error("Teruglezen mislukt.");
  return {release:false,scope:"Lokale veldproef zonder machinevalidatie",preview,rows};
}
