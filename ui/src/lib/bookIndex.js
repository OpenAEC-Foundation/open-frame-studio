import {count} from "./contourDesk.js";
const folded=s=>s.trim().toUpperCase();
const dim=/\b(\d{3,5})\s*[x×*]\s*(\d{3,5})\s*(?:mm\b)?/i;
const mark=/\bMerk\s*[:#-]?\s*([\w.-]+)/i;
const amount=/(?:^|\s)(\d{1,4})\s*[x×](?!\s*\d)/i;
const side=s=>/binnenaanzicht/i.test(s)?"Binnen":/buitenaanzicht/i.test(s)?"Buiten":"Onbekend";
export function indexPage(tokens,page,source="PDF"){
 const clean=tokens.filter(t=>t.text?.trim()).map(t=>({...t,text:t.text.trim()})).sort((a,b)=>a.y-b.y||a.x-b.x);
 const lines=[];
 for(const t of clean){
  let line=lines.at(-1);
  if(!line||t.y-line.y>Math.max(1.7,(t.h||8)*.35))lines.push(line={y:t.y,words:[]});
  line.words.push(t)
 }
 const join=words=>words.slice().sort((a,b)=>a.x-b.x).map(t=>t.text).join(" ");
 const text=lines.map(l=>join(l.words)).join("\n");
 const ratios=[...new Set(Array.from(text.matchAll(/\b1\s*:\s*(\d{1,4})\b/g),m=>Number(m[1])))];
 const view=/binnenaanzicht/i.test(text)&&/buitenaanzicht/i.test(text)?"Gemengd":side(text),scale=ratios.length===1?ratios[0]:null;
 const rows=[];
 function push(name,w,h,qty,annotation){
  if(!name||![w,h].every(n=>n>=200&&n<=12000))return;
  rows.push({mark:name,width:+w,height:+h,qty:+qty||null,page,view,scale:scale?+scale:null,source,annotation})
 }
 // Pair a heading with its nearest dimension label in the same column.
 for(const l of lines){
  const words=l.words.slice().sort((a,b)=>a.x-b.x);
  const starts=words.filter(t=>/^merk\b/i.test(t.text));
  for(const [i,t] of starts.entries()){
   const inColumn=a=>a.x>=t.x-4&&a.x<(starts[i+1]?.x??Infinity)-4;
   const title=join(words.filter(inColumn)),name=title.match(mark)?.[1];
   if(!name||/^(aantal|type|breedte|naam)$/i.test(name))continue;
   for(const next of lines.filter(n=>n.y>=l.y)){
    const label=join(next.words.filter(inColumn));
    if(next!==l&&mark.test(label))break;
    const d=label.match(dim);
    if(d){push(name,d[1],d[2],title.match(amount)?.[1],label);break}
   }
  }
 }
 // Flat schedules with explicit heading columns, including W/H exports.
 let headers;
 for(const l of lines){
  const a=join(l.words).split(/\s+/),keys=a.map(s=>s.toLowerCase());
  const find=re=>keys.findIndex(x=>re.test(x));
  const indices=[find(/^(merk|mark)$/),find(/^(breedte|b|w)$/),find(/^(hoogte|h)$/),find(/^(aantal|qty|st)$/)];
  if(indices.slice(0,3).every(i=>i>=0)){headers=indices;continue}
  if(headers&&a.length>=3){
   const [m,w,h,n]=headers.map(i=>a[i]);
   if(/^[\w.-]+$/.test(m)&&/^\d+$/.test(w)&&/^\d+$/.test(h))push(m,w,h,n,join(l.words))
  }
 }
 return {page,text,rows,view,scale};
}
export function compareSchedule(row,frames,tolerance=2){
 const exact=frames.filter(k=>folded(k.mark)===folded(row.mark));
 const same=frames.filter(k=>Math.abs(k.frame.outerWidth-row.width)<=tolerance&&Math.abs(k.frame.outerHeight-row.height)<=tolerance);
 const candidates=exact.length?exact:same,k=candidates.length===1?candidates[0]:null;
 if(!k)return {issues:[candidates.length?"Meerdere kandidaten":"Niet gevonden"],score:0};
 const dx=Math.round(k.frame.outerWidth-row.width),dy=Math.round(k.frame.outerHeight-row.height);
 const issues=[];
 if(!exact.length)issues.push("Ander merk");
 if(Math.abs(dx)>tolerance||Math.abs(dy)>tolerance)issues.push("Maatverschil");
 if(!row.qty||row.qty!==count(k))issues.push(row.qty?"Aantal verschilt":"Aantal ontbreekt");
 if(row.view!=="Buiten")issues.push("Aanzicht controleren");
 if(row.source==="OCR")issues.push("Controleer OCR");
 const guids=(k.studio?.ifcInstances??[]).map(i=>i.guid);
 if(!guids.length)issues.push("Geen IFC-koppeling");
 return {id:k.id,name:k.mark,guids,dx,dy,qty:count(k),issues,score:Math.max(0,100-(exact.length?0:35)-(same.includes(k)?0:35)-(row.qty===count(k)?0:10)-(row.source==="OCR"?10:0)-(row.view==="Buiten"?0:10))};
}
export function pdfTokens(page,items){
 const vp=page.getViewport({scale:1});
 return items.filter(t=>t.str?.trim()&&Math.abs(t.transform[0])>Math.abs(t.transform[1])).map(t=>{
  const [x,y]=vp.convertToViewportPoint(t.transform[4],t.transform[5]);
  return {x,y,h:t.height,text:t.str}
 })
}
