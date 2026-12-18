import { SVGLoader } from "three/addons/loaders/SVGLoader.js";
import { ornamentPaths, ornamentStroke } from "../../lib/ornamentDesign.js";

function drawing(THREE, paths, strokeColor, role) {
  const group = new THREE.Group();
  const loader = new SVGLoader();
  for (const {d, fill, width} of paths) {
    // All paths here come from the built-in motifs or numeric panel coordinates.
    const element = loader.parse('<svg xmlns="http://www.w3.org/2000/svg"><path d="' + d + '"/></svg>').paths[0];
    const mesh = (geometry, color, z) => {
      const material = new THREE.MeshStandardMaterial({ color, side: THREE.DoubleSide, roughness: .55 });
      const piece = new THREE.Mesh(geometry, material);
      piece.position.z = z;
      piece.userData.role = role;
      group.add(piece);
    };
    if (fill) {
      const shapes = SVGLoader.createShapes(element);
      if (shapes.length) mesh(new THREE.ShapeGeometry(shapes, 16), fill, 0);
    }
    for (const curve of element.subPaths) {
      const stroke = SVGLoader.pointsToStroke(curve.getPoints(20), SVGLoader.getStrokeStyle(width, strokeColor, "round", "round"));
      if (stroke) mesh(stroke, strokeColor, -.1);
    }
  }
  group.scale.y = -1;
  group.userData.role = role;
  return group;
}

export function addOrnament(THREE, group, ornament, z) {
  const part = drawing(THREE, ornamentPaths(ornament), ornament.kind === "scrollwork" ? "#fffdf2" : ornamentStroke, "ornament");
  const scale = ornament.size / 100;
  part.scale.set(scale, -scale * (ornament.kind === "iris" ? .6 : 1), 1);
  part.rotation.z = -(ornament.rotation || 0) * Math.PI / 180;
  part.position.set(ornament.x, -ornament.y, z);
  group.add(part);
}

export function addPanelDetail(THREE, group, paths, z) {
  if (!paths.length) return;
  const detail = drawing(THREE, paths, "#655a49", "panel");
  detail.position.z = z;
  group.add(detail);
}
