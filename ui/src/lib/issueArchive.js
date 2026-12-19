import {zipSync,strToU8} from "fflate";
const escape=v=>String(v).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;");
export function issueArchive(i,detail,note,related=[]){
 const id=crypto.randomUUID(),view=crypto.randomUUID(),a=i.placement.orientation*Math.PI/180;
 const c=Math.cos(a),s=Math.sin(a),distance=Math.max(i.width,i.height)*2;
 const x=(i.placement.x+c*i.width/2+s*distance)/1000,y=(i.placement.y+s*i.width/2-c*distance)/1000,z=(i.placement.z+i.height/2)/1000;
 const vec=(x,y,z)=>"<X>"+x+"</X><Y>"+y+"</Y><Z>"+z+"</Z>";
 const guids=[...new Set([i.key,...related])].filter(g=>typeof g==="string"&&/^[0-3][a-zA-Z0-9_$]{21}$/.test(g));
 const select=guids.length?"<Selection>"+guids.map(g=>'<Component IfcGuid="'+g+'"/>').join("")+"</Selection>":"";
 const markup='<Markup><Topic Guid="'+id+'" TopicType="Issue" TopicStatus="Open"><Title>'+escape(i.mark+" · "+detail)+'</Title><CreationDate>'+new Date().toISOString()+'</CreationDate><CreationAuthor>Open Frame Studio</CreationAuthor><Description>'+escape(note+" · "+i.key)+'</Description></Topic><Viewpoints Guid="'+view+'"><Viewpoint>viewpoint.bcfv</Viewpoint></Viewpoints></Markup>';
 const camera='<VisualizationInfo Guid="'+view+'"><Components>'+select+'<Visibility DefaultVisibility="true"/></Components><OrthogonalCamera><CameraViewPoint>'+vec(x,y,z)+'</CameraViewPoint><CameraDirection>'+vec(-s,c,0)+'</CameraDirection><CameraUpVector>'+vec(0,0,1)+'</CameraUpVector><ViewToWorldScale>'+Math.max(i.width,i.height)*.0014+'</ViewToWorldScale></OrthogonalCamera></VisualizationInfo>';
 return zipSync({"bcf.version":strToU8('<Version VersionId="2.1"><DetailedVersion>2.1</DetailedVersion></Version>'),[id+"/markup.bcf"]:strToU8(markup),[id+"/viewpoint.bcfv"]:strToU8(camera)})
}