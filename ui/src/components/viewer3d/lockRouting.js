import {strikeStages} from "../../lib/supplierSections.js";
import {CSG} from "three-csg-ts";

function cut(THREE,mesh,stock,geo,x,y,z){
  const tool=new THREE.Mesh(geo,mesh.material);
  tool.position.set(x,-y,z);
  tool.updateMatrix();
  const result=stock.subtract(CSG.fromMesh(tool));
  geo.dispose();
  return result;
}

export function throughHoles(T,mesh,f,route,stock){
  const lock=route.nemef,s=lock.spindle;
  if(!s)return stock;
  const x=route.side==="left"?f.outerWidth-53-s.dm:53+s.dm;
  const h=f.frameDepth+2;
  for(const [dy,r] of [[0,9],[s.pc,9],[s.pc+s.tail,s.lower/2]]){
    const tool=new T.CylinderGeometry(r,r,h,32).rotateX(Math.PI/2);
    stock=cut(T,mesh,stock,tool,x,lock.top+s.y+dy,0);
  }
  return cut(T,mesh,stock,new T.BoxGeometry(s.lower,s.tail,h),x,lock.top+s.y+s.pc+s.tail/2,0);
}

// A stepped exterior door has a second solid on its room side.
export function innerBores(T,mesh,f,route){
  if(!route?.nemef?.spindle)return mesh;
  mesh.updateMatrix();
  const result=CSG.toMesh(throughHoles(T,mesh,f,route,CSG.fromMesh(mesh)),mesh.matrix,mesh.material);
  result.castShadow=result.receiveShadow=true;
  return result;
}

export function faceHoles(T,mesh,f,route,stock,z){
  const lock=route.nemef,s=lock.screws;
  if(!s)return stock;
  const x=53+4+(s.depth-1)/2;
  for(const dy of [s.upper,s.lower]){
    const tool=new T.CylinderGeometry(s.diameter/2,s.diameter/2,s.depth+1,20).rotateZ(Math.PI/2);
    stock=cut(T,mesh,stock,tool,route.side==="left"?f.outerWidth-x:x,lock.top+lock.plateTop+dy,z);
  }
  return stock;
}

export function strikePocket(T,mesh,f,route){
  const l=route.nemef,s=l.strike,left=route.side==="right";
  const z=(route.outside?-1:1)*(f.frameDepth/2-l.axis);
  mesh.updateMatrix();
  let stock=CSG.fromMesh(mesh);
  for(const [offset,length,width,depth] of strikeStages(s)){
    const r=width/2,y=l.top+s.start+offset;
    const u=route.seat-(depth-1)/2,x=left?u:f.outerWidth-u;
    stock=cut(T,mesh,stock,new T.BoxGeometry(depth+1,length-width,width),x,y+length/2,z);
    for(const dy of [r,length-r]){
      const tool=new T.CylinderGeometry(r,r,depth+1,32).rotateZ(Math.PI/2);
      stock=cut(T,mesh,stock,tool,x,y+dy,z);
    }
  }
  const result=CSG.toMesh(stock,mesh.matrix,mesh.material);
  result.userData.strike=s;
  result.castShadow=result.receiveShadow=true;
  return result;
}

export function securityPin(T,frame,route,y){
  const u=53+route.leafPocket.depth-20.7/2;
  const z=(route.outside?-1:1)*(frame.frameDepth/2-route.leafPocket.width+14.2);
  const pin=new T.Mesh(new T.CylinderGeometry(5,5,20.7,32).rotateZ(Math.PI/2),
    new T.MeshStandardMaterial({color:0x567388,metalness:.45,roughness:.36}));
  pin.position.set(route.side==="left"?u:frame.outerWidth-u,-y,z);
  pin.userData.securityPin=true;
  return pin;
}
