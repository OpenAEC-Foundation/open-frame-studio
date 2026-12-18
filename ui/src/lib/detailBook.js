// Intersect the actual model triangles in local millimetres. Y is up.
export function sliceModel(T,group,axis,offset,angle=0,originY=0){
 group.updateWorldMatrix(true,true);
 const inverse=group.matrixWorld.clone().invert(), p=new T.Vector3(), a=angle*Math.PI/180;
 const cos=Math.cos(a),sin=Math.sin(a);
 let left=Infinity,top=Infinity,right=-Infinity,bottom=-Infinity;
 const paths=new Set();
 group.traverseVisible(mesh=>{
  if(!mesh.isMesh||!mesh.geometry.attributes.position||mesh.isInstancedMesh)return;
  const {index,attributes:{position}}=mesh.geometry, mat=inverse.clone().multiply(mesh.matrixWorld);
  const pts=[];
  for(let i=0;i<position.count;i++){
   const {x,y,z}=p.fromBufferAttribute(position,i).applyMatrix4(mat);
   pts.push(axis==="z"?[x,-y,z-offset]:axis==="y"?[x,z,y+offset]:[z,-sin*(x-offset)-cos*(y+originY),cos*(x-offset)-sin*(y+originY)]);
  }
  for(let i=0;i<(index||position).count;i+=3){
   const hits=[];
   for(let j=0;j<3;j++){
    const u=i+j,v=i+(j+1)%3,b=pts[index?index.getX(u):u],c=pts[index?index.getX(v):v];
    if((b[2]<0)===(c[2]<0))continue;
    const t=b[2]/(b[2]-c[2]);
    hits.push([0,1].map(n=>Math.round((b[n]+t*(c[n]-b[n]))*100)/100));
   }
   if(hits.length!==2||String(hits[0])===String(hits[1]))continue;
   for(const [x,y] of hits){left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y)}
   paths.add("M"+hits.sort().join("L"));
  }
 });
 if(!paths.size)throw Error("Geen doorsneden onderdelen op deze positie");
 return {path:[...paths].join(""),left,top,w:right-left,h:bottom-top};
}
export function printBook(pages,format="A4"){
 const a3=format==="A3";
 const width=a3?420:297,height=a3?297:210;
 const iframe=document.createElement("iframe");
 iframe.style.cssText="position:fixed;left:-200vw;width:"+width+"mm;height:"+height+"mm";
 document.body.append(iframe);
 const doc=iframe.contentDocument;
 doc.head.innerHTML="<style>@page{size:"+(a3?"A3":"A4")+" landscape;margin:10mm}body{margin:0;font:10pt Arial}section{break-inside:avoid;text-align:center}section+section{break-before:page}h2{text-align:left;border-bottom:1px solid;padding:2mm;margin:0 0 3mm}</style>";
 for(const {name,path,left,top,w,h,dimensions} of pages){
  const roomX=width-29,roomY=height-(dimensions?68:50);
  const scale=[1,2,5,10,20,25,50,100].find(s=>w/s<=roomX&&h/s<=roomY)||Math.ceil(Math.max(w/roomX,h/roomY));
  const section=doc.createElement("section"),title=doc.createElement("h2");
  title.textContent=name+" · 1:"+scale+" bij 100% · mm";
  section.append(title);
  section.insertAdjacentHTML("beforeend",'<svg width="'+(w/scale+4)+'mm" height="'+(h/scale+4)+'mm" viewBox="'+[left-2*scale,top-2*scale,w+4*scale,h+4*scale].join(" ")+'"><path stroke="#142537" stroke-width="'+(.16*scale)+'" fill="none" d="'+path+'"/></svg>');
  if(dimensions){
    const legend=doc.createElement("p");
    legend.style.cssText="font-size:9pt;margin:2mm;text-align:left";
    legend.textContent=dimensions;
    section.append(legend);
  }
  doc.body.append(section);
 }
 iframe.contentWindow.onafterprint=()=>iframe.remove();
 iframe.contentWindow.print();
}
