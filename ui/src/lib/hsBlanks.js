// Local outside elevation, bottom left origin. Rail and stile share a 45° plane.
export function hsBlanks(w,h,s,t,mitre){
  const inset=mitre?0:s,rail=w-2*inset;
  const outlines=mitre?[
    [[0,0],[s,s],[s,h-s],[0,h]],
    [[0,s],[s,0],[s,h],[0,h-s]],
    [[0,0],[w,0],[w-s,s],[s,s]],
    [[s,0],[w-s,0],[w,s],[0,s]]
  ]:[];
  return [
    ["SL",0,0,s,h],["SR",w-s,0,s,h],["DO",inset,0,rail,s],["DB",inset,h-s,rail,s]
  ].map(([suffix,x,y,a,b],i)=>({suffix,start:[x,y,0],size:[a,b,t],outline:outlines[i],
    net:i<2?(mitre?h-2*s:h):w-2*s}));
}
