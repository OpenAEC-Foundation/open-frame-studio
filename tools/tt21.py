"""Extract TT2.1 section loops from the original HAUTAU 500436D/24 vector sheet.
Usage: python tools/tt21.py 61207.pdf ofs-core/src/dts/tt21.json
Normalise the non-scale illustration against H50 and check against 60218 p10.
These are visual sections, not tooling. Hardware sketches are not traced to size.
"""

import json, sys, hashlib
from pathlib import Path
import pymupdf as pdf
from shapely.geometry import Polygon

file = Path(sys.argv[1])
p = pdf.open(file)[23]
assert "500436D" in p.parent[0].get_text()
draw = p.get_drawings()


def point(v):
    scale = (794.815 - 698.385) / 50
    return [round((794.815 - v.y) / scale, 3), round(164 + (v.x - 479.027) / scale, 3)]


def loops(i):
    rings = []
    for op in draw[i]["items"]:
        if not rings or abs(last - op[1]) > 0.1:
            rings.append([point(op[1])])
        if op[0] == "c":
            _, a, b, c, d = op
            for j in range(1, 9):
                t = j / 8
                rings[-1].append(
                    point(
                        a * ((1 - t) ** 3)
                        + b * (3 * t * (1 - t) ** 2)
                        + c * (3 * t * t * (1 - t))
                        + d * (t**3)
                    )
                )
        else:
            assert op[0] == "l"
            rings[-1].append(point(op[-1]))
        last = op[-1]
    result = []
    for path in rings:
        assert max(abs(u - v) for u, v in zip(path[0], path[-1])) < 0.1
        g = Polygon(path).buffer(0).simplify(0.015)
        assert g.is_valid and g.geom_type == "Polygon"
        result.append(list(g.exterior.coords)[:-1])
    result.sort(key=lambda r: -Polygon(r).area)
    assert Polygon(result[0], result[1:]).is_valid
    return result


body = loops(14)
support = loops(40)
rail = loops(12)[0]
assert len(body) == 9 and len(support) == 6
assert abs(max(x[0] for x in rail) - 65) < 0.5
out = dict(
    body=body,
    support=support,
    rail=rail,
    sha=hashlib.sha256(file.read_bytes()).hexdigest(),
)
Path(sys.argv[2]).write_text(
    json.dumps(out, separators=(",", ":")).replace("],[", "],\n[") + "\n"
)
