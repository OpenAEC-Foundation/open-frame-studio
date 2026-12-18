import test from "node:test";
import assert from "node:assert/strict";
import * as T from "three";
import {boxPlanes,edges,frameBounds,moveFace,projectBox,spans} from "../components/viewer3d/sectionBox.js";
const frame=frameBounds({outerWidth:900,outerHeight:1400,frameDepth:114});
test("six clipping planes retain the inside of a translated mirrored frame",()=>{
  const group=new T.Group();
  group.scale.x=-1;
  group.position.set(450,700,17);
  let b=moveFace(frame,4,-125,true);
  b=moveFace(b,0,-432,true);
  assert.deepEqual(spans(b),[900,1400,114]);
  assert.equal(spans(moveFace(b,2,2000))[1],1);
  const planes=boxPlanes(T,group,b);
  for(let i=0;i<6;i++){
    const p=spans(b).map((w,j)=>b[2*j]+w/2);
    const point=()=>group.localToWorld(new T.Vector3(...p));
    assert.ok(planes.every(pl=>pl.distanceToPoint(point())>=0));
    p[i>>1]=b[i]+(i%2?1:-1);
    assert.ok(planes[i].distanceToPoint(point())<0);
  }
});
test("face drags and midpoint movement project correctly in perspective and parallel views",()=>{
  assert.equal(edges.length,12);
  for(const cam of [new T.PerspectiveCamera(42,1.5,1,10000),new T.OrthographicCamera(-1500,1500,1000,-1000,1,10000)]){
    for(const eye of [[0,0,-3200],[1800,1200,-2600],[0,3100,0]]){
      const group=new T.Group();group.scale.x=-1;group.position.set(450,700,0);
      cam.position.set(...eye);cam.lookAt(0,0,0);
      const screen=projectBox(T,group,cam,frame,900,600);
      const positions=screen.handles.map(h=>h.at).concat([screen.grip]);
      for(const [i,p] of positions.entries())for(const q of positions.slice(i+1))assert.ok(Math.hypot(p[0]-q[0],p[1]-q[1])>=31);
      const delta=screen.free(17,21);
      const next=projectBox(T,group,cam,frame.map((v,i)=>v+delta[i>>1]),900,600);
      assert.ok(Math.abs(next.grip[0]-screen.grip[0]-17)<1e-5);
      assert.ok(Math.abs(next.grip[1]-screen.grip[1]-21)<1e-5);
      for(const [i,h] of screen.handles.entries()){
        const a=h.angle*Math.PI/180;
        assert.ok(h.delta(Math.cos(a)*25,Math.sin(a)*25)*(i%2?1:-1)>0);
      }
    }
  }
});
