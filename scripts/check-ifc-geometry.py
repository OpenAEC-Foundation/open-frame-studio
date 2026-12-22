"""Read the exported IFC files with IfcOpenShell, independent of our own code.

Every file must follow the IFC4 schema, every product with a body must become a
closed solid, and a frame must be as wide and as high as it says it is.
An IFCX file must hold the same bodies, in the same place, as the IFC of that name.
Usage: python scripts/check-ifc-geometry.py <folder with .ifc files>
"""
import json
import sys
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.guid
import ifcopenshell.util.shape
import ifcopenshell.validate

settings = ifcopenshell.geom.settings()


def check(path):
    problems = []
    model = ifcopenshell.open(str(path))
    log = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, log)
    problems += [str(s.get("message", s))[:300] for s in log.statements]
    bodies = 0
    for product in model.by_type("IfcElement"):
        if not product.Representation:
            continue
        shape = ifcopenshell.geom.create_shape(settings, product)
        geometry = shape.geometry
        bodies += 1
        volume = ifcopenshell.util.shape.get_volume(geometry)
        if not volume > 1e-9:
            problems.append(f"{product.is_a()} {product.Tag}: volume {volume}")
        # a closed solid: every edge is shared by an even number of triangles
        edges = {}
        faces, verts = geometry.faces, geometry.verts
        point = lambda i: tuple(round(v, 6) for v in verts[3 * i : 3 * i + 3])
        for f in range(0, len(faces), 3):
            a, b, c = (point(i) for i in faces[f : f + 3])
            for edge in ((a, b), (b, c), (c, a)):
                key = tuple(sorted(edge))
                edges[key] = edges.get(key, 0) + 1
        if any(n % 2 for (a, b), n in edges.items() if a != b):
            problems.append(f"{product.is_a()} {product.Tag}: body is not closed")
        if product.is_a() in ("IfcWindow", "IfcDoor") and not product.Decomposes:
            size = (ifcopenshell.util.shape.get_x(geometry), ifcopenshell.util.shape.get_z(geometry))
            for name, got, said in zip(("wide", "high"), size, (product.OverallWidth, product.OverallHeight)):
                if abs(got - said) > 0.001:
                    problems.append(f"{product.is_a()} {product.Tag}: {got:.4f} m {name}, says {said:.4f}")
    if not bodies and not model.by_type("IfcTypeProduct"):
        problems.append("no bodies at all")
    return bodies, problems


def measure(points, faces):
    """Bounds and volume in the world."""
    volume = 0
    for f in range(0, len(faces), 3):
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = (points[i] for i in faces[f : f + 3])
        volume += (ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx)) / 6
    used = [points[i] for i in set(faces)]
    return [f(p[axis] for p in used) for f in (min, max) for axis in range(3)] + [volume]


def check_ifcx(path):
    problems, found = [], {}
    nodes = {n["path"]: n for n in json.loads(path.read_text(encoding="utf-8"))["data"]}
    below = {c for n in nodes.values() for c in n.get("children", {}).values()}

    def walk(name, matrix):
        node = nodes[name]
        own = node["attributes"].get("usd::xformop", {}).get("transform")
        if own:
            matrix = [[sum(own[r][k] * matrix[k][c] for k in range(4)) for c in range(4)] for r in range(4)]
        mesh = node["attributes"].get("usd::usdgeom::mesh")
        if mesh:
            points = [[sum((p + [1])[r] * matrix[r][c] for r in range(4)) for c in range(3)] for p in mesh["points"]]
            found[name] = measure(points, mesh["faceVertexIndices"])
        for c in node.get("children", {}).values():
            walk(c, matrix)

    for root in set(nodes) - below:
        walk(root, [[float(r == c) for c in range(4)] for r in range(4)])

    world = ifcopenshell.geom.settings()
    world.set("use-world-coords", True)
    expected = {}
    # keep the model: its products do not outlive it
    model = ifcopenshell.open(str(path.with_suffix(".ifc")))
    for product in model.by_type("IfcElement"):
        if product.Representation:
            g = ifcopenshell.geom.create_shape(world, product).geometry
            points = [g.verts[i : i + 3] for i in range(0, len(g.verts), 3)]
            expected[ifcopenshell.guid.split(ifcopenshell.guid.expand(product.GlobalId)).strip("{}")] = measure(points, g.faces)
    for name in expected.keys() ^ found.keys():
        problems.append(f"{name}: only in the {'IFC' if name in expected else 'IFCX'}")
    for name in expected.keys() & found.keys():
        if any(abs(a - b) > 1e-4 for a, b in zip(expected[name], found[name])):
            problems.append(f"{name}: IFC {expected[name]}, IFCX {found[name]}")
    if not found:
        problems.append("no bodies at all")
    return len(found), problems


def main():
    files = sorted(Path(sys.argv[1]).glob("*.ifc"))
    if not files:
        sys.exit("no IFC files found")
    failed = False
    for path in files + sorted(Path(sys.argv[1]).glob("*.ifcx")):
        bodies, problems = (check_ifcx if path.suffix == ".ifcx" else check)(path)
        failed |= bool(problems)
        print(f"{'FOUT' if problems else 'goed'}  {path.name}: {bodies} lichamen")
        for problem in problems[:10]:
            print("      " + problem)
    sys.exit(failed)


main()
