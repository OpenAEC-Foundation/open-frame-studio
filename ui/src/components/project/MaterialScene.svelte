<script>
 import {holesOf} from "../../lib/partPaths.js";
 import * as T from "three";
 import {OrbitControls} from "three/addons/controls/OrbitControls.js";
 import {RoomEnvironment} from "three/addons/environments/RoomEnvironment.js";
 import {onMount} from "svelte";
 import {ralToHex} from "../../lib/ral-colors.js";
 export let frame,parts,angle,hinge,wood,leafIndex=0,inward=false,explode=0,tilt=false;
 let host,scene,renderer,cam,controls,group,leaf,texture,warning="";
 function render(){if(renderer&&scene)renderer.render(scene,cam)}
 function clear(){
  group?.traverse(m=>{m.geometry?.dispose();m.material?.dispose()});
  if(group)scene.remove(group)
 }
 function build(data,f,right,natural,index,spread,tip){
  clear();group=new T.Group();scene.add(group);leaf=new T.Group();
  const w=f.outerWidth,h=f.outerHeight;
  group.position.set(-w/2,h/2,0);
  const pivot=data.filter(p=>["Sash","DoorLeaf"].includes(p.role))[index];
  let bounds;
  if(pivot){
   bounds=new T.Box2().setFromPoints(pivot.path.map(([x,y])=>new T.Vector2(x,y)));
   leaf.position.x=right?bounds.max.x:bounds.min.x;
   if(tip)leaf.position.y=-bounds.max.y;
   leaf.position.z=-pivot.offset-pivot.depth/2;
   group.add(leaf);
  }
  for(const [n,p] of data.entries()){
   if(p.pin){
    const {px,py,vertical,len,dia,d}=p.pin;
    const m=new T.Mesh(new T.CylinderGeometry(dia/2,dia/2,len*2,24),new T.MeshStandardMaterial({color:0xfd9e25}));
    m.position.set(px,-py,-d/2+spread*Math.max(w,h)*.6);if(!vertical)m.rotation.z=Math.PI/2;
    group.add(m);continue
   }
   if(p.post){
    const shape=new T.Shape(p.post.footprint.map(([x,y])=>new T.Vector2(x,y)));
    const geo=new T.ExtrudeGeometry(shape,{depth:p.post.length,bevelEnabled:false});
    const mesh=new T.Mesh(geo,new T.MeshStandardMaterial({color:0xb67139}));
    mesh.rotation.x=-Math.PI/2;mesh.position.y=-h;group.add(mesh);continue
   }
   const pts=path=>path.map(([x,y])=>new T.Vector2(x,-y));
   const shape=new T.Shape(pts(p.path));
   for(const h of holesOf(p))shape.holes.push(new T.Path(pts(h)));
   const geo=new T.ExtrudeGeometry(shape,{depth:p.depth,bevelEnabled:false});
   const glass=p.role==="Glazing";
   const mat=glass?new T.MeshPhysicalMaterial({color:0x9ac4d3,roughness:.08,transparent:true,opacity:.48,metalness:.18,clearcoat:1,depthWrite:false}):
     new T.MeshStandardMaterial({color:p.color??(natural?0xd4a374:ralToHex(f.colorOutside)||"#e7e2d6"),map:natural&&!p.color?texture:null,roughness:.48});
   const obj=new T.Mesh(geo,mat);obj.receiveShadow=!glass;obj.castShadow=!glass;obj.position.z=-p.offset-p.depth+spread*(n/Math.max(1,data.length-1)-.5)*Math.max(w,h)*1.25;
   if(p.bundle){
    obj.rotation.y=p.bundle.angle*Math.PI/180;
    const z=obj.position.z;
    obj.position.x=p.bundle.x+Math.sin(obj.rotation.y)*z;
    obj.position.z=-p.bundle.y+Math.cos(obj.rotation.y)*z;
    obj.position.y+=p.bundle.base;group.add(obj)
   }else if(p===pivot||bounds&&["Glazing","Panel","GlazingBar","Handle","Seal","Hardware"].includes(p.role)&&p.path.every(([x,y])=>bounds.containsPoint(new T.Vector2(x,y)))){
    obj.position.x-=leaf.position.x;obj.position.y-=leaf.position.y;obj.position.z-=leaf.position.z;leaf.add(obj)
   }else group.add(obj);
  }
  const size=Math.max(w,h);
  cam.position.set(size*.64,size*.28,size*1.9);controls.target.set(0,0,0);controls.update();render()
 }
 $: if(scene&&controls)build(parts,frame,hinge==="rechts",wood,leafIndex,explode,tilt);
 $: if(leaf){leaf.rotation.x=tilt?(inward?-1:1)*angle*Math.PI/180:0;leaf.rotation.y=tilt?0:(hinge==="rechts"?1:-1)*(inward?-1:1)*angle*Math.PI/180;render()}
 onMount(()=>{
  try{renderer=new T.WebGLRenderer({antialias:true,preserveDrawingBuffer:true})}catch{warning="WebGL is niet beschikbaar";return}
  host.append(renderer.domElement);scene=new T.Scene();renderer.toneMapping=T.ACESFilmicToneMapping;renderer.toneMappingExposure=.8;scene.environmentIntensity=.75;scene.background=new T.Color(0xe4e9ec);
  cam=new T.PerspectiveCamera(42,1,1,100000);controls=new OrbitControls(cam,renderer.domElement);controls.addEventListener("change",render);
  const pm=new T.PMREMGenerator(renderer),room=new RoomEnvironment(),env=pm.fromScene(room);
  renderer.shadowMap.enabled=true;renderer.shadowMap.type=T.PCFSoftShadowMap;
  const sun=new T.DirectionalLight(0xffefd5,1.3);
  sun.position.set(2600,4600,5500);sun.castShadow=true;
  Object.assign(sun.shadow.camera,{left:-3200,right:3200,top:3200,bottom:-3200,far:18000});
  sun.shadow.camera.updateProjectionMatrix();sun.shadow.mapSize.set(1024,1024);sun.shadow.normalBias=1;
  scene.add(sun);
  scene.environment=env.texture;room.dispose();pm.dispose();
  const c=document.createElement("canvas");c.width=512;c.height=512;const ctx=c.getContext("2d");
  ctx.fillStyle="#f5eee4";ctx.fillRect(0,0,512,512);
  for(let i=0;i<512;i++){ctx.strokeStyle="rgba(88,46,16,"+(.07+.07*Math.sin(i*3.1)) +")";ctx.beginPath();
   for(let j=0;j<=512;j+=4)ctx.lineTo(i+4*Math.sin(j*Math.PI/256+i*.08)+2*Math.sin(j*Math.PI/64),j);ctx.stroke()}
  texture=new T.CanvasTexture(c);texture.wrapS=texture.wrapT=T.RepeatWrapping;texture.repeat.set(.003,.001);texture.colorSpace=T.SRGBColorSpace;
  const observer=new ResizeObserver(()=>{const w=host.clientWidth,h=host.clientHeight;if(!w||!h)return;renderer.setSize(w,h);cam.aspect=w/h;cam.updateProjectionMatrix();render()});
  observer.observe(host);
  return ()=>{observer.disconnect();controls.dispose();clear();sun.shadow.dispose();texture.dispose();env.dispose();renderer.dispose()}
 });
</script>
<div bind:this={host}>{warning}</div>
<style>div{height:380px;width:100%;overflow:hidden;border-radius:6px}</style>