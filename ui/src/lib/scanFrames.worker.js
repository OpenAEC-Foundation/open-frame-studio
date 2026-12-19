import {scanFrames} from "./scanFrames.js";
import {rectify} from "./scanCorrect.js";
self.onmessage=({data:{image,scale,threshold,clean,crop}})=>{
 try{
  const sheet=crop?rectify(image,crop):{image,scale};
  const boxes=scanFrames(sheet.image,sheet.scale,threshold,true,clean,!!crop);
  if(crop)self.postMessage({boxes,...sheet},[sheet.image.data.buffer]);
  else self.postMessage({boxes,scale})
 }catch(e){self.postMessage({error:e.message})}
};
