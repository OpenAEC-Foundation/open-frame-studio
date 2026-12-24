import { cutCaps, stockMesh } from "./dividerMesh.js";

// Frame coordinates are X from left outside, Y down, Z from centre toward inside.
// Three stores Y up. Use group-local planes so rotation and reflection commute.
export function sectionPlane(THREE,group,axis,at,reverse=false){
  group.updateWorldMatrix(true,false);
  const sign=(axis==="z"?1:-1)*(reverse?-1:1);
  const normal=new THREE.Vector3();
  normal[axis]=sign;
  return new THREE.Plane(normal,-sign*at+.01).applyMatrix4(group.matrixWorld);
}

export function sectionCapsAt(THREE,group,position,axis="y",highlight=false){
  const caps=new THREE.Group();
  const at=axis==="y"?-position:position;
  const order={x:[0,1,2],y:[1,0,2],z:[2,0,1]}[axis];
  const [a,b,c]=order;
  group.updateWorldMatrix?.(true,true);
  const inverse=group.matrixWorld?.clone().invert();
  const point=new THREE.Vector3();
  const palette=new Map();
  function cutMaterial(mesh){
    if(!highlight)return mesh.material;
    const role=mesh.userData.role||"";
    const color=mesh.userData.boltFit?(mesh.userData.boltFit.free?0x38738d:0xc43e22):mesh.userData.securityPin?0x38738d:/wall|masonry/.test(role)?0xc7bfb2:/glass|pane$/.test(role)?0x72bfd8:
      /seal|rubber|gasket|insulator/.test(role)?0x293342:/bead/.test(role)?0xb67430:0xe6a04b;
    if(!palette.has(color))palette.set(color,new THREE.MeshBasicMaterial({color,side:THREE.DoubleSide}));
    return palette.get(color);
  }
  function slice(mesh){
    if(!mesh.isMesh||mesh.userData.role==="section")return;
    const geometry=mesh.geometry,positions=geometry.getAttribute("position"),indices=geometry.index;
    if(!positions)return;
    if(!inverse)mesh.updateMatrix();
    const matrix=inverse?new THREE.Matrix4().multiplyMatrices(inverse,mesh.matrixWorld):mesh.matrix;
    if (!geometry.boundingBox) geometry.computeBoundingBox();
    const bounds=geometry.boundingBox.clone().applyMatrix4(matrix);
    if(at<=bounds.min[axis]||at>=bounds.max[axis])return;
    const m=matrix.elements;
    const coord=i=>m[a]*positions.getX(i)+m[a+4]*positions.getY(i)+m[a+8]*positions.getZ(i)+m[a+12];
    const project=i=>{
      point.fromBufferAttribute(positions,i).applyMatrix4(matrix);
      return [point.getComponent(a),point.getComponent(b),point.getComponent(c)];
    };
    const faces=[];
    for(let i=0;i<(indices?.count??positions.count);i+=3){
      const u=indices?indices.getX(i):i,v=indices?indices.getX(i+1):i+1,w=indices?indices.getX(i+2):i+2;
      const x=coord(u),y=coord(v),z=coord(w);
      if(Math.min(x,y,z)>at+1e-5||Math.max(x,y,z)<at-1e-5)continue;
      faces.push([project(u),project(v),project(w)]);
    }
    const cuts=cutCaps(faces,{nx:1,ny:0,c:at,t0:bounds.min.getComponent(b)-1,t1:bounds.max.getComponent(b)+1});
    for(const face of cuts)for(let i=0;i<face.length;i++){
      const p=face[i],local=[];
      local[a]=p[0];local[b]=p[1];local[c]=p[2];
      face[i]=[local[0],-local[1],local[2]];
    }
    const cap=stockMesh(THREE,cuts,cutMaterial(mesh),"section");
    if(cap)caps.add(cap);
  }
  if(inverse)group.traverseVisible(slice);
  else group.children.forEach(slice);
  caps.userData.fills=[...palette.values()];
  return caps;
}
