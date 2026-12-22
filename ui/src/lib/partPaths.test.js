import test from "node:test";
import assert from "node:assert/strict";
import {existsSync,readFileSync} from "node:fs";
import {holesOf,partPath,pathsOf} from "./partPaths.js";
import {contourIssues} from "./contourDesk.js";

const square=[[0,0],[1,0],[1,1]];
test("a part of an older project has its one opening under another name",()=>{
 assert.deepEqual(holesOf({hole:[]}),[]);
 assert.deepEqual(holesOf({hole:square}),[square]);
 assert.deepEqual(holesOf({holes:[square,square]}),[square,square]);
 assert.equal(partPath({path:square,holes:[square]},()=>"M"),"MM");
});

const file=new URL("../../public/wasm/ofs_wasm_bg.wasm",import.meta.url);
test("the screens can read the parts as the core gives them",{skip:!existsSync(file)},async()=>{
 const wasm=await import("../../public/wasm/ofs_wasm.js");
 wasm.initSync({module:readFileSync(file)});
 const k=JSON.parse(wasm.create_kozijn("Raam","R1",1000,1400));
 k.cells[0].panelType="turn";
 const parts=JSON.parse(wasm.preview_parts(JSON.stringify(k)));
 assert.ok(parts.some(p=>holesOf(p).length),"a leaf has an opening");
 assert.ok(parts.every(p=>pathsOf(p).every(path=>path.length>2)));
 assert.deepEqual(contourIssues(k,parts),[]);
});
