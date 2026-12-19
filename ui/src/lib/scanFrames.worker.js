import {scanFrames} from "./scanFrames.js";
self.onmessage=({data:{image,scale,threshold}})=>{
 try{self.postMessage({boxes:scanFrames(image,scale,threshold,true)})}
 catch(e){self.postMessage({error:e.message})}
};
