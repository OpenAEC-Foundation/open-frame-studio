<script>
 import {onMount} from "svelte";
 import * as T from "three";
 import {OrbitControls} from "three/addons/controls/OrbitControls.js";
 export let parts, highlighted=[], selectable=[], choose;
 let host,scene,cam,renderer,controls,meshes=[],context=true,solo=false,start;
 const body=new T.MeshLambertMaterial({color:0xb8c3d0,side:T.DoubleSide,transparent:true,opacity:.18,depthWrite:false});
 function palette(frame,sash,glass,edge){
  const solid=color=>new T.MeshLambertMaterial({color,side:T.DoubleSide});
  return {
   frame:solid(frame),sash:solid(sash),
   glass:new T.MeshPhongMaterial({color:glass,side:T.DoubleSide,transparent:true,opacity:.48,depthWrite:false,shininess:60}),
   edge:new T.LineBasicMaterial({color:edge})
  };
 }
 const normal=palette(0x62cad4,0xb0f2ef,0x498fae,0x21465a);
 const active=palette(0xff9f19,0xffd68c,0x638da5,0x693909);
 function draw(){if(renderer)renderer.render(scene,cam)}
 function colors(ids,show,only,allowed){
  const marks=new Set(ids),ok=new Set(allowed);
  for(const mesh of meshes){
   const data=mesh.userData;
   data.selected=marks.has(data.guid);
   data.pickable=data.selected||ok.has(data.guid);
   const style=data.selected?active:normal;
   mesh.material=data.pickable?style[data.role]:body;
   mesh.visible=data.selected||(!only&&(data.pickable||show));
   if(mesh.visible&&data.pickable&&data.role!=="glass"&&!data.edges){
    data.edges=new T.LineSegments(new T.EdgesGeometry(mesh.geometry,28),style.edge);
    mesh.add(data.edges);
   }
   if(data.edges){
    data.edges.visible=data.pickable;
    data.edges.material=style.edge;
   }
  }
  draw()
 }
 $: colors(highlighted,context,solo,selectable);
 function fit(selected=false){
  const box=new T.Box3();
  for(const mesh of meshes)if(!selected||mesh.userData.selected)box.expandByObject(mesh);
  if(box.isEmpty())return;
  const r=Math.max(.2,box.getSize(new T.Vector3()).length()/2);
  controls.target.copy(box.getCenter(new T.Vector3()));
  cam.position.copy(controls.target).addScaledVector(new T.Vector3(1,.76,1.4).normalize(),r*2.45/Math.min(cam.aspect,1));
  cam.near=Math.max(.001,r/2000);cam.far=Math.max(5000,r*100);cam.updateProjectionMatrix();controls.update();draw()
 }
 function click(e){
  if(!start||Math.hypot(start.x-e.clientX,start.y-e.clientY)>5)return;
  const b=host.getBoundingClientRect(),ray=new T.Raycaster();
  ray.setFromCamera({x:2*(e.clientX-b.left)/b.width-1,y:1-2*(e.clientY-b.top)/b.height},cam);
  const item=ray.intersectObjects(meshes.filter(m=>m.visible&&m.userData.pickable),false)[0];
  if(item)choose(item.object.userData.guid)
 }
 onMount(()=>{
  scene=new T.Scene();cam=new T.PerspectiveCamera(48,1,.01,5000);
  renderer=new T.WebGLRenderer({antialias:true});renderer.setClearColor(0x192331);renderer.setPixelRatio(Math.min(2,devicePixelRatio));host.append(renderer.domElement);
  controls=new OrbitControls(cam,renderer.domElement);controls.addEventListener("change",draw);
  scene.add(new T.HemisphereLight(0xffffff,0x8997a1,2.1));
  const sun=new T.DirectionalLight(0xfffaf3,1.6);sun.position.set(1,3,4);scene.add(sun);
  for(const p of parts){
   const g=new T.BufferGeometry();g.setAttribute("position",new T.BufferAttribute(p.xyz,3));g.setIndex(new T.BufferAttribute(p.idx,1));g.computeVertexNormals();
   const mesh=new T.Mesh(g,body);mesh.userData.guid=p.guid;mesh.userData.role=p.role||"frame";scene.add(mesh);meshes.push(mesh)
  }
  function resize(){const w=host.clientWidth,h=host.clientHeight;if(!w||!h)return;renderer.setSize(w,h,false);cam.aspect=w/h;cam.updateProjectionMatrix();draw()}
  const ro=new ResizeObserver(resize);ro.observe(host);resize();colors(highlighted,context,solo,selectable);fit();
  const el=renderer.domElement;el.style.cssText="width:100%;height:100%";el.onpointerdown=e=>start={x:e.clientX,y:e.clientY};el.onpointerup=click;
  return ()=>{ro.disconnect();controls.dispose();meshes.forEach(m=>{m.geometry.dispose();m.userData.edges?.geometry.dispose()});[body,...Object.values(active),...Object.values(normal)].forEach(m=>m.dispose());renderer.dispose();el.remove();renderer=null}
 })
</script>
<div class="model" bind:this={host}></div>
<div class="tools">
 <button onclick={()=>{solo=false;fit()}}>Gebouw</button>
 <button disabled={!highlighted.length} onclick={()=>fit(true)}>Zoom selectie</button>
 <label><input type="checkbox" bind:checked={context}/> Omgeving</label>
 <label><input type="checkbox" bind:checked={solo}/> Alleen selectie</label>
</div>
<style>.model{flex:1;overflow:hidden;min-height:260px;position:relative}.tools{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-top:8px}button{padding:5px 9px;border:1px solid #87909b;color:inherit;background:#253349;border-radius:4px}</style>