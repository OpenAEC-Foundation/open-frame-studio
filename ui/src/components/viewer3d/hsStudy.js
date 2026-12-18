import * as T from "three";
import {OrbitControls} from "three/addons/controls/OrbitControls.js";
import {Brush,Evaluator,SUBTRACTION} from "three-bvh-csg";

function slot(w,l,depth){
  const r=w/2,a=(l-w)/2, s=new T.Shape();
  s.moveTo(r,-a);s.lineTo(r,a);s.absarc(0,a,r,0,Math.PI);
  s.lineTo(-r,-a);s.absarc(0,-a,r,Math.PI,2*Math.PI);
  return new T.ExtrudeGeometry(s,{depth,bevelEnabled:false,curveSegments:24}).translate(0,0,-depth/2);
}
const box=(x,y,z)=>new T.BoxGeometry(x,y,z);
const round=(d,l)=>new T.CylinderGeometry(d/2,d/2,l,64).rotateX(Math.PI/2);
export function parts(h,view){
  const group=new T.Group();
  const ro=h.input.system==="ro",gu=h.input.system==="gu";
  const steel=0x7890a2, dark=0x233d51, gold=0xc58836,light=0xdce6ea;
  function put(g,c,x=0,y=0,z=0){
    const part=new T.Mesh(g,new T.MeshStandardMaterial({color:c,roughness:.48,metalness:.18}));
    part.position.set(x,y,z);group.add(part);return part;
  }
  const block=(w,l,d,c,x,y,z)=>put(box(w,l,d),c,x,y,z);
  if(view==="Wagens"){
    const fb=h.input.fb;
    // Drawing references are for visual review only. Never reuse them as drills.
    const spacing=gu?120:135;
    const front=gu?95:125,back=gu?55:48;
    const axes=h.tooling?.axes?.length===4?h.tooling.axes:[front,front+spacing,fb-back-spacing,fb-back];
    const centres=[(axes[0]+axes[1])/2,(axes[2]+axes[3])/2];
    block(fb,7,9,steel,fb/2,-25,0);
    block(fb,9,42,dark,fb/2,-33,0);
    block(centres[1]-centres[0],8,10,gold,(centres[0]+centres[1])/2,13,0);
    for(const [i,x] of centres.entries()){
      const pitch=axes[2*i+1]-axes[2*i];
      block(pitch+55,8,24,steel,x,25,0);
      block(74,7,28,light,x,32,0);
      for(const sign of [-1,1]){
        block(pitch+42,19,3,dark,x,6,sign*11);
        const u=x+sign*pitch/2;
        put(round(43,17),steel,u,0);
        put(round(30,18),light,u,0);
        put(round(11,28),gold,u,0);
        put(round(5,29),dark,u,0);
        put(round(6,27),steel,x+sign*24,9);
      }
      if(!i){
        block(axes[0],18,18,steel,axes[0]/2,9,0);
        block(12,104,22,dark,6,49,0);
        block(8,66,8,gold,15,68,0);
        put(round(10,26),light,7,12);
      }
    }
    if(h.tooling?.pockets?.length){
      for(const [u,l,w] of h.tooling.pockets)block(l,4,w,0x008893,u+l/2,47,0);
    }else if(h.mills){
      const [a,b]=h.mills;
      for(const [x,w] of [[a/2,a],[fb-60-b/2,b]])block(w,4,22,0x008893,x,47,0);
    }
    group.position.x=-fb/2;
  }else if(gu){
    // U-plate and relative pin stations. No guessed timber machining.
    const full=view==="Sluitpunten";
    const len=full?1650:362;
    const y=full?255:0;
    block(2,len,22,steel,-36.5,y,0);
    for(const z of [-10,10])block(20,len,2,light,-25.5,y,z);
    if(full)for(const dy of [-980,0,470]){
      put(round(14,32).rotateY(Math.PI/2),gold,-55,dy+y);
      put(round(22,5).rotateY(Math.PI/2),dark,-43,dy+y);
    }
    else{
      put(slot(30,220,16),steel,-.5,-5);
      put(round(25,23),dark);
      block(10,10,78,gold,0,0,14);
      for(const dy of [-40,40])put(round(10,19),dark,0,dy);
      put(round(20,19),gold,0,-69);
      block(12,18,19,gold,0,-81,0);
    }
  }else{
    const cabinet=view==="Kast";
    const ev=new Evaluator();ev.useGroups=false;ev.useCDTClipping=true;
    const x=ro?37.5:45.5;
    let blank=box(108,328,92).translate(54-x,0,0);
    function subtract(g){
      const next=ev.evaluate(new Brush(blank),new Brush(g),SUBTRACTION).geometry;
      blank.dispose();g.dispose();blank=next;
    }
    if(!ro||cabinet){
      const [w,l,d,cy]=h.pocket;
      if(ro)subtract(slot(w,l,d+2).rotateY(Math.PI/2).translate((d-2)/2-x,cy,0));
      else{
        const cx=d-100-x;
        const sweep=new T.Shape();
        sweep.moveTo(cx,cy-l/2-100);
        sweep.absarc(cx,cy-l/2,100,-Math.PI/2,0);
        sweep.lineTo(cx+100,cy+l/2);
        sweep.absarc(cx,cy+l/2,100,0,Math.PI/2);
        sweep.closePath();
        subtract(new T.ExtrudeGeometry(sweep,{depth:w,bevelEnabled:false,curveSegments:48}).translate(0,0,-w/2));
      }
    }
    if(!ro||!cabinet){
      for(const [dy,d] of h.holes)subtract(round(d,48).translate(0,dy,23));
      const [w,l,depth]=h.cup;
      subtract(slot(w,l,depth+1).translate(0,0,-46+(depth-1)/2));
    }
    put(blank,ro?0xe5ebef:0xddad72);
    if(view==="Bediening"){
      put(slot(31,204,8),dark,0,-31,51);
      block(10,10,67,gold,0,0,38);
      put(round(28,35),steel,0,0,71);
      put(slot(22,164,22),steel,0,-70,87);
      for(const y of [-40,40])put(round(9,9),light,0,y,52);
      put(slot(16,33,10),gold,0,-77,52);
    }
  }
  return group;
}

export function preview(canvas,h,view){
  const scene=new T.Scene(),group=parts(h,view);
  if(view!=="Wagens" && h.input.system!=="gu"){
    const mesh=group.children[0];
    // Outline the actual openings, avoiding triangulation seams in the CSG mesh.
    function rim(w,l,z,cy=0,side=false){
      const points=[];
      for(const sign of [1,-1])for(let i=0;i<=48;i++){
        const a=i*Math.PI/48;
        const u=sign*w/2*Math.cos(a),v=cy+sign*((l-w)/2+w/2*Math.sin(a));
        points.push(side?new T.Vector3(z,v,u):new T.Vector3(u,v,z));
      }
      mesh.add(new T.LineLoop(new T.BufferGeometry().setFromPoints(points),new T.LineBasicMaterial({color:0x435969})));
    }
    if(view==="Buitenkom")rim(h.cup[0],h.cup[1],-46.1);
    if(view==="Boringen")for(const [y,d] of h.holes)rim(d,d,46.1,y);
    if(view==="Kast" && h.mills)rim(h.pocket[0],h.pocket[1],-37.6,h.pocket[3],true);
  }
  scene.add(group,new T.HemisphereLight(0xffffff,0x8996a3,1.9));
  for(const z of [-1,1]){
    const light=new T.DirectionalLight(0xffffff,1.95);
    light.position.set(-2,3,4*z);scene.add(light);
  }
  const renderer=new T.WebGLRenderer({canvas,antialias:true});
  renderer.setClearColor(0xe9eff3);renderer.setPixelRatio(Math.min(window.devicePixelRatio,2));
  const camera=new T.OrthographicCamera(-1,1,1,-1,.1,15000);
  const wagon=view==="Wagens";
  camera.position.set(view==="Kast"?-380:wagon?90:-175,wagon?100:75,view==="Buitenkom"?-450:view==="Kast"?162:480).normalize().multiplyScalar(4500);
  const controls=new OrbitControls(camera,canvas);
  const draw=()=>renderer.render(scene,camera);
  controls.addEventListener("change",draw);
  const size=new T.Box3().setFromObject(group).getSize(new T.Vector3());
  const resize=new ResizeObserver(()=>{
    const w=canvas.clientWidth,l=canvas.clientHeight;if(!w||!l)return;
    const a=w/l,r=.59*Math.max(size.y,size.x/a);
    Object.assign(camera,{top:r,bottom:-r,left:-r*a,right:r*a});camera.updateProjectionMatrix();
    renderer.setSize(w,l,false);draw();
  });
  resize.observe(canvas);
  return ()=>{resize.disconnect();controls.dispose();group.traverse(m=>{m.geometry?.dispose();m.material?.dispose()});renderer.dispose()};
}

// Machine the actual members, using their own centres as CSG origins.
// Outside elevation X increases rightwards. Positive Z faces the room.
export function machineMember(mesh,h,isLock){
  const m=h.installed,side=m.left?1:-1;
  const ev=new Evaluator();ev.useGroups=false;ev.useCDTClipping=true;
  const ox=mesh.position.x,oy=mesh.position.y;
  const gy=-m.handle_y-oy,gx=m.handle_x-ox;
  const edge=gx-side*m.spindle;
  function cut(g){
    const blank=mesh.geometry;
    blank.clearGroups();
    mesh.geometry=ev.evaluate(new Brush(blank,mesh.material),new Brush(g,mesh.material),SUBTRACTION).geometry;
    blank.dispose();g.dispose();
  }
  if(isLock){
    mesh.userData.hsMember=m.member;
    if(h.pocket){
      const [w,l,d,dy]=h.pocket;
      if(h.input.system==="si"){
        const s=new T.Shape();
        s.moveTo(0,-l/2-100);
        s.absarc(0,-l/2,100,-Math.PI/2,0);
        s.lineTo(100,l/2);
        s.absarc(0,l/2,100,0,Math.PI/2);
        s.closePath();
        cut(new T.ExtrudeGeometry(s,{depth:w,bevelEnabled:false,curveSegments:48})
          .translate(0,0,-w/2).rotateY(side===1?0:Math.PI).translate(edge+side*(d-100),gy+dy,0));
      }else{
        const reach=d+(h.mills?h.input.groove:0);
        cut(slot(w,l,reach+1).rotateY(side*Math.PI/2).translate(edge+side*(reach-1)/2,gy+dy,0));
      }
    }
    if(h.cup){
      const [w,l,d]=h.cup;
      cut(slot(w,l,d+1).translate(gx,gy,-m.depth/2+(d-1)/2));
    }
    for(const [dy,d] of h.holes)cut(round(d,m.depth/2+1).translate(gx,gy+dy,m.depth/4+.5));
  }
  const roller=h.input.mount.roller_slot;
  const pockets=h.tooling?.pockets??(h.mills && roller?
    [[0,h.mills[0],...roller],[h.mills[0]+h.mills[2],h.mills[1],...roller]]:[]);
  if(!pockets.length)return;
  const bottom=-m.moving.y-m.moving.height-oy;
  mesh.geometry.computeBoundingBox();
  const bounds=mesh.geometry.boundingBox;
  for(const {points,depth} of h.tooling?.contours??[]){
    const outline=points.map(([x,z])=>new T.Vector2(edge+side*x,z));
    if(!outline.some(p=>p.x>=bounds.min.x&&p.x<=bounds.max.x))continue;
    cut(new T.ExtrudeGeometry(new T.Shape(outline),{depth:depth+1,bevelEnabled:false})
      .rotateX(Math.PI/2).translate(0,bottom+depth,0));
  }
  for(const [start,len,w,d] of pockets){
    const from=start===0?-w:start;
    const to=start+len+(Math.abs(start+len-m.moving.width)<1e-5?w:0);
    const u=edge+side*(from+to)/2;
    if(u+(to-from)/2<=bounds.min.x || u-(to-from)/2>=bounds.max.x)continue;
    cut(slot(w,to-from,d+1).rotateZ(-Math.PI/2).rotateX(-Math.PI/2)
      .translate(u,bottom+(d-1)/2,0));
  }
  for(const [station,z,dia,total] of h.tooling?.drills??[]){
    const u=edge+side*station;
    if(u<=bounds.min.x||u>=bounds.max.x)continue;
    cut(new T.CylinderGeometry(dia/2,dia/2,total+1,48).translate(u,bottom+(total-1)/2,z));
  }
}

export function fittedHandle(group,h,frameDepth){
  const m=h.installed;
  const alloy=new T.MeshStandardMaterial({color:0x395064,metalness:.4,roughness:.36});
  const put=(geometry,dy,dz)=>{
    const mesh=new T.Mesh(geometry,alloy);
    mesh.position.set(m.handle_x,-m.handle_y+dy,m.axis-frameDepth/2+m.depth/2+dz);
    mesh.userData={role:"hs-fitted-handle",member:m.member};
    group.add(mesh);
  };
  put(slot(30,204,8),-31,4);
  put(round(27,34),0,24);
  put(slot(22,164,22),-70,42);
  if(h.input.system==="gu")put(box(10,10,26),0,13);
  else put(box(10,10,m.depth/2+10),0,5-m.depth/4);
}
