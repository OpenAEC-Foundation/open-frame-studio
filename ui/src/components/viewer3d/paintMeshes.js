import {finish} from "../../lib/finish.js";
import {ralToHex} from "../../lib/ral-colors.js";
// Work in frame coordinates before orbiting or mirroring. Sections split
// at mid-depth so returns and faces use the same local reference.
export function paintMeshes(T,group,k,cells){
 const f=k.frame;
 if(!k.studio?.colors&&!k.studio?.cells&&f.colorOutside===f.colorInside)return;
 const roles={"frame-member":"frame",door:"door",sash:"sash",panel:"panel",divider:"divider",roede:"bars",bead:"bead"};
 for(const mesh of group.children){
   let role=roles[mesh.userData?.role];
   if(!role||!mesh.isMesh||!mesh.material?.isMeshStandardMaterial)continue;
   mesh.updateMatrix();
   mesh.geometry.computeBoundingBox();
   const box=mesh.geometry.boundingBox.clone().applyMatrix4(mesh.matrix),center=box.getCenter(new T.Vector3());
   const job=cells.find(({rect:r})=>center.x>=r.x-1&&center.x<=r.x+r.width+1&&-center.y>=r.y-1&&-center.y<=r.y+r.height+1);
   const idx=job?.cellIndex;
   if(role==="sash"&&job?.door)role="door";
   const parts=role==="frame"?["top","bottom","left","right"]:[role];
   const colors=parts.flatMap(part=>["outside","inside"].map(side=>new T.Color(ralToHex(finish(k,part,idx,side)))));
   const mat=mesh.material.clone();mesh.material=mat;
   mat.color.copy(colors[0]);
   const origin=mesh.matrix.clone(),depth=role==="frame"?0:center.z;
   mat.customProgramCacheKey=()=>"ofs-face-"+parts.length;
   mat.onBeforeCompile=shader=>{
     shader.uniforms.partTransform={value:origin};
     shader.uniforms.finishColors={value:colors};
     shader.uniforms.stock={value:new T.Vector3(f.outerWidth,f.outerHeight,depth)};
     shader.vertexShader="uniform mat4 partTransform; varying vec3 localFinish;\n"+shader.vertexShader.replace("#include <begin_vertex>","#include <begin_vertex>\nlocalFinish=(partTransform*vec4(position,1.)).xyz;");
     shader.fragmentShader="varying vec3 localFinish; uniform vec3 stock; uniform vec3 finishColors["+colors.length+"];\n"+shader.fragmentShader.replace("#include <color_fragment>",[
        "int faceIdx=localFinish.z>stock.z?1:0;",
        parts.length===4?"float u=localFinish.x;float v=-localFinish.y;faceIdx+=min(u,stock.x-u)<min(v,stock.y-v)?(u<stock.x*0.5?4:6):(v<stock.y*0.5?0:2);":"",
        "diffuseColor.rgb=finishColors[faceIdx];"
      ].join("\n"));
   };
 }
}
