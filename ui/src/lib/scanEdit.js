// Rebuild the indexed analysis after each edit. Positions remain absolute mm.
export function editScan(row,change={}){
 const {root,bars,cells}=row.analysis,out={bars:[],cells:[]};
 let split=change.split;
 const margin=Math.max(40,row.face)+40;
 function walk(n,x,y,w,h,depth){
  if(depth>10||out.cells.length>=150||Math.min(w,h)<margin)throw Error("Controleer vakmaat en profielbreedte");
  const rect={x:row.x+x*row.w/row.width,y:row.y+y*row.h/row.height,w:w*row.w/row.width,h:h*row.h/row.height};
  if(n.cell!=null){
   if(split===n.cell){
    split=null;
    const v=change.vertical;
    return walk({vertical:v,indices:[-1],children:[{cell:n.cell},{cell:-1}]},x,y,w,h,depth+1)
   }
   return {cell:out.cells.push({...cells[n.cell]??{kind:"glas",hinge:"",sense:"",reason:"Toegevoegd"},...rect})-1}
  }
  const vertical=n.vertical,lo=vertical?x:y,len=vertical?w:h;
  const ids=n.indices.slice(),children=n.children.slice(),j=ids.indexOf(change.remove);
  if(j>=0){
   if(children[j].cell==null||children[j+1].cell==null)throw Error("Verwijder eerst onderliggende verdelers");
   ids.splice(j,1);children.splice(j+1,1);
   if(!ids.length)return walk(children[0],x,y,w,h,depth)
  }
  const centres=ids.map(i=>i===-1?Math.round(lo+len/2):change.move===i?change.pos:bars[i].pos);
  const indices=centres.map(pos=>{
   if(!Number.isFinite(pos))throw Error("Hartmaat ontbreekt");
   return out.bars.push({vertical,pos,...rect,...(vertical?{x:row.x+pos*row.w/row.width,w:0}:{y:row.y+pos*row.h/row.height,h:0})})-1
  });
  const ends=[lo,...centres,lo+len];
  return {vertical,indices,children:children.map((c,i)=>vertical?walk(c,ends[i],y,ends[i+1]-ends[i],h,depth+1):walk(c,x,ends[i],w,ends[i+1]-ends[i],depth+1))}
 }
 out.root=walk(root,0,0,row.width,row.height,0);
 return out
}

// A tight four-corner crop supplies the outer bounding rectangle.
export function readShape(mask,w,h,scale){
 const a=[],b=[];
 for(let i=0;i<=40;i++){
  const x=Math.round((w-1)*i/40),column=[];
  for(let y=0;y<h;y++)for(let dx=-2;dx<=2;dx++)if(x+dx>=0&&x+dx<w&&mask[y*w+x+dx]){column.push(y);break}
  if(!column.length)return null;
  a.push(column[0]/h);b.push(1-(column.at(-1)+1)/h)
 }
 const error=(arr,fn)=>Math.sqrt(arr.reduce((s,v,i)=>s+(v-fn(i/40))**2,0)/arr.length);
 const arc=t=>.5-Math.sqrt(Math.max(0,t*(1-t)));
 if(Math.abs(w/h-1)<.025&&error(a,arc)<.04&&error(b,arc)<.04)return {shapeType:"round"};
 if(error(a,()=>0)<.025&&error(b,()=>0)<.025)return null;
 let best=.035,rise;
 for(let r=.04;r<=.501;r+=.005){
  const radius=(.25+r*r)/(2*r),e=error(a,t=>(radius-Math.sqrt(Math.max(0,radius**2-(t-.5)**2)))*w/h);
  if(e<best){best=e;rise=Math.round(r*w*scale)}
 }
 if(rise&&error(b,()=>0)<.025&&Math.abs(a[0]-a[40])<.05)return {shapeType:"arched",archHeight:rise};
 if(a.some((v,i)=>v+b[i]>.98&&i>0&&i<40))return null;
 const pts=a.map((v,i)=>[i/40,v]).concat(b.map((v,i)=>[i/40,1-v]).reverse());
 return {shapeType:"polygon",points:pts.filter(([x,y],i)=>!i||Math.hypot(x-pts[i-1][0],y-pts[i-1][1])>.005)}
}