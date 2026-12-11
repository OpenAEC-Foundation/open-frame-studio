// Paths use the same local 100 mm drawing in the elevation and the 3D viewer.
const lead = "#47483d";
const petal = "#d1a353";
const leaf = "#87a797";
const paths = (d, fill = null, width = 1.1) => ({ d, fill, width });

const iris = [
  paths("M-50 13 C-37 14 -33 32 -17 29 S-6 7 0 1 C5 -7 18 2 22 -5 S34 -19 50 -11", null, 2.2),
  paths("M-50 19 C-39 18 -34 39 -16 33 C-5 30 -5 16 -1 9 C-9 19 -12 29 -21 29 C-35 30 -39 13 -50 13Z", leaf),
  paths("M0 5 C9 -9 18 4 25 -10 C32 -23 44 -18 50 -21 L50 -16 C36 -16 33 -15 28 -6 C18 10 8 -4 0 5Z", leaf),
  paths("M-1 8 C-6 0 -18 -2 -17 -16 C-8 -14 -1 -9 -1 0 C-1 -8 -2 -16 4 -24 C11 -15 8 -5 3 0 C7 -6 15 -10 23 -9 C20 0 11 3 2 4Z", petal),
  paths("M-1 4 C-11 -7 -16 -3 -20 1 C-15 -1 -11 8 -6 8 C-3 8 -2 6 -1 4Z", "#a491b1"),
  paths("M1 4 C8 -1 15 -2 18 4 C12 2 12 10 6 9 C3 9 2 7 1 4Z", "#a491b1"),
  paths("M-28 25 C-31 16 -33 9 -41 5 C-41 15 -35 22 -28 25Z", leaf),
  paths("M32 -16 C34 -25 42 -29 47 -28 C46 -21 40 -17 32 -16Z", leaf),
  paths("M0 3 C-5 14 -2 24 -9 36 C1 27 3 16 2 4Z", "#688e79"),
];
// Curving white glazing bars above a small rectangular grille. Each side
// follows the circular head down to the flat sill of the oeil-de-boeuf.
const scrollwork = [];
for (const side of [-1, 1]) {
  const d = (x, y) => (side*x) + " " + y;
  const stem = "M"+d(34,34)+" C"+d(24,16)+" "+d(45,10)+" "+d(35,-21)+" S"+d(23,-36)+" "+d(24,-47);
  const curl = "M"+d(32,32)+" C"+d(30,18)+" "+d(15,9)+" "+d(21,3)+" S"+d(38,0)+" "+d(35,12);
  const bud = "M"+d(38,6)+" C"+d(45,-2)+" "+d(35,-12)+" "+d(31,-16)+" S"+d(27,-25)+" "+d(31,-23);
  scrollwork.push(paths(stem,null,2.4),paths(curl,null,1.9),paths(bud,null,1.7));
}
scrollwork.push(paths("M-34 34H34 M-31 26H31 M-28 18H28",null,1.6));
for (const x of [-23,-12,0,12,23]) scrollwork.push(paths("M"+x+" 18V34",null,1.5));
const designs = {
  scrollwork,
  iris,
  foliate: [paths("M-45 30C-5 25 -25 -25 42 -35"),paths("M-20 27C-27 3 -8 -9 1 -11C4 5 -4 18 -20 27ZM-7 11C-9 -9 6 -22 20 -22C22 -5 9 6 -7 11ZM12 -10C13 -27 27 -36 40 -34C39 -19 28 -10 12 -10Z",leaf)],
  rosette: [paths("M-34 0a34 34 0 1 0 68 0a34 34 0 1 0 -68 0Z"),paths("M0 -27Q17 -14 0 0Q-17 -14 0 -27ZM27 0Q14 17 0 0Q14 -17 27 0ZM0 27Q-17 14 0 0Q17 14 0 27ZM-27 0Q-14 -17 0 0Q-14 17 -27 0Z",petal)],
  quatrefoil: [paths("M0 -17C-24 -57 24 -57 0 -17C37 -46 53 -8 19 0C53 17 21 47 0 19C-19 48 -53 18 -19 0C-51 -10 -32 -44 0 -17Z")],
};
export const ornamentStroke = lead;
export function ornamentPaths(ornament) {
  if (ornament.kind !== "drawn") return designs[ornament.kind] ?? [];
  return (ornament.strokes || []).filter(line => line.length > 1).map(line => {
    const d = line.map(([x, y], i) => (i ? "L" : "M") + (x * 100 - 50) + " " + (y * 100 - 50)).join(" ");
    return paths(d);
  });
}
export function historicalHead(frame, mirror = false) {
  const {outerWidth: w, outerHeight: h} = frame;
  const points = [[0,h], [w,h]];
  // A rising shoulder rolls into a shallow countercurve before the higher crown.
  for (let i = 48; i >= 0; i--) {
    const t = i / 48, u = mirror ? 1 - t : t;
    const rise = .07 + .24 * (1 - u)**3 + .095 * Math.cos(2 * Math.PI * u + .5) + .065 * u;
    points.push([Math.round(w*t*10)/10, Math.round(h*rise*10)/10]);
  }
  const top = Math.min(...points.slice(2).map(p=>p[1]));
  return points.map(([x,y], i) => [x, i < 2 ? y : y - top]);
}
