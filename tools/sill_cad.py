"""Audit supplier DXFs and regenerate normalized mm contours. See docs/CAD-onderdorpels.md."""

from pathlib import Path
import math
import sys
import hashlib
import json
import ezdxf
from ezdxf import bbox
from ezdxf.path import make_path
from shapely.geometry import Polygon

folder = Path(sys.argv[1])


def source(name):
    return folder / (name + ".dxf")


def read(name):
    return ezdxf.readfile(source(name))


def digest(name):
    return hashlib.sha256(source(name).read_bytes()).hexdigest()


def paths(block, scale=1):
    edges = []
    for e in block:
        if e.dxftype() == "LINE":
            edges.append((e.dxf.start, e.dxf.end, 0.0))
        if e.dxftype() == "ARC":
            edges.append(
                (
                    e.start_point,
                    e.end_point,
                    math.tan(
                        math.radians((e.dxf.end_angle - e.dxf.start_angle) % 360) / 4
                    )
                    * e.dxf.extrusion.z,
                )
            )
    b = bbox.extents(block.query("LINE ARC"))
    rings = []
    while edges:
        a, p, t = edges.pop()
        ring = [(a, t)]
        while (a - p).magnitude > 1e-5:
            k, rev = min(
                ((i, j) for i in range(len(edges)) for j in [0, 1]),
                key=lambda v: (edges[v[0]][v[1]] - p).magnitude,
            )
            v = edges.pop(k)
            assert (v[rev] - p).magnitude < 1e-5, (p, v)
            ring.append((p, -v[2] if rev else v[2]))
            p = v[1 - rev]
        rings.append(
            [
                [
                    round((q.x - b.extmin.x) * scale, 7),
                    round((q.y - b.extmin.y) * scale, 7),
                    round(t, 10),
                ]
                for q, t in ring
            ]
        )
    return sorted(rings, key=lambda r: -max(p[0] for p in r))


def poly(entity, x0, y0=0):
    pts = [
        [round(float(x - x0), 7), round(float(y - y0), 7), round(float(t), 10)]
        for x, y, t in entity.get_points("xyb")
    ]
    if math.dist(pts[0][:2], pts[-1][:2]) < 0.00001:
        pts.pop()
    elif not entity.closed:
        raise ValueError("Open contour")
    return pts


def validate(rings, depth, height):
    doc = ezdxf.new()

    def flatten(vertices):
        curve = doc.modelspace().add_lwpolyline(vertices, format="xyb", close=True)
        return [
            (round(v.x, 9), round(v.y, 9)) for v in make_path(curve).flattening(0.002)
        ]

    shape = Polygon(flatten(rings[0]), [flatten(r) for r in rings[1:]])
    assert shape.is_valid and shape.area > 0
    x, y, u, v = shape.bounds
    assert abs(u - x - depth) < 0.02 and abs(v - y - height) < 0.02
    return round(shape.area, 2)


if __name__ == "__main__":
    data = {}
    for name, idx in [("premax", 13), ("trimax", 15)]:
        entities = list(read(name).modelspace())
        datum = max(x for x, y in entities[idx].get_points("xy")) - 114
        # Closed section plus the three continuous chamber loops in the same view.
        rings = [
            poly(entities[i], datum)
            for i in ([idx] if name == "premax" else [idx, 22, 21, 20])
        ]
        end = poly(entities[1], 0, bbox.extents([entities[1]]).extmin.y)
        assert (
            abs(
                validate([end], 67, 114)
                - validate(
                    [poly(entities[3], 967, bbox.extents([entities[3]]).extmin.y)],
                    67,
                    114,
                )
            )
            < 0.05
        )
        solid = bbox.extents(read(name + "3").modelspace()).size
        print(name, "3D envelope", solid)
        assert abs(solid.y - 114) < 0.01
        key = name.title() + " BU67"
        data[key] = dict(
            source=key + " / DXF R19 / 67x17",
            sha=digest(name),
            rings=rings,
            end=end,
            area=validate(rings, 116 if name == "premax" else 114, 52),
        )
    rings = paths(read("1341").blocks.get("SE4"))
    assert len(rings) == 3
    # 1363 G01, projected top views at 1:8. Ignore internal ancillary outlines.
    blocks = read("1363").blocks
    for block in ["SE7", "SE8", "SE5", "SE2"]:
        g = blocks.get(block)
        b = bbox.extents(g)
        holes = sorted(
            (round((e.dxf.center.y - b.extmin.y) * 8, 3), round(e.dxf.radius * 16, 3))
            for e in g.query("CIRCLE")
        )
        assert holes == [(30, 12), (56, 4.5), (56, 12), (92, 12)]
        assert all(
            abs((e.dxf.center.x - b.center.x) * 8) < 0.001 for e in g.query("CIRCLE")
        )
    # 1353 D01, SE2. Check both edges at each skin and the disputed third axis.
    lines = read("1353").blocks.get("SE2").query("LINE")

    def mm(p):
        return (
            round((p.x - 24.2920951552) / 0.32, 3),
            round((p.y - 182.9815949529) / 0.32, 3),
        )

    edges = set()
    for e in lines:
        (x, y), (u, v) = map(mm, (e.dxf.start, e.dxf.end))
        if x == u:
            edges.add((x, min(y, v), max(y, v)))
    assert {
        (20.75, 1, 4),
        (39.25, 0.95, 4),
        (82.75, 0, 4),
        (101.25, 0.747, 4),
        (25.75, 41.71, 46.051),
        (34.25, 45.294, 49.635),
        (87.75, 34, 38),
        (96.25, 34, 38),
        (24, 45.313, 82),
        (36, 50.372, 82),
        (86, 38, 82),
        (98, 38, 82),
        (47.75, 54.996, 85.35),
        (52.25, 55, 85.35),
    } <= edges
    q = round(math.tan(math.pi / 8), 10)
    end = [
        [0, 0, 0],
        [63, 0, q],
        [67, 4, 0],
        [67, 61, q],
        [65, 63, 0],
        [50, 63, 0],
        [50, 110, q],
        [46, 114, 0],
        [0, 114, 0],
    ]
    data["PS0100"] = dict(
        source="BUVA 20070049.1341 B01 / 1363 G01",
        sha=digest("1341"),
        rings=rings,
        end=end,
        area=validate(rings, 114, 55),
    )
    for key, entry in data.items():
        print(key, entry["area"], entry["sha"][:12])
    Path(sys.argv[2]).write_text(
        json.dumps(data, indent=None, separators=(",", ":")).replace("],[", "],\n[")
        + "\n",
        encoding="utf8",
    )
