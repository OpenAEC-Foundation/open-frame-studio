import {throughHoles,faceHoles} from "./lockRouting.js";
import {ivanaPattern} from "../../lib/supplierSections.js";
import {CSG} from "three-csg-ts";

// The same open-sided rounded pocket is projected on the workshop sheet.
// Paths run from the open edge to the two R10 internal corners in the V/Y plane.
export function routeJamb(THREE,mesh,frame,route,onLeaf=false){
  const half=route.length/2,r=route.radius,v=frame.frameDepth/2-route.width;
  const outer=frame.frameDepth/2+1;
  const shape=new THREE.Shape();
  shape.moveTo(outer,-half);
  shape.lineTo(v+r,-half);
  shape.absarc(v+r,-half+r,r,-Math.PI/2,-Math.PI,true);
  shape.lineTo(v,half-r);
  shape.absarc(v+r,half-r,r,Math.PI,Math.PI/2,true);
  shape.lineTo(outer,half);
  shape.closePath();
  const depth=onLeaf?route.depth+1:frame.frameWidth-route.seat+route.depth+1;
  const tool=new THREE.ExtrudeGeometry(shape,{depth,bevelEnabled:false,curveSegments:8});
  if(route.outside)tool.rotateY(Math.PI).translate(0,0,depth);
  const block=new THREE.Mesh(tool,mesh.material);
  block.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(
    new THREE.Vector3(0,0,1),new THREE.Vector3(0,-1,0),new THREE.Vector3(1,0,0)));
  const left=route.side==="left";
  // The door edge faces the opposite way to the jamb at the same hinge axis.
  if(onLeaf)block.position.x=left?52:frame.outerWidth-53-route.depth;
  else block.position.x=left?route.seat-route.depth:frame.outerWidth-frame.frameWidth-1;
  mesh.updateMatrix();
  let stock=CSG.fromMesh(mesh);
  for(const centre of route.centres){
    block.position.y=-centre;
    block.updateMatrix();
    stock=stock.subtract(CSG.fromMesh(block));
  }
  tool.dispose();
  if(route.ivana){
    const {diameter,depth:pilot}=route.ivana;
    const sign=left?1:-1;
    const direction=onLeaf?sign:-sign;
    const origin=left?0:frame.outerWidth;
    const x=origin+sign*(onLeaf?53:route.seat)+direction*(route.depth+(pilot-1)/2);
    const geo=new THREE.CylinderGeometry(diameter/2,diameter/2,pilot+1,16).rotateZ(Math.PI/2);
    const bore=new THREE.Mesh(geo,mesh.material);
    for(const centre of route.centres)for(const [dy,inset] of ivanaPattern){
      const z=(route.outside?-1:1)*(frame.frameDepth/2-route.width+inset);
      bore.position.set(x,-(centre+dy),z);
      bore.updateMatrix();
      stock=stock.subtract(CSG.fromMesh(bore));
    }
    geo.dispose();
    const d=route.ivana.receiverDepth;
    if(!onLeaf&&d){
      const socket=new THREE.CylinderGeometry(9,9,d+1,32).rotateZ(Math.PI/2);
      const drill=new THREE.Mesh(socket,mesh.material);
      for(const y of route.centres){
        drill.position.set(origin+sign*(route.seat-route.depth-(d-1)/2),-y,
          (route.outside?-1:1)*(frame.frameDepth/2-route.width+13.25));
        drill.updateMatrix();
        stock=stock.subtract(CSG.fromMesh(drill));
      }
      socket.dispose();
    }
  }
  const result=CSG.toMesh(stock,mesh.matrix,mesh.material);
  result.userData.routing=route;
  result.castShadow=result.receiveShadow=true;
  return result;
}

// Nemef B and C include 2 mm fitting allowance in the prepared route.
// Both depths refer to the uncut closing edge. End contours are schematic.
export function machineDoor(THREE,mesh,f,route){
  if(route?.leafPocket)mesh=routeJamb(THREE,mesh,f,{...route,...route.leafPocket,onLeaf:true},true);
  const lock=route?.nemef;
  if(!lock)return mesh;
  mesh.updateMatrix();
  let stock=CSG.fromMesh(mesh);
  const closingRight=route.side==="left";
  const z=(route.outside?-1:1)*(f.frameDepth/2-lock.axis);
  for(const [top,h,w,d] of [[lock.plateTop,lock.length,25,4],[lock.caseTop,lock.height,lock.width,lock.depth]]){
    const geo=new THREE.BoxGeometry(d+1,h,w);
    const block=new THREE.Mesh(geo,mesh.material);
    const x=53+(d-1)/2;
    block.position.set(closingRight?f.outerWidth-x:x,-(lock.top+top+h/2),z);
    block.updateMatrix();
    stock=stock.subtract(CSG.fromMesh(block));
    geo.dispose();
  }
  stock=throughHoles(THREE,mesh,f,route,faceHoles(THREE,mesh,f,route,stock,z));
  const result=CSG.toMesh(stock,mesh.matrix,mesh.material);
  result.userData={...mesh.userData,lock};
  result.castShadow=result.receiveShadow=true;
  return result;
}
