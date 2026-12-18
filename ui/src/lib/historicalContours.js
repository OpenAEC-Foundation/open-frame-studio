export const historicalForms = [
  ["basket", "Brede korfboog"], ["crown", "Getoogd middenlicht"],
  ["left", "Zijlicht links"], ["right", "Zijlicht rechts"],
  ["keyhole", "Hoefijzervenster"], ["oculus", "Oeil-de-boeuf met vlakke dorpel"],
];

export const curveForms=[
  ["ogee","Kielboog"],["lotus","Lotusboog"],["lancet","Spitsboog"],
  ["wave","Zweepslag links"],["waveRight","Zweepslag rechts"],["trefoil","Driepas"]
];
// Normalised cubic segments, from left springing point to the crown.
const curves={
  ogee:[[.30,1,.41,.69,.5,0]],
  lotus:[[.04,.45,.32,.49,.5,0]],
  lancet:[[.07,.56,.27,.25,.5,0]],
  trefoil:[[0,.69,.09,.48,.27,.54],[.22,.25,.32,0,.5,0]],
  wave:[[.12,.96,.20,0,.41,0],[.64,0,.65,.76,1,.46]]
};
export function historicalContour(kind, { outerWidth: w, outerHeight: h }, riseMm=h*.44) {
  const shape=curves[kind==="waveRight"?"wave":kind];
  if(shape){
    const rise=Math.min(.92*h,Math.max(1,riseMm));
    let x=0,y=1;
    const top=[[x,y]];
    for(const [a,b,c,d,e,f] of shape){
      for(let i=1;i<=20;i++){
        const t=i/20,u=1-t;
        top.push([x*u**3+3*a*t*u*u+3*c*t*t*u+e*t**3,y*u**3+3*b*t*u*u+3*d*t*t*u+f*t**3]);
      }
      x=e;y=f;
    }
    if(x===.5)top.push(...top.slice(0,-1).reverse().map(([x,y])=>[1-x,y]));
    if(kind==="waveRight")top.reverse().forEach(p=>p[0]=1-p[0]);
    return [[0,h],[w,h],...top.reverse().map(([x,y])=>[Math.round(x*w*10)/10,Math.round(y*rise*10)/10])];
  }
  const points = [];
  function arc(start, end, position) {
    for (let i = 0; i <= 48; i++) {
      const t = start + (end - start) * i / 48;
      points.push(position(Math.cos(t), Math.sin(t)));
    }
  }
  if (kind === "oculus" || kind === "keyhole") {
    // Cut the lower arc at the springing points of the sill.
    const end = kind === "oculus" ? .82 : .54;
    const foot = kind === "oculus" ? 1 : .86;
    arc(Math.PI - end, 2 * Math.PI + end, (c, s) =>
      [(1 + c) / 2, foot * (1 + s) / (1 + Math.sin(end))]);
    if (foot < 1) points.push([.85, 1], [.15, 1]);
  } else {
    points.push([0,1], [1,1]);
    if (kind === "left" || kind === "right") {
      arc(0, Math.PI/2, (c,s) => kind === "left"
        ? [1-s, .86*(1-c)]
        : [c, .86*(1-s)]);
    } else {
      const rise = kind === "basket" ? .71 : .14;
      arc(0, Math.PI, (c,s) => [(1+c)/2, rise*(1-s)]);
    }
  }
  return points.map(([x,y]) => [Math.round(x*w*10)/10, Math.round(y*h*10)/10]);
}
