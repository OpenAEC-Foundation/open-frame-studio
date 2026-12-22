"""Read the exported IFC files with IfcOpenShell, independent of our own code.

Every file must follow the IFC4 schema, every product with a body must become a
closed solid, and a frame must be as wide and as high as it says it is.
Usage: python scripts/check-ifc-geometry.py <folder with .ifc files>
"""
import sys
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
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


def main():
    files = sorted(Path(sys.argv[1]).glob("*.ifc"))
    if not files:
        sys.exit("no IFC files found")
    failed = False
    for path in files:
        bodies, problems = check(path)
        failed |= bool(problems)
        print(f"{'FOUT' if problems else 'goed'}  {path.name}: {bodies} lichamen")
        for problem in problems[:10]:
            print("      " + problem)
    sys.exit(failed)


main()
