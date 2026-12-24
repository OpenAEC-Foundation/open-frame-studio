<script>
  import {parts as studyParts} from "./hsStudy.js";
  import HsStudy from "./HsStudy.svelte";
  import { onMount, onDestroy, untrack } from "svelte";
  import { selectedCellIndex, updateCellType, currentKozijn, currentGeometry } from "../../stores/kozijn.js";
  import { currentVliesgevel, facadeSelection } from "../../stores/vliesgevel.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { drawing } from "../../lib/facade.js";
  import { buildFacadeGroup, facadeLayers, markCells } from "./facadeGroup.js";
  import { theme } from "../../stores/ui.js";
  import { buildFrameGroup } from "./frameGroup.js";
  import { inspectDts } from "./dts.js";
  import { applyExplode, assembledPoint } from "./explodeGroup.js";
  // A chosen vliesgevel comes before the kozijn, as in the editor. The tools below
  // only need its size and its cells.
  const facade=$derived($currentVliesgevel);
  const shown=$derived(facade?{id:facade.id,mark:facade.mark,facade,cells:facade.panels,
    frame:{outerWidth:facade.overallWidth,outerHeight:facade.overallHeight,frameDepth:facadeLayers(facade,$allProfiles).depth}}:$currentKozijn);
  const shownGeometry=$derived(facade?{cellRects:drawing(facade).cells.map(({x,y,width,height},cellIndex)=>({cellIndex,rect:{x,y,width,height}}))}:$currentGeometry);
  // Exploded view in percent. The other inspections move parts themselves and start from the assembled frame.
  let explode=$state(0);
  function setExplode(value){
    explode=Math.max(0,Math.min(100,Number(value)||0));
    if(!kozijnGroup)return;
    applyExplode(THREE,kozijnGroup,explode/100,shown,shownGeometry);
    if(sectionOn)showSection();else requestRender();
  }
  let picked3d=$state.raw(null),type3d=$state(""),dir3d=$state("inward"),error3d=$state("");
  function pickCell(e){
    picked3d=null;
    if(!kozijnGroup||!camera)return;
    const rect=canvas.getBoundingClientRect(),ray=new THREE.Raycaster();
    ray.setFromCamera({x:2*(e.clientX-rect.left)/rect.width-1,y:1-2*(e.clientY-rect.top)/rect.height},camera);
    const hit=ray.intersectObject(kozijnGroup,true).find(h=>h.object.isMesh&&h.object.visible&&!renderer.clippingPlanes?.some(p=>p.distanceToPoint(h.point)<0));
    if(!hit)return;
    const p=assembledPoint(kozijnGroup,hit.object,kozijnGroup.worldToLocal(hit.point.clone()));
    const cr=shownGeometry?.cellRects?.find(({rect:r})=>p.x>=r.x&&p.x<=r.x+r.width&&-p.y>=r.y&&-p.y<=r.y+r.height);
    const cell=shown?.cells?.[cr?.cellIndex];
    if(!cell)return;
    if(facade)return facadeSelection.set({cells:[{col:cell.col,row:cell.row}],line:null});
    selectedCellIndex.set(cr.cellIndex);
    picked3d={index:cr.cellIndex,frame:shown};
    type3d=["fixed_glass","turn_tilt","door","panel"].includes(cell.panelType)?cell.panelType:"";dir3d=cell.openingDirection==="outward"?"outward":"inward";error3d=""
  }
  async function apply3d(){
    if(picked3d?.frame!==shown)return;
    try{await updateCellType(picked3d.index,type3d,["fixed_glass","panel"].includes(type3d)?null:dir3d);picked3d=null}
    catch(e){error3d=String(e)}
  }
  let dtsOpen=$state(false);
  let inspection=$state("");
  let beforeCut;
  function showCut(mode){
    const m=shownGeometry?.hsStudy?.installed;
    if(!kozijnGroup || !m)return;
    if(mode&&explode)setExplode(0);
    if(dtsOpen)toggleDts();
    if(sectionOn)toggleSection();
    if(gridHelper)gridHelper.visible=!mode;
    let wheels=kozijnGroup.children.find(obj=>obj.userData.role==="hs-order-wheels");
    if(mode==="Loopwerk" && !wheels){
      wheels=studyParts(shownGeometry.hsStudy,"Wagens");
      wheels.userData.role="hs-order-wheels";
      wheels.scale.x=m.left?1:-1;
      wheels.position.set(m.moving.x+(m.left?0:m.moving.width),-m.moving.y-m.moving.height-135,m.axis-shown.frame.frameDepth/2);
      wheels.visible=false;
      kozijnGroup.add(wheels);
    }
    if(!inspection && mode)beforeCut={target,autoFit,distance,angles};
    activeSnap=null;
    inspection=mode;
    for(const obj of kozijnGroup.children){
      if(obj.userData.assemblyPosition){
        obj.position.copy(obj.userData.assemblyPosition);
        delete obj.userData.assemblyPosition;
      }
      if(mode==="Montage"&&obj.userData.role==="hs-sliding"){
        const r=m.moving;
        obj.userData.assemblyPosition=obj.position.clone();
        const delta=Math.min(170,m.stile*1.6);
        if(Math.abs(obj.position.x-r.x-r.width/2)>1)
          obj.position.x+=Math.sign(obj.position.x-r.x-r.width/2)*delta;
        else obj.position.y+=Math.sign(obj.position.y+r.y+r.height/2)*delta;
      }
      if(mode){
        if(!("beforeCut" in obj.userData))obj.userData.beforeCut=obj.visible;
        obj.visible=(obj===wheels && mode==="Loopwerk") || (obj.userData.role==="hs-sliding" && (mode==="Montage" || mode==="Onderregel" || mode==="Loopwerk" || !!obj.userData.hsMember));
      }else if("beforeCut" in obj.userData){
        obj.visible=obj.userData.beforeCut;
        delete obj.userData.beforeCut;
      }
    }
    if(!mode){
      if(beforeCut){({target,autoFit,distance}=beforeCut);setAngles(beforeCut.angles);beforeCut=null}
      return;
    }
    const {x,y,z}=kozijnGroup.position;
    if(mode==="Montage"){
      const r=m.moving;
      target=[x-r.x-r.width/2,y-r.y-r.height/2,z+m.axis-shown.frame.frameDepth/2];
      autoFit=false;
      distance=fitDistance(Math.hypot(r.width,r.height)*.62+180,aspect);
      setAngles(anglesForDirection([.48,.24,1]));
      return;
    }
    const low=mode==="Onderregel" || mode==="Loopwerk";
    const sign=m.left?1:-1;
    target=[x-(low?m.moving.x+m.moving.width/2:m.handle_x),y-(low?m.moving.y+m.moving.height:m.handle_y),z+m.axis-shown.frame.frameDepth/2];
    autoFit=false;
    distance=fitDistance(low?m.moving.width*.51:190,aspect);
    setAngles(anglesForDirection(mode==="Loopwerk"?[.12,-.36,1]:low?[.06,-1,.3]:[sign*(mode==="Kast"?1.5:.38),.14,mode==="Kom"?-1:1]));
  }
  let savedView;
  let detail=$state("Wagens");
  function inspectHautau(to){
    const d=shownGeometry?.dts;
    if(!d?.hardware||!kozijnGroup)return;
    const h=d.hardware,sign=d.slideLeft?1:-1;
    detail=to;
    const {x,y,z}=kozijnGroup.position;
    const lock=to==="Bediening"||to==="Frezingen"||to==="Kom";
    const water=to==="Afwatering";
    const focus=lock?h.handleX:water?(d.slideLeft?d.length-56.5-h.buildUp/2:56.5+h.buildUp/2):d.track.rollers[0];
    target=[x-focus,y-shown.frame.outerHeight+(lock?50+h.gh:water?-300:-67),z+(lock?40:water?-150:0)];
    distance=fitDistance(lock?204:water?Math.max(200,h.buildUp*.41):335,aspect);
    setAngles(anglesForDirection(lock?[sign*(to==="Frezingen"?1.2:.68),.22,to==="Kom"?-1:1]:water?[.18,.92,-1]:[sign*.82,.65,-1]));
    for(const obj of kozijnGroup.children){
      const role=obj.userData.role;
      if(role==="frame-member"||role==="dts-bolt")obj.visible=to!=="Frezingen";
      if(role==="dts-drain-sample")obj.visible=water;
      if(["dts-cup","dts-case","dts-drive","dts-bore","dts-handle","dts-lever","dts-spindle"].includes(role))
        obj.visible=to!=="Frezingen"&&to!=="Kom"&&role!=="dts-bore";
    }
    requestRender();
  }
  function toggleDts(){
    if(sectionOn) toggleSection();
    if(!kozijnGroup) return;
    if(explode)setExplode(0);
    dtsOpen=!dtsOpen;
    inspectDts(kozijnGroup,dtsOpen);
    if(gridHelper) gridHelper.visible=!dtsOpen;
    activeSnap=null;
    if(dtsOpen){
      savedView={target,autoFit,distance,angles};
      const {x,y,z}=kozijnGroup.position;
      const hs=shownGeometry.dts.track;
      const left=shownGeometry.dts.slideLeft;
      const focus=hs ? (left?hs.rollers[0]:hs.rollers[1]) : 90;
      target=[x+kozijnGroup.scale.x*focus,y-shown.frame.outerHeight-52,z];
      distance=fitDistance(hs?335:255,aspect);
      autoFit=false;
      setAngles(anglesForDirection(hs?[left?0.82:-0.82,0.65,-1]:[-0.95,0.55,-1]));
      if(shownGeometry.dts.hardware)inspectHautau("Wagens");
    }else{
      ({target,autoFit,distance}=savedView);
      setAngles(savedView.angles);
    }
  }
  import { inspectTimberJoints } from "./tenonMesh.js";
  import { sectionCapsAt, sectionPlane } from "./systemSection.js";
  import ViewCube from "./ViewCube.svelte";
  import { VIEW_FOV, HOME_DIRECTION, anglesForDirection, orbitOrientation, dragOrbit, snapOrbit, fitDistance, applyViewerCamera } from "./viewerCamera.js";
  import { _ } from "svelte-i18n";

  let { visible = true } = $props();

  let container = $state(null);
  let canvas = $state(null);
  let THREE = $state(null);
  let loading = $state(true);
  let loadError = $state(false);
  let inspecting = $state(false);
  let sectionOn = $state(false);
  let highlightStock = $state(false);
  let sectionCaps;
  let hasJoints = $derived(shownGeometry?.archJoints?.some(joint => joint.tenon)
    || shownGeometry?.curvedDividerTimber?.some(p => p.start?.tenon || p.end?.tenon));

  function toggleJoinery() {
    if(sectionOn) toggleSection();
    if(explode)setExplode(0);
    inspecting = !inspecting;
    if (kozijnGroup) inspectTimberJoints(kozijnGroup, inspecting, shown?.frame?.frameDepth || 114);
    requestRender();
  }

  let axis=$state("y"), cutMM=$state(0), reverse=$state(false);
  const extent=$derived(shown?.frame[{x:"outerWidth",y:"outerHeight",z:"frameDepth"}[axis]] || 1);
  import {sliceModel,printBook} from "../../lib/detailBook.js";
  import {faces,edges,boxPlanes,projectBox,moveFace,faceOffset,frameBounds,spans} from "./sectionBox.js";
  let bounds=$state.raw(null), overlay=$state.raw(null), grips=$state(true),dragBox=$state.raw(null);
  let reference=$derived(shown?frameBounds(shown.frame):null);
  function resetBox(all=false){
    if(all){
      const b=new THREE.Box3();
      kozijnGroup.updateWorldMatrix(true,true);
      const inv=kozijnGroup.matrixWorld.clone().invert();
      kozijnGroup.traverseVisible(o=>{
        if(!o.isMesh||o.parent===sectionCaps)return;
        if(!o.geometry.boundingBox)o.geometry.computeBoundingBox();
        b.union(o.geometry.boundingBox.clone().applyMatrix4(inv.clone().multiply(o.matrixWorld)));
      });
      if(!b.isEmpty())bounds=["x","y","z"].flatMap(k=>[Math.floor(b.min[k])-2,Math.ceil(b.max[k])+2]);
    }else bounds=[...reference];
    grips=true;
    clipBox();
  }
  function clipBox(){
    if(!renderer||!kozijnGroup)return;
    const planes=renderer.clippingPlanes.slice(0,sectionOn?1:0);
    renderer.clippingPlanes=boxOn&&bounds?[...planes,...boxPlanes(THREE,kozijnGroup,bounds)]:planes;
    requestRender();
  }
  function toggleBox(){
    boxOn=!boxOn;grips=true;dragBox=null;
    if(boxOn&&!bounds)resetBox(true);
    else clipBox();
  }
  function startGrip(e,i){
    if(dragBox||pointer||e.button!==0)return;
    activeSnap=null;
    dragBox={i,id:e.pointerId,x:e.clientX,y:e.clientY,view:overlay,initial:bounds,whole:e.shiftKey};
    e.currentTarget.setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function moveGrip(e){
    const g=dragBox;
    if(!g||e.pointerId!==g.id)return;
    const dx=e.clientX-g.x,dy=e.clientY-g.y;
    const unit=e.ctrlKey?10:1;
    const round=n=>Math.round(n/unit)*unit;
    if(g.i===6){
      const shift=g.view.free(dx,dy).map(round);
      bounds=g.initial.map((v,i)=>v+shift[i>>1]);
    }else bounds=moveFace(g.initial,g.i,round(g.view.handles[g.i].delta(dx,dy)),g.whole);
    clipBox();
  }
  function endGrip(e){
    if(e.pointerId!==dragBox?.id)return;
    if(e.type==="pointercancel")bounds=dragBox.initial;
    dragBox=null;clipBox();
  }
  function setOffset(i,value){
    if(!Number.isFinite(value))return;
    bounds=moveFace(bounds,i,(value-faceOffset(bounds,reference,i))*(i%2?-1:1));
    clipBox();
  }
  let boxOn=$state(false),hide=$state([]),pages=$state([]),title=$state(""),angle=$state(0),originY=$state(0),failure=$state("");
  const suppressed=new WeakSet();
  function addSheet(){
    try{
      // The sheet shows the assembled frame.
      if(explode)applyExplode(THREE,kozijnGroup,0);
      sectionCaps.visible=false;
      const pos=axis==="y"?extent-cutMM:axis==="x"?cutMM:cutMM-extent/2;
      const name=[shown.mark,title,axis.toUpperCase()+" "+cutMM+" mm",axis==="x"?angle+"° · Y "+originY:""].join(" ");
      pages.push({name,...sliceModel(THREE,kozijnGroup,axis,pos,axis==="x"?angle:0,originY)});
      failure="";
    }catch(e){failure=String(e)}finally{
      if(explode)applyExplode(THREE,kozijnGroup,explode/100,shown,shownGeometry);
      if(sectionCaps)sectionCaps.visible=true;
    }
  }
  function showSection(){
    if(!renderer||!kozijnGroup)return;
    kozijnGroup.traverse(o=>{
      if(suppressed.has(o)){o.visible=true;suppressed.delete(o)}
      if(o.visible&&hide.includes(o.userData.role)){suppressed.add(o);o.visible=false}
    });
    renderer.clippingPlanes=[];
    if(gridHelper)gridHelper.visible=!sectionOn;
    if(sectionCaps){
      sectionCaps.removeFromParent();
      for(const fill of sectionCaps.userData.fills) fill.dispose();
      for(const mesh of sectionCaps.children)mesh.geometry.dispose();
      sectionCaps=null;
    }
    if(sectionOn && kozijnGroup){
      cutMM=Math.max(.1,Math.min(extent-.1,cutMM));
      const position=axis==="y"?extent-cutMM:axis==="x"?cutMM:cutMM-extent/2;
      sectionCaps=sectionCapsAt(THREE,kozijnGroup,position,axis,true);
      kozijnGroup.add(sectionCaps);
      renderer.clippingPlanes=[sectionPlane(THREE,kozijnGroup,axis,axis==="y"?-position:position,axis==="y"?!reverse:reverse)];
    }
    clipBox();
  }
  function toggleSection(){
    sectionOn=!sectionOn;
    if(sectionOn){cutMM=extent/2;reverse=false;}
    showSection();
  }
  function faceSection(){
    if(!orthographic)toggleProjection();
    const d=reverse?-1:1;
    // Plan cuts match the drawing: outside at the top and project left on the left.
    selectView(axis==="z"?[0,0,-d]:axis==="x"?[-d,0,0]:[0,-d,-d*1e-12]);
  }

  // Three.js objects
  let renderer, scene, camera, perspectiveCamera, orthoCamera;
  let gridHelper, gridSize = 1;
  let dirLight;
  let animationId;
  let kozijnGroup = null;

  let angles = anglesForDirection(HOME_DIRECTION);
  let orientation = $state.raw(orbitOrientation(angles));
  let orthographic = $state(false);
  let activeSnap, pointer;
  let distance = 2500, aspect = 1, boundRadius = 1000;
  let target = [0, 0, 0];
  let homeTarget=[0,0,0];
  let framedId, autoFit = true;

  async function loadThreeJS() {
    try {
      const timeout = new Promise((_, reject) =>
        setTimeout(() => reject(new Error("Three.js load timeout (10s)")), 10000)
      );
      THREE = await Promise.race([import("three"), timeout]);
      loading = false;
      return true;
    } catch (e) {
      console.error("Failed to load Three.js:", e);
      loadError = true;
      loading = false;
      return false;
    }
  }

  function initScene() {
    if (!THREE || !canvas || !container) return;

    // WebGL context options are fixed on the first call to getContext.
    // Let Three request the antialiased context and report initialization errors.
    renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: true,
      alpha: false,
    });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.0;

    // Scene
    scene = new THREE.Scene();
    if (typeof window !== "undefined") window.__OFS_SCENE__ = scene;

    // Camera
    perspectiveCamera = new THREE.PerspectiveCamera(VIEW_FOV);
    orthoCamera = new THREE.OrthographicCamera();
    camera = perspectiveCamera;
    updateCamera();

    // Lighting
    const ambient = new THREE.AmbientLight(0xffffff, 1.3);
    scene.add(ambient);

    // The sun goes round with the camera (lightFromView), so the side that
    // is looked at, outside or inside, is never the one in the shade.
    dirLight = new THREE.DirectionalLight(0xffffff, 2.4);
    dirLight.castShadow = true;
    dirLight.shadow.mapSize.width = 1024;
    dirLight.shadow.mapSize.height = 1024;
    scene.add(dirLight);

    const fillLight = new THREE.DirectionalLight(0x8899bb, 0.3);
    fillLight.position.set(-1000, 500, -500);
    scene.add(fillLight);

    // Hemisphere light for sky/ground ambient
    const hemiLight = new THREE.HemisphereLight(0x87ceeb, 0x362e1c, 0.3);
    scene.add(hemiLight);

    applyViewportColors();

    // Initial sizing
    handleResize();

    renderer.domElement.addEventListener('webglcontextrestored', requestRender);
  }

  function applyViewportColors() {
    const styles = getComputedStyle(container);
    const color = name => styles.getPropertyValue(name).trim();
    renderer.setClearColor(color("--editor-bg"), 1);
    if (gridHelper) {
      scene.remove(gridHelper);
      gridHelper.dispose();
    }
    gridHelper = new THREE.GridHelper(4000, 40, color("--border-color"), color("--editor-grid"));
    gridHelper.material.toneMapped = false;
    gridHelper.scale.setScalar(gridSize);
    gridHelper.position.y = -0.5;
    gridHelper.visible=!sectionOn&&!inspection&&!dtsOpen;
    scene.add(gridHelper);
    requestRender();
  }

  function lightFromView() {
    const { x, z } = camera.position, r = Math.hypot(x - target[0], z - target[2]) || 1;
    const [u, v] = [(x - target[0]) / r, (z - target[2]) / r];
    dirLight.position.set(1800 * u + 900 * v, 2000, 1800 * v - 900 * u);
  }

  function requestRender() {
    if (renderer && !animationId) animationId = requestAnimationFrame(renderFrame);
  }

  function renderFrame(now) {
    animationId = null;
    if (activeSnap) {
      const progress = (now - activeSnap.start) / 240;
      setAngles(snapOrbit(activeSnap.from, activeSnap.to, progress), false);
      if (progress >= 1) activeSnap = null;
    }
    lightFromView();
    renderer.render(scene, camera);
    overlay=boxOn&&bounds&&grips&&kozijnGroup?projectBox(THREE,kozijnGroup,camera,bounds,canvas.clientWidth,canvas.clientHeight):null;
    if (activeSnap) requestRender();
  }

  function updateCamera(redraw = true) {
    if (!camera) return;
    applyViewerCamera(camera, orientation, target, distance, aspect, boundRadius);
    if (redraw) requestRender();
  }

  function setAngles(next, redraw = true) {
    angles = next;
    orientation = orbitOrientation(next);
    updateCamera(redraw);
  }

  function selectView(direction) {
    const to = anglesForDirection(direction);
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      activeSnap = null;
      setAngles(to);
    } else {
      activeSnap = { from: angles, to, start: performance.now() };
      requestRender();
    }
  }

  function homeView() {
    if(sectionOn) toggleSection();
    if(inspecting)toggleJoinery();
    if(inspection)showCut('');
    if(dtsOpen) toggleDts();
    autoFit = true;
    distance = fitDistance(boundRadius, aspect);
    updateCamera();
    target = [...homeTarget];
    updateCamera();
    selectView(HOME_DIRECTION);
  }

  function toggleProjection() {
    orthographic = !orthographic;
    camera = orthographic ? orthoCamera : perspectiveCamera;
    updateCamera();
  }

  function handleResize() {
    if (!container || !renderer || !camera) return;
    const w = container.clientWidth;
    const h = container.clientHeight;
    if (w === 0 || h === 0) return;
    renderer.setSize(w, h);
    aspect = w / h;
    if (autoFit) distance = fitDistance(boundRadius, aspect);
    updateCamera();
  }

  function orbitBy(dx, dy) {
    activeSnap = null;
    setAngles(dragOrbit(angles, dx, dy));
  }

  function onPointerDown(e) {
    if ((e.button !== 0 && e.button !== 1) || pointer || dragBox) return;
    activeSnap = null;
    pointer = { pan:e.shiftKey||e.button===1, id: e.pointerId, x: e.clientX, y: e.clientY };
    canvas.setPointerCapture(e.pointerId);
    e.preventDefault();
  }

  function onPointerMove(e) {
    if (e.pointerId !== pointer?.id) return;
    const dx=e.clientX-pointer.x, dy=e.clientY-pointer.y;
    if(pointer.pan){
      const scale=2*distance*Math.tan(VIEW_FOV*Math.PI/360)/canvas.clientHeight;
      movePivot(-dx*scale,dy*scale);
      updateCamera();
    }else orbitBy(dx,dy);
    pointer.x = e.clientX;
    pointer.y = e.clientY;
  }

  function onPointerEnd(e) {
    if (e.pointerId === pointer?.id) pointer = null;
  }

  function movePivot(x,y){
    const shift=new THREE.Vector3(x,y,0).applyQuaternion(camera.quaternion);
    target=[target[0]+shift.x,target[1]+shift.y,target[2]+shift.z];
  }

  function onWheel(e) {
    e.preventDefault();
    if (!e.deltaY||dragBox) return;
    autoFit = false;
    const before=distance;
    const fitted = fitDistance(boundRadius, aspect);
    distance = Math.max(fitted / 100, Math.min(fitted * 15, distance * 1.1 ** Math.sign(e.deltaY)));
    if(sectionOn && orthographic){
      const rect=canvas.getBoundingClientRect();
      const scale=2*(before-distance)*Math.tan(VIEW_FOV*Math.PI/360)/rect.height;
      movePivot((e.clientX-rect.left-rect.width/2)*scale,(rect.top+rect.height/2-e.clientY)*scale);
    }
    updateCamera();
  }

  // --- 3D Kozijn Builder ---

  function clearFrame() {
    if (kozijnGroup) {
      scene.remove(kozijnGroup);
      kozijnGroup.traverse((child) => {
        if (child.geometry) child.geometry.dispose();
        if (child.material) {
          if (Array.isArray(child.material)) {
            child.material.forEach((m) => m.dispose());
          } else {
            child.material.dispose();
          }
        }
      });
      kozijnGroup = null;
    }
    sectionCaps = null;
    renderer.clippingPlanes = [];
  }

  function build3DKozijn(scene, kozijn, geometry, profiles, contrast=highlightStock) {
    clearFrame();
    if (!kozijn || !geometry) {
      framedId = null;
      activeSnap = null;
      requestRender();
      return;
    }

    if(untrack(()=>inspection)){inspection='';beforeCut=null;autoFit=true;if(gridHelper)gridHelper.visible=true;}
    if(untrack(()=>dtsOpen)){
      dtsOpen=false;
      autoFit=true;
      if(gridHelper) gridHelper.visible=true;
    }
    kozijnGroup = kozijn.facade ? buildFacadeGroup(THREE, kozijn.facade, profiles) : buildFrameGroup(THREE, kozijn, geometry, profiles, contrast);

    // All orders define X from the left as seen from outside (-Z).
    kozijnGroup.scale.x=-1;
    // Center the model
    const bbox = new THREE.Box3().setFromObject(kozijnGroup);
    const center = bbox.getCenter(new THREE.Vector3());
    kozijnGroup.position.sub(center);

    // Shift up so the bottom sits near the grid
    const size = bbox.getSize(new THREE.Vector3());
    kozijnGroup.position.y += size.y / 2;

    scene.add(kozijnGroup);

    if (kozijn.facade) markCells(THREE, kozijnGroup, kozijn.facade, untrack(() => $facadeSelection.cells));
    gridSize = Math.max(1, Math.ceil(Math.max(size.x, size.z) / 3500));
    gridHelper?.scale.setScalar(gridSize);

    if (untrack(() => inspecting)) inspectTimberJoints(kozijnGroup, true, kozijn?.frame?.frameDepth || 114);
    // After centring, so the slider never shifts the frame or the camera fit.
    else if (untrack(() => explode)) applyExplode(THREE, kozijnGroup, untrack(() => explode) / 100, kozijn, geometry);

    if (kozijn.id !== framedId) {
      activeSnap=null;
      setAngles(anglesForDirection(HOME_DIRECTION),false);
      sectionOn=false;
      bounds=null;boxOn=false;dragBox=null;
      framedId = kozijn.id;
      autoFit = true;
    }
    untrack(showSection);
    boundRadius = Math.max(1, size.length() / 2);
    if (autoFit) distance = fitDistance(boundRadius, aspect);
    homeTarget = [0, size.y / 2, 0];
    target = [...homeTarget];
    updateCamera();
  }

  // --- Debug hook (numerieke verificatie 2D↔3D) ---
  // window.__OFS_3D_SUMMARY__() geeft per mesh {role, bbox} in mm-model-
  // coördinaten (2D x; y omhoog vanaf de bovenrand, dus 0..-hoogte; z diepte,
  // -=buiten). Leeft op de actuele kozijnGroup en is dus na elke rebuild vers.
  function sceneSummary() {
    const meshes = [];
    if (kozijnGroup && THREE) {
      kozijnGroup.updateMatrixWorld(true);
      const gp = kozijnGroup.position;
      const box = new THREE.Box3();
      kozijnGroup.traverse((child) => {
        if (!child.isMesh) return;
        box.setFromObject(child);
        if (box.isEmpty()) return;
        const r1 = (v) => Math.round(v * 10) / 10;
        meshes.push({
          role: child.userData?.role || "unknown",
          ...(child.userData.timber ? { timber: child.userData.timber } : {}),
          ...(child.userData.divider ? { divider: child.userData.divider } : {}),
          ...(child.userData.joinery ? { joinery: child.userData.joinery } : {}),
          ...(child.userData.leaf ? { leaf: child.userData.leaf } : {}),
          ...(child.userData.systemSeal ? { systemSeal: child.userData.systemSeal } : {}),
          ...(child.userData.hardware ? { hardware: child.userData.hardware } : {}),
          bbox: {
            x: r1(gp.x - box.max.x),
            y: r1(box.min.y - gp.y),
            z: r1(box.min.z - gp.z),
            w: r1(box.max.x - box.min.x),
            h: r1(box.max.y - box.min.y),
            d: r1(box.max.z - box.min.z),
          },
        });
      });
    }
    return { meshes, camera: camera && { position: camera.position.toArray(), up: camera.up.toArray(),
      target: [...target], distance, projection: camera.isOrthographicCamera ? 'orthographic' : 'perspective' } };
  }

  // --- Reactive rebuild ---
  // Rebuild on store changes, including when a custom contour is edited in place
  // without adding vertices or changing its id.
  $effect(() => {
    const k = shown, g = shownGeometry, profiles = $allProfiles;
    // Also rebuild the inspection colours without writing them to the project.
    const contrast = highlightStock;
    if (renderer) untrack(() => build3DKozijn(scene, k, g, profiles || [], contrast));
  });

  $effect(() => {
    const { cells } = $facadeSelection;
    if (renderer && kozijnGroup && untrack(() => facade)) {
      markCells(THREE, kozijnGroup, untrack(() => facade), cells);
      untrack(() => applyExplode(THREE, kozijnGroup, explode / 100, shown, shownGeometry));
      requestRender();
    }
  });

  $effect(() => {
    // The store change schedules this effect after the CSS theme is applied.
    $theme;
    if (renderer && scene && container) untrack(applyViewportColors);
  });

  // --- Lifecycle ---

  let resizeObserver;

  let threeLoaded = $state(false);

  onMount(async () => {
    if (typeof window !== "undefined") window.__OFS_3D_SUMMARY__ = sceneSummary;
    threeLoaded = await loadThreeJS();
  });

  // Initialize scene when visible becomes true AND Three.js is loaded
  $effect(() => {
    if (visible && threeLoaded && container && canvas && !renderer) {
      try {
        untrack(initScene);
        if (!renderer) return;
        if (shown && shownGeometry) {
          untrack(() => build3DKozijn(scene, shown, shownGeometry, $allProfiles || []));
        }
        resizeObserver = new ResizeObserver(() => handleResize());
        resizeObserver.observe(container);
      } catch (e) {
        console.error("3D scene init failed:", e);
        loadError = true;
      }
    }
  });

  onDestroy(() => {
    if (typeof window !== "undefined") {
      if (window.__OFS_3D_SUMMARY__ === sceneSummary) delete window.__OFS_3D_SUMMARY__;
      if (window.__OFS_SCENE__ === scene) delete window.__OFS_SCENE__;
    }
    if (animationId) cancelAnimationFrame(animationId);
    if (resizeObserver) resizeObserver.disconnect();
    gridHelper?.dispose();
    if (renderer) {
      renderer.domElement.removeEventListener('webglcontextrestored', requestRender);
      clearFrame();
      renderer.dispose();
      renderer = null;
    }
    scene = null;
    camera = null;
  });
</script>

{#if visible}
  <div
    class="viewer3d-container"
    bind:this={container}
    role="region"
    aria-label={$_("viewer3d.preview")}
  >
    {#if loading}
      <div class="overlay">
        <div class="spinner"></div>
        <p>{$_('viewer3d.loading')}</p>
      </div>
    {:else if loadError}
      <div class="overlay">
        <p class="error">{$_('viewer3d.loadError')}</p>
      </div>
    {:else if !shown}
      <div class="overlay">
        <p class="placeholder">{$_('viewer3d.selectKozijn')}</p>
      </div>
    {/if}

    {#if picked3d && picked3d.frame===shown}
      <div style="position:absolute;top:52px;left:12px;z-index:8;background:var(--bg-surface);padding:10px">
       Vak {picked3d.index+1}
       <select aria-label="Vaktype in 3D" bind:value={type3d}><option value="">Kies nieuw type</option>{#each [["fixed_glass","Vast glas"],["turn_tilt","Draaikiep"],["door","Deur"],["panel","Paneel"]] as opt}<option value={opt[0]}>{opt[1]}</option>{/each}</select>
       <select bind:value={dir3d}><option value="inward">Naar binnen</option><option value="outward">Naar buiten</option></select>
       <button onclick={apply3d} disabled={!type3d}>Vak wijzigen</button><button onclick={()=>picked3d=null}>Sluiten</button>{error3d}
      </div>
    {/if}
    <canvas title="Dubbelklik op een vak om het te wijzigen" ondblclick={pickCell} bind:this={canvas} onpointerdown={onPointerDown} onpointermove={onPointerMove}
      onpointerup={onPointerEnd} onlostpointercapture={onPointerEnd} onpointercancel={onPointerEnd} onwheel={onWheel}></canvas>
    {#if !loading && !loadError && shown}
      {#if boxOn&&overlay&&grips&&!inspection&&!inspecting&&!dtsOpen}
        <div class="section-cage">
          <svg width="100%" height="100%" aria-hidden="true">
            {#each edges as [a,b]}
              <line x1={overlay.corners[a][0]} y1={overlay.corners[a][1]} x2={overlay.corners[b][0]} y2={overlay.corners[b][1]}/>
            {/each}
            {#each overlay.handles as h}
              <line stroke-dasharray="3 2" x1={h.anchor[0]} y1={h.anchor[1]} x2={h.at[0]} y2={h.at[1]}/>
            {/each}
          </svg>
          {#each [...overlay.handles,{at:overlay.grip,label:"Hele box",angle:0}] as h,i}
            <button class="grip" class:center={i===6} class:active={dragBox?.i===i}
              style:left={h.at[0]+"px"} style:top={h.at[1]+"px"}
              title={h.label+" · slepen"} aria-label={"Sectionbox "+h.label}
              onpointerdown={e=>startGrip(e,i)} onpointermove={moveGrip} onwheel={onWheel}
              onpointercancel={endGrip} onpointerup={endGrip} onlostpointercapture={endGrip}
              onkeydown={e=>{if(i<6&&["ArrowRight","ArrowUp","ArrowLeft","ArrowDown"].includes(e.key)){e.preventDefault();bounds=moveFace(bounds,i,(["ArrowUp","ArrowRight"].includes(e.key)?1:-1)*(e.ctrlKey?10:1),e.shiftKey);clipBox()}}}>
              <span style:transform={"rotate("+h.angle+"deg)"}>{i===6?"✥":"➜"}</span>
            </button>
          {/each}
          <div class="measure">{spans(bounds).map(v=>+v.toFixed(1)).join(" × ")} mm
          {#if dragBox} · {dragBox.i===6||dragBox.whole?"Hele box":faces[dragBox.i]+" "+(+faceOffset(bounds,reference,dragBox.i).toFixed(1))+" mm"}
          {:else}<br/>Pijl · vlak &nbsp; ✥ · verplaatsen &nbsp; Shift + pijl · hele box langs as{/if}</div>
        </div>
      {/if}
      <ViewCube interior={!!shown?.interior} {orientation} {orthographic} onselect={selectView} onorbit={orbitBy} onhome={homeView} ontoggleprojection={toggleProjection} />
    {/if}
    {#if shownGeometry?.hsStudy?.installed && !dtsOpen && !loading && !loadError}
      <div class="hs-detail cuts">
        <button aria-pressed={inspection==="Montage"} onclick={()=>showCut("Montage")}>Onderdelen uiteen</button>
        <button aria-pressed={inspection==="Loopwerk"} onclick={()=>showCut("Loopwerk")}>Loopwerk · schematisch</button>
        {#each (shownGeometry.hsStudy.input.system==="gu"?[...(shownGeometry.hsStudy.pocket?["Kast"]:["Sluitstijl"]),...(shownGeometry.hsStudy.tooling?.pockets.length?["Onderregel"]:[])]:["Boringen","Kast","Kom",...(shownGeometry.hsStudy.tooling?.pockets.length?["Onderregel"]:[])]) as mode}
          <button aria-pressed={inspection===mode} onclick={()=>showCut(mode)}>{mode}</button>
        {/each}
        {#if inspection}<button onclick={()=>showCut("")}>Hele pui</button>{/if}
      </div>
    {/if}
    {#if !inspection && shownGeometry?.dts?.blocks?.length && !loading && !loadError}
      <button class="joint-view" aria-pressed={dtsOpen} onmousedown={(e)=>e.stopPropagation()} onclick={toggleDts}>
        {#if dtsOpen}
          {#if shownGeometry.dts.hardware}
            Sluiten · {shownGeometry.dts.track.direction} · {detail==="Afwatering"?"500300 · los proefstuk":"beslagcontrole"}
          {:else if shownGeometry.dts.track}
            Sluiten · {shownGeometry.dts.track.direction} · loopwagens indicatief · cyaan = afschot
          {:else}
          Sluiten · goud = bevestiging · oranje = plug · blauw = {shownGeometry.dts.supplier==="BUVA IsoStone"?"spouwlat":"anker"}
          · cyaan = {shownGeometry.dts.drain?"afvoer":"afschot"}
          {#if shownGeometry.dts.isostone} · rood = controlepunt{/if}
          {/if}
        {:else}
          {shownGeometry.dts.supplier} · montage uit elkaar
        {/if}
      </button>
    {/if}
    {#if dtsOpen && shownGeometry?.dts?.hardware}
      <div class="hs-detail">
        {#each ["Wagens","Bediening","Frezingen","Kom","Afwatering"] as tab}
          <button aria-pressed={detail===tab} onclick={()=>inspectHautau(tab)}>{tab}</button>
        {/each}
      </div>
    {/if}
    {#if !loading && !loadError && shown && (shownGeometry?.hsStudy || shownGeometry?.dts?.track || shown.cells?.some(c=>c.panelType==="lift_slide" || c.vulling?.doorKind==="hefschuif" || c.vulling?.openType==="hefschuif"))}
      {#key shown.id}
        <HsStudy kozijn={shown} study={shownGeometry?.hsStudy}/>
      {/key}
    {/if}
    {#if hasJoints && !loading && !loadError}
      <button class="joint-view" aria-pressed={inspecting} onmousedown={(e) => e.stopPropagation()} onclick={toggleJoinery}>
        {$_("viewer3d.inspectTenons")}
      </button>
    {/if}
    {#if !inspection && !inspecting && !dtsOpen && !loading && !loadError}
      <div class="section-tools" onmousedown={e=>e.stopPropagation()} onwheel={e=>e.stopPropagation()}>
        {#if !facade}<button aria-pressed={highlightStock} onclick={()=>highlightStock=!highlightStock}>{highlightStock?"Projectkleuren":"Raam- en deurhout uitlichten"}</button>{/if}
        <label class="explode" title={$_("viewer3d.explodeHint")}>{$_("viewer3d.explode")}
          <input type="range" min="0" max="100" step="1" aria-label={$_("viewer3d.explodeHint")} value={explode} oninput={e=>setExplode(e.currentTarget.valueAsNumber)}/>
          <span>{explode} %</span>
          {#if explode}<button onclick={()=>setExplode(0)}>{$_("viewer3d.explodeReset")}</button>{/if}
        </label>
        <button aria-pressed={boxOn} onclick={toggleBox}>Sectionbox</button>
        {#if boxOn&&bounds}
          <button onclick={()=>{grips=!grips;requestRender()}}>{grips?"Kader verbergen":"Kader tonen"}</button>
          <button onclick={()=>resetBox()}>{facade?$_("facade.around"):"Om kozijn"}</button>
          <button onclick={()=>resetBox(true)}>Om model</button>
        {/if}
        <details><summary>Weergave · sectionbox</summary>
          {#each facade?["cap","plate","gasket","insulator","glass","panel","leaf","hardware","base","member"].map(r=>["facade-"+r,$_("facade.part."+r)]):[["wall","Muur"],["carrier","Latten"],["finish","Aftimmering"],["sash","Raam- en deurhout"],["folie","Folies"],["glass","Glas"],["hardware","Beslag"],["bead","Glaslat"]] as pair}
            <label><input type="checkbox" checked={!hide.includes(pair[0])} onchange={e=>{hide=e.target.checked?hide.filter(r=>r!==pair[0]):[...hide,pair[0]];showSection()}}/>{pair[1]}</label>
          {/each}
          {#if boxOn&&bounds}
          <div>Afstand vanaf kozijn in mm · negatief naar buiten</div>
          {#each faces as s,i}
            <label>{s}<input type="number" step="any" value={+faceOffset(bounds,reference,i).toFixed(2)} onchange={e=>{setOffset(i,e.target.valueAsNumber);e.target.value=+faceOffset(bounds,reference,i).toFixed(2)}}/></label>
          {/each}
          {/if}
        </details>
        <details><summary>Detailboek A4 ({pages.length})</summary>
          {#if sectionOn}
           <input placeholder="Detailnaam" maxlength="48" bind:value={title}/>
           {#if axis==="x"}<label>Boekhoek ° <input type="number" bind:value={angle}/></label>
           <label>Y van boven <input type="number" bind:value={originY}/></label>{/if}
           <button onclick={addSheet}>Snede toevoegen</button>
           <div>Volledige snede zonder box · hoek alleen op blad</div>
          {:else}Open eerst Doorsnede.{/if}
          {#each pages as sheet,i}<div>{sheet.name} <button onclick={()=>pages.splice(i,1)}>Verwijder</button></div>{/each}
          <button disabled={!pages.length} onclick={()=>printBook(pages)}>Afdrukken / PDF</button> {failure}
        </details>
        <button onclick={homeView}>{shown.interior?"Zijde A":"Buitenaanzicht"}</button>
        <button aria-pressed={sectionOn} onclick={toggleSection}>{sectionOn?"Snede sluiten":"Doorsnede"}</button>
        {#if sectionOn}
          <select aria-label="Snijrichting" value={axis} onchange={e=>{axis=e.currentTarget.value;cutMM=extent/2;showSection()}}>
            <option value="y">Horizontaal · vanaf onder</option>
            <option value="x">Verticaal · vanaf links</option>
            <option value="z">Diepte · vanaf {shown.interior?"A":"buiten"}</option>
          </select>
          <input type="range" min="0.1" max={extent-.1} step="0.1" aria-label="Snijvlak" value={cutMM} oninput={e=>{cutMM=e.currentTarget.valueAsNumber;showSection()}}/>
          <input type="number" min="0.1" max={extent-.1} step="0.1" aria-label="Snijmaat" value={cutMM} onchange={e=>{cutMM=e.currentTarget.valueAsNumber||extent/2;showSection()}}/> mm
          <button aria-pressed={reverse} onclick={()=>{reverse=!reverse;showSection()}}>Omkeren</button>
          <button onclick={faceSection}>Haaks kijken</button>
          <small>Shift + slepen om te verschuiven</small>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .section-tools details[open]{padding:10px;box-shadow:0 3px 14px #0002}
  .section-tools details input,.section-tools details button{background:var(--bg-panel);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:4px;margin:3px}
  .section-tools details button:hover{border-color:var(--amber)}
  .section-cage{position:absolute;inset:0;pointer-events:none;overflow:hidden}
  .section-cage line{stroke:#2087e7;stroke-width:1.6;filter:drop-shadow(0 0 1px #fff)}
  .section-cage .grip{position:absolute;transform:translate(-50%,-50%);pointer-events:auto;touch-action:none;width:26px;height:26px;padding:0;display:grid;place-items:center;background:#1262af;color:white;border:2px solid white;border-radius:50%;box-shadow:0 1px 5px #071e3f88;cursor:grab;font:17px "Segoe UI Symbol",sans-serif}
  .section-cage .center{background:#163652;font-size:19px;border-radius:6px;cursor:move}
  .section-cage .grip:hover,.section-cage .grip.active{background:#ffb725;color:#18324b;cursor:grabbing}
  .measure{position:absolute;top:10px;left:10px;max-width:65%;background:#102c49ed;color:white;border-radius:6px;font-size:12px;padding:6px 10px;line-height:1.55}
  .section-tools details{max-width:320px;max-height:42vh;overflow:auto} .section-tools label{display:inline-flex;align-items:center;margin:3px} .section-tools summary{cursor:pointer}
  .section-tools{position:absolute;bottom:8px;left:8px;right:8px;display:flex;flex-wrap:wrap;align-items:center;gap:4px;pointer-events:none}
  .section-tools>*{pointer-events:auto;background:var(--bg-panel,white);color:var(--text-primary,#234);padding:5px;border:1px solid var(--border-color);border-radius:4px}
  .section-tools input[type=number]{width:75px}
  .section-tools .explode{gap:6px;margin:0} .section-tools .explode input{width:110px} .section-tools .explode span{min-width:42px;text-align:right}
  .section-tools .explode button{background:var(--bg-panel);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:1px 6px}
  .section-tools button[aria-pressed=true]{background:var(--amber);color:#142235}
  .hs-detail{position:absolute;left:12px;top:52px;display:flex;flex-wrap:wrap;gap:4px;max-width:75%}
  .hs-detail.cuts{top:auto;bottom:56px}
  .hs-detail button{background:white;color:#243347;padding:6px 10px;border:1px solid #aeb8c4;border-radius:4px;cursor:pointer}
  .hs-detail button[aria-pressed=true]{color:white;background:#243347}

  .viewer3d-container {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 200px;
    background: var(--editor-bg);
    overflow: hidden;
    cursor: default;
    user-select: none;
    border-radius: 4px;
  }

  .viewer3d-container:active {
    cursor: default;
  }

  canvas {
    display: block;
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
  }
  canvas:active { cursor: grabbing; }
  .joint-view {
    position: absolute; top: 12px; left: 12px;
    padding: 6px 10px; border: 1px solid var(--border-color);
    border-radius: 4px; background: var(--bg-surface); color: var(--text-primary);
    cursor: pointer;
  }
  .joint-view[aria-pressed="true"] { border-color: var(--amber); }

  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    z-index: 1;
    pointer-events: none;
  }

  .overlay p {
    color: #8888aa;
    font-size: 14px;
    margin: 0;
  }

  .overlay .error {
    color: #ff6666;
  }

  .overlay .placeholder {
    color: #666688;
    font-size: 15px;
    font-style: italic;
  }

  .spinner {
    width: 32px;
    height: 32px;
    border: 3px solid #333355;
    border-top-color: #6666aa;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    margin-bottom: 12px;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
