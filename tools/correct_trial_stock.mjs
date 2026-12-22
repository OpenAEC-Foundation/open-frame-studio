import {snapshotLayer} from "../ui/src/lib/projectLayer.js";
// Recompute the trial minimum from the two line plans. Never transfer an
// allowance between different material, profile, length or article revisions.
import fs from "node:fs";
import assert from "node:assert/strict";
import * as wasm from "../ui/public/wasm/ofs_wasm.js";
import {planStock} from "../ui/src/lib/partPlan.js";
const root="docs/Werkplaats/", project=JSON.parse(fs.readFileSync(root+"Werkplaats.ofs","utf8"));
wasm.initSync({module:fs.readFileSync("ui/public/wasm/ofs_wasm_bg.wasm")});
const revisions=[];
for(const k of project.kozijnen.slice(0,4)){
  const {lines}=JSON.parse(fs.readFileSync("docs/Orderproeven/"+k.mark+"-simulatie.json"));
  const file=root+k.mark+".json";
  const p=JSON.parse(fs.readFileSync(file));
  for(const cut of p.cuts){
    const members=lines.map(l=>l.billets.find(b=>b.id===cut.pieceId));
    if(!members.every(b=>b.joinery&&!b.joinery.host))continue;
    assert.ok(lines.every(l=>l.pairs.length===16&&l.pairs.every(v=>v.valid)));
    const {pieceId,netLengthMm,profileName,material}=cut;
    const grossLengthMm=Math.max(...members.map(b=>b.fit.stock.length));
    assert.ok(members.every(b=>b.net===netLengthMm&&b.material===material&&b.profile===profileName));
    assert.equal(grossLengthMm,netLengthMm+60);
    assert.ok([netLengthMm+44,grossLengthMm].includes(cut.grossLengthMm));
    k.stockMinima??={};
    k.stockMinima[pieceId]={netLengthMm,profileName,material,grossLengthMm};
    cut.grossLengthMm=grossLengthMm;
  }
  assert.equal(Object.keys(k.stockMinima).length,4);
  const opts=p.library?.process??{source:"OFS proefvoorraad",stock:6000,kerf:3.2,price:0,minutes:0,hourly:0};
  const key=p.library?"stock":"trialStockPlan";
  p[key]=planStock(p.cuts,opts,p.count);
  assert.ok(p[key]&&!p[key].excluded.length);
  revisions.push([file,p]);
}
const text=JSON.stringify(project);
wasm.open_project_json(text);
const jobs=JSON.parse(wasm.get_production_data_project());
for(const [i,[,plan]] of revisions.entries()){
  for(const c of plan.cuts)assert.equal(jobs[i].cutList.find(v=>v.pieceId===c.pieceId)?.grossLengthMm,c.grossLengthMm,c.pieceId);
}
for(const [file,p] of revisions)fs.writeFileSync(file,JSON.stringify(p,null,2));
for(const dir of [root,"docs/Orderproeven/"])fs.writeFileSync(dir+"Werkplaats.ifcx",snapshotLayer(text));
console.log("16 minima bevestigd door WASM. Vier materiaalplannen herberekend.");
