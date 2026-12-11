export const historicalForms = [
  ["basket", "Brede korfboog"], ["crown", "Getoogd middenlicht"],
  ["left", "Zijlicht links"], ["right", "Zijlicht rechts"],
  ["keyhole", "Hoefijzervenster"], ["oculus", "Oeil-de-boeuf met vlakke dorpel"],
];

export function historicalContour(kind, { outerWidth: w, outerHeight: h }) {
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
