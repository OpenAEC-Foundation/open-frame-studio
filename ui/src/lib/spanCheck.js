import {grid,pressure,fingerprint} from "./spanGrid.js";
const widths=Array.from({length:9},(_,i)=>400+i*200);
export const spanOptions=Object.entries(grid).map(([key,{type,width,depth}])=>
  [key,key+" · "+(type<"G"?"stijl ":"dorpel ")+type+" · "+width+" × "+depth]);
function weights(axis,value){
  if(!Number.isFinite(value)||value<axis[0]||value>axis.at(-1))return [];
  const hi=axis.findIndex(n=>value<=n);
  if(value===axis[hi])return [[hi,1]];
  const fraction=(value-axis[hi-1])/(axis[hi]-axis[hi-1]);
  return [[hi-1,1-fraction],[hi,fraction]];
}
export function spanCheck(f){
  const row=Object.hasOwn(grid,f.table)?grid[f.table]:null;
  if(!row)return {issue:"Selecteer de juiste doorsnede en profielvorm in KVT 30."};
  const info={table:f.table,fingerprint,points:[]};
  const fail=issue=>({...info,issue});
  if(![f.adjacentA,f.adjacentB,f.memberWidth].every(v=>Number.isFinite(v)&&v>0))return fail("Vul beide dagmaten en de tussenmaat in.");
  info.mean=(f.adjacentA+f.adjacentB)/2+f.memberWidth;
  const rows=weights(widths,info.mean),cols=weights(pressure,f.wind);
  if(!rows.length||!cols.length)return fail("Buiten of zonder tabelwaarden voor vakmaat of winddruk.");
  if(f.memberWidth!==row.width||f.memberDepth!==row.depth)return fail("Doorsnede wijkt af van het tabelprofiel.");
  if(f.spanBasis!==true||!(Number.isFinite(f.glassLoad)&&f.glassLoad>0&&f.glassLoad<=25))return fail("Controleer houtklasse, profiel, verbindingen, beglazing en glasgewicht.");
  let raw=0,limit=0,reviewed=false;
  for(const [i,y] of rows)for(const [j,x] of cols){
    const series=row.values[i],mm=series[j];
    const rises=series.flatMap((v,k)=>v>series[k-1]?[k]:[]);
    let design=mm;
    if(rises.length){
      // These three 400 mm rows were checked against KVT 30.B7. A new
      // edition or a different anomaly must be reviewed before reuse.
      if(fingerprint!=="fea93fd2cb6f670cf9aeda4813f9e1e2cd30cf2cc984a56b545ac483f6acfef0"||
        i!==0||!["30.7.5","30.7.6","30.7.7"].includes(f.table))
        return fail("Gewijzigde winddrukreeks. Controleer de nieuwe bron.");
      // Greatest non-increasing minorant at the tabulated loads. Include
      // the entire raised plateau and never change the published values.
      design=Math.min(...series.slice(0,j+1));
      if(design!==mm||rises.includes(j+1))reviewed=true;
    }
    info.points.push({mean:widths[i],wind:pressure[j],mm,design,weight:x*y});
    raw+=x*y*mm;
    limit+=x*y*design;
  }
  info.published=+raw.toFixed(7);
  info.limit=+limit.toFixed(7);
  if(reviewed)info.note="KVT 30.B7 gecontroleerd. De OFS-ontwerpgrens gebruikt per vakmaat het laagste maximum tot en met de gekozen winddruk.";
  if(f.spanLength>info.limit&&f.spanLength<=info.published)
    info.issue="Binnen de gepubliceerde waarde maar boven de OFS-ontwerpgrens. Constructieve beoordeling nodig.";
  return info;
}
