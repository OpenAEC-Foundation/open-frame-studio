// The openings in a part of the preview. A part can have several; parts saved
// in an older project have at most one, under `hole`.
export const holesOf=p=>p.holes??(p.hole?.length?[p.hole]:[]);
/** The outline of a part and then its openings. */
export const pathsOf=p=>[p.path,...holesOf(p)];
/** The outline and openings as one SVG path. */
export const partPath=(p,draw)=>pathsOf(p).map(draw).join("");
