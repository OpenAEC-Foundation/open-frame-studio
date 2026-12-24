/** The aluminium profiles on a stepped timber sill and its tussendorpels as they
 * show from the outside: a strip each, in elevation millimetres (y down). The
 * height in their section is measured from the underside of the timber. */
export function sillProfiles(geometry) {
  const outer = geometry?.outerRect;
  const members = [
    ...(geometry?.timberSill && outer ? [[outer.y + outer.height, geometry.timberSill]] : []),
    ...(geometry?.timberRails ?? []).map(({ rect, section }) => [rect.y + rect.height, section]),
  ];
  return members.flatMap(([bottom, section]) => (section.parts ?? []).map((part) => {
    const heights = part.outline.map((point) => point[0]);
    const top = Math.max(...heights);
    return { x: part.x, y: bottom - top, width: part.lengthMm, height: top - Math.min(...heights) };
  }));
}
