import {planar,stepFaces} from "./hsCadReaders.js";
import stepURL from "replicad-opencascadejs/wasm?url";
import dwgURL from "../../node_modules/@mlightcad/libredwg-web/wasm/libredwg-web.wasm?url";
self.onmessage=async({data:{ext,bytes}})=>{
  try{
    const quiet=()=>{};
    const sig=new TextDecoder().decode(bytes.slice(0,128));
    let doc;
    if(ext==="step"||ext==="stp"){
      if(!sig.includes("ISO-10303-21"))throw Error("Geen STEP Part 21-bestand.");
      const {default:init}=await import("replicad-opencascadejs");
      const oc=await init({locateFile:()=>stepURL,print:quiet,printErr:quiet});
      doc=stepFaces(oc,bytes);
    }else{
      if(ext==="dwg"){
        if(!/^AC\d{4}/.test(sig))throw Error("Ongeldige DWG-kop.");
        const {LibreDwg}=await import("@mlightcad/libredwg-web");
        const {default:create}=await import("../../node_modules/@mlightcad/libredwg-web/wasm/libredwg-web.js");
        const lib=LibreDwg.createByWasmInstance(await create({locateFile:()=>dwgURL,print:quiet,printErr:quiet}));
        bytes=lib.dwg_write_dxf(bytes);
        if(!bytes?.length)throw Error("Deze DWG-versie kon niet worden geconverteerd.");
      }else if(ext!=="dxf"||sig.includes("AutoCAD Binary DXF"))throw Error("Kies DWG, tekst-DXF, STEP of STP.");
      doc=planar(bytes);
    }
    self.postMessage({doc});
  }catch(e){self.postMessage({error:String(e?.message||"CAD-geometrie onleesbaar.").slice(0,250)})}
};