"""Audit original special sill views. File keys and group numbers in docs/Specials/Leeswijzer.md."""

import json, sys
import ezdxf.path
from shapely.ops import polygonize, unary_union
from shapely.geometry import LineString
from pathlib import Path
from ezdxf import bbox
from sill_cad import digest, paths, poly, read, validate
from sill_series import outline

data = {}
for key, f, depth, outer, chambers, left, right, fixed, h in [
    ("Premax KAI51", "sp9_1", 114, 11, [], 1, 5, None, 52),
    ("Premax KAI57", "sp10_1", 114, 11, [], 1, 5, None, 52),
    ("Premax MBI51 D90", "sp3_90", 90, 11, [], 1, 3, None, 52),
    ("Premax MBI51 D102", "sp3_102", 102, 11, [], 1, 3, None, 52),
    ("Premax MBI51 D139", "sp3_139", 139, 11, [], 1, 3, None, 52),
    ("Premax MBI57 D139", "sp4_139", 139, 11, [], 1, 3, None, 52),
    ("Premax BI51 D139", "sp1_139", 139, 11, [], 1, 3, None, 52),
    ("Premax HS114", "hol25", 114, 25, [], 1, 2, 18, 52),
    ("Premax HS139", "sp27_1", 139, 29, [], 1, 2, 19, 52),
    ("Trimax Hybride BU72", "sp123_1", 114, 26, [25, 27], 2, 3, None, 67),
    ("Trimax Hybride LBI52", "sp124_1", 114, 16, [21, 22, 23], 4, 6, None, 66.594),
]:
    es = list(read(f).modelspace())

    def plan(i):
        b = bbox.extents([es[i]])
        return poly(es[i], b.extmin.x, b.extmin.y)

    def section(i):
        b = bbox.extents([es[i]])
        return poly(es[i], b.extmax.x - depth if not chambers else b.extmin.x)

    x0 = bbox.extents([es[outer]]).extmin.x
    if f == "sp124_1":
        # Entity 25 is the closing wall in this view.
        for a, b in [(es[21][-1], es[25][0]), (es[21][0], es[25][-1])]:
            assert abs(a[0] - b[0]) < 0.02 and abs(a[1] - b[1]) < 0.02
        es[21].closed = True
    rings = [section(outer)] + [poly(es[i], x0) for i in chambers]
    end, other = plan(left), plan(right)
    w = 80 if chambers else depth + 2
    for r in [end, other]:
        validate([r], max(p[0] for p in r), max(p[1] for p in r))
    extra = section(fixed) if fixed else []
    if extra:
        validate([extra], w, 56)
    data[key] = dict(
        source=key + " / R19",
        sha=digest(f),
        depth=depth,
        rings=rings,
        end=end,
        right=other,
        fixed=extra,
        area=validate(rings, w, h),
    )
    print(key, data[key]["area"])

# R19 HS139, entity 28, same origin as the sliding section.
hs = list(read("sp27_1").modelspace())
rail = poly(hs[28], bbox.extents([hs[29]]).extmax.x - 139)
if rail[0][:2] == rail[-1][:2]:
    rail.pop()
assert abs(max(x for x, y, b in rail) - 126) < 0.001
data["Premax HS139"]["rail"] = rail


# 1399 D01 is drawn at 0.32. SE1 and SE4 include 5/7 mm of overhang.
def running_rail(section, overhang):
    block = read("1399").blocks.get(section)
    origin = bbox.extents(block).extmin
    segments = []
    for e in block:
        if e.dxftype() in ("HATCH", "TEXT", "POINT"):
            continue
        coords = [
            (round((v.x - origin.x) / 0.32, 4), round((v.y - origin.y) / 0.32, 4))
            for v in ezdxf.path.make_path(e).flattening(0.002)
        ]
        if len(coords) > 1:
            segments.append(LineString(coords))
    (profile,) = [
        p for p in polygonize(unary_union(segments)) if abs(p.area - 131.53) < 0.02
    ]
    assert profile.is_valid and not profile.interiors
    return [
        [round(x - overhang, 4), y, 0] for x, y in list(profile.exterior.coords)[:-1]
    ]


for key, depth, profile, sheet, indices, axes, codes in [
    (
        "PS0700",
        139,
        "1340",
        "1369",
        [13, 12, 11, 14],
        [36, 73.5, 103],
        [414, 415, 412, 413],
    ),
    (
        "PS0714",
        114,
        "1561",
        "1464",
        [12, 10, 11, 13],
        [30, 56, 92],
        [420, 421, 418, 419],
    ),
]:
    rings = paths(read(profile).blocks.get("SE4"))
    blocks = read(sheet).blocks
    ends = []
    for i in indices:
        block = blocks.get("SE" + str(i))
        p = outline(block, 1)
        validate([p], 67, depth)
        bb = bbox.extents(block)
        holes = sorted(
            (round(e.dxf.center.y - bb.extmin.y, 2), round(e.dxf.radius * 2, 3))
            for e in block.query("CIRCLE")
        )
        assert holes == [(axes[0], 12), (axes[1], 4.5), (axes[1], 12), (axes[2], 12)]
        ends.append(p)
    data[key] = dict(
        source="BUVA " + profile + " / " + sheet + " / 1399 D01",
        sha=digest(profile),
        depth=depth,
        rings=rings,
        end=ends[0],
        right=ends[1],
        reverse=ends[2:],
        reverse_codes=codes[2:],
        rail=running_rail("SE1", 5) if depth == 139 else running_rail("SE4", 7),
        rail_sha=digest("1399"),
        aux=axes[1],
        codes=[codes[0], 0, codes[1], 0],
        area=validate(rings, depth, 55),
    )
    print(key, data[key]["area"])
Path(sys.argv[2]).write_text(
    json.dumps(data, separators=(",", ":")).replace("],[", "],\n[") + "\n",
    encoding="utf8",
)
