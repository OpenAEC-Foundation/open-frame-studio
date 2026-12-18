import JsBarcode from "jsbarcode";

// 68 mm usable width, at least 0.25 mm per module, 10X quiet zones.
export function encodeLabel(code, mm=68) {
  if (typeof code!=="string" || code.length>42 || !/^[\x20-\x7e]+$/.test(code) || !code.trim()) return null;
  const target = {};
  JsBarcode(target, code, {format:"CODE128", displayValue:false});
  const bits = target.encodings.map(e=>e.data).join("");
  if (bits.length+20>mm*4) return null;
  const path = Array.from(bits.matchAll(/1+/g), m=>
    "M"+(10+m.index)+" 0h"+m[0].length+"v40h-"+m[0].length+"Z").join("");
  return {path,width:bits.length+20};
}
export function labelRows(rows,parts) {
  return rows.flatMap(({k,production})=>(parts?production?.cutList||[]:[{pieceId:k.mark,quantity:1}])
    .map(p=>({code:p.pieceId,title:parts?k.mark+" · "+p.profileName:k.name,copies:p.quantity*(k.studio?.ifcInstances?.length||1)})));
}
