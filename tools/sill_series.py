"""Generate the 114 mm door variants from original DXFs. See docs/Dorpelseries/Leeswijzer.md."""

import math
import sys
import json
from pathlib import Path
from ezdxf import bbox
from shapely.geometry import Polygon
from sill_cad import read, digest, paths, validate, poly


def outline(b, k):
    from collections import defaultdict

    bb = bbox.extents(b)

    def pt(v):
        return (round((v.x - bb.extmin.x) * k, 4), round((v.y - bb.extmin.y) * k, 4))

    graph = defaultdict(dict)
    for e in b.query("LINE ARC"):
        if e.dxftype() == "LINE":
            a, c, t = pt(e.dxf.start), pt(e.dxf.end), 0.0
        else:
            a, c, t = (
                pt(e.start_point),
                pt(e.end_point),
                round(
                    math.tan(
                        math.radians((e.dxf.end_angle - e.dxf.start_angle) % 360) / 4
                    )
                    * e.dxf.extrusion.z,
                    10,
                ),
            )
        graph[a][c] = t
        graph[c][a] = -t

    def walk(p, seen):
        for q in graph[p]:
            if q == seen[0] and len(seen) >= 3:
                yield [[*a, graph[a][c]] for a, c in zip(seen, seen[1:] + [q])]
            elif q not in seen:
                yield from walk(q, seen + [q])

    if not graph:
        return []
    best = max(
        walk(min(graph), [min(graph)]),
        key=lambda path: Polygon([e[:2] for e in path]).area,
        default=[],
    )
    return best


if __name__ == "__main__":
    data = {}
    # web product id, model name, outer loop, chamber loops
    for i, model, index, holes in [
        (1, "BI51", 9, []),
        (2, "BI57", 9, []),
        (3, "MBI51", 10, []),
        (4, "MBI57", 9, []),
        (5, "DBI57", 12, []),
        (6, "FOCUS BU67", 14, []),
        (7, "FOCUS BI51", 11, []),
        (8, "FOCUS BI57", 11, []),
        (14, "BI51 hoog", 11, []),
        (18, "BU67 hoog", 15, []),
        (21, "BU69", 13, []),
        (22, "BU72", 13, []),
        (102, "LBI51", 13, []),
        (103, "LBI52", 13, []),
        (104, "LBI57", 13, []),
        (105, "LBI52", 15, [22, 23, 24]),
        (109, "LBI57", 15, [21, 22, 23]),
        (113, "DBI57", 19, [26, 27, 28]),
        (119, "BU72", 15, [21, 22, 23]),
    ]:
        name = "hol" + str(i)
        key = ("Trimax " if holes else "Premax ") + model
        es = list(read(name).modelspace())
        x0 = bbox.extents([es[index]]).extmax.x - 114
        rings = [poly(es[index], x0)]
        for j in holes:
            if (i, j) == (105, 24):
                # Preserve the measured 0.0061 gap as a separate closing segment.
                es[j].closed = True
            rings.append(poly(es[j], x0))
        if model.startswith("LBI"):
            # LBI: only the inside edge of the neut is drawn. Close along jamb edges.
            edge = es[6]
            bb = bbox.extents([edge])
            end = (
                [[0, 114, 0]]
                + [
                    [round(x - bb.extmin.x + 50, 6), round(y - bb.extmin.y, 6), 0]
                    for x, y in edge.get_points("xy")
                ]
                + [[0, 0, 0]]
            )
        else:
            e = es[2 if i == 3 else 1]
            end = poly(e, 0, bbox.extents([e]).extmin.y)
        validate([end], 67, 114)
        data[key] = dict(
            source=key + " / R19 nr. " + str(i),
            sha=digest(name),
            rings=rings,
            end=end,
            area=validate(rings, 114 if holes else 116, 52),
        )
        print(key, data[key]["area"])

    # Profile view, end and intermediate views (67 and 90), neut order codes, auxiliary axis.
    for key, section, view, neut, left, mid, wide, codes, z in [
        ("PS0200", "1341", "5", "1364", "14", "9", "4", [390, 150, 391, 155], 50),
        ("PS0300", "1342", "", "1365", "", "15", "10", [394, 130, 395, 135], 56),
        ("PS0400", "1342", "1", "1366", "19", "14", "9", [322, 140, 323, 145], 56),
        ("PS1100", "1730", "6", "1720", "20", "", "7", [424, 402, 425, 403], 64),
    ]:
        rings = paths(read(section).blocks.get("SE" + view))
        assert len(rings) == 3

        def neut_plan(src, idx, width):
            b = read(src).blocks.get("SE" + idx)
            k = 1 if src == "1720" else 8
            bb = bbox.extents(b)
            circles = sorted(
                (
                    round((e.dxf.center.x - bb.extmin.x) * k, 3),
                    round((e.dxf.center.y - bb.extmin.y) * k, 3),
                    round(e.dxf.radius * k * 2, 3),
                )
                for e in b.query("CIRCLE")
            )
            assert circles == [
                (width / 2, 30, 12),
                (width / 2, z, 4.5),
                (width / 2, z, 12),
                (width / 2, 92, 12),
            ], circles
            p = outline(b, k)
            validate([p], width, 114)
            return p

        end = neut_plan("1365b" if key == "PS0300" else neut, left, 67)
        data[key] = dict(
            source="BUVA "
            + section
            + (" A01" if section == "1730" else " B01")
            + " / "
            + neut
            + {"1365": " H01", "1720": " A01"}.get(neut, " G01"),
            sha=digest(section),
            rings=rings,
            end=end,
            area=validate(rings, 114, 55),
            mid=neut_plan(neut, mid, 67),
            wide=neut_plan(neut, wide, 90),
            codes=codes,
            aux=z,
        )
        print(key, data[key]["area"])
    # Check the second mounting group independently of the inward group in sill_cad.
    group = read("1353").blocks.get("SE4")
    origin = bbox.extents(group).extmin
    segments = set()
    for line in group.query("LINE"):
        a, b = [(p - origin) / 0.32 for p in (line.dxf.start, line.dxf.end)]
        segments.add(tuple(round(v, 3) for v in (a.x, a.y, b.x, b.y)))
    assert {
        (25.75, 36.082, 25.75, 32.079),
        (34.25, 32.425, 34.25, 36.429),
        (87.75, 54.758, 87.75, 50.0),
        (96.25, 50.0, 96.25, 55.0),
        (23.047, 31.968, 36.947, 31.968),
        (53.75, 75.35, 53.75, 37.224),
        (58.25, 37.407, 58.25, 75.35),
    } <= segments
    Path(sys.argv[2]).write_text(
        json.dumps(data, separators=(",", ":")).replace("],[", "],\n[") + "\n",
        encoding="utf8",
    )
