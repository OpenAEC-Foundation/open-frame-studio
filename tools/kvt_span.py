"""Build the numeric interpolation grid from a locally saved KVT 30 page."""
import hashlib
import html
import json
from pathlib import Path
import re
import sys

SOURCE = "https://kvt-online.nl/het-eindproduct/30-toelaatbare-afmetingen-van-kozijnen/"
pressure = [48,60,70,80,90,100,120,140,160,180,200,220,240,265]


def cells(page):
    for tr in re.findall(r"<tr[^>]*>(.*?)</tr>", page, re.S | re.I):
        yield " ".join(html.unescape(re.sub(r"<[^>]*>", " ", tr)).split())


def convert(page):
    rows = iter(cells(page))
    grid = {}
    for header in rows:
        if not header.startswith("Tabel 30."):
            continue
        match = re.fullmatch(r"Tabel (30\.(\d)\.(\d)) (Tussenstijlen|Tussendorpels) type ([A-H]) (67|90) x (90|102|114|139) ?mm", header)
        if not match:
            raise ValueError(header)
        ref, group, index, kind, letter, width, depth = match.groups()
        dims = [(w,d) for w in ("67","90") for d in ("90","102","114","139") if w=="90" or group not in ("3","4")]
        if (width,depth)!=dims[int(index)-1] or "ABCDEFGH"[int(group)-1]!=letter or (kind=="Tussenstijlen")!=(int(group)<=6):
            raise ValueError(header)
        next(rows)
        if [int(v.replace(",","")) for v in next(rows).split()]!=pressure:
            raise ValueError("Unexpected pressure axis at "+ref)
        values=[]
        for span in range(400,2001,200):
            n,*limits = (int(v.replace(".","")) for v in next(rows).split())
            if span!=n or len(limits)!=len(pressure) or not all(0<x<10000 for x in limits):
                raise ValueError((ref,n))
            values.append(limits)
        if ref in grid:
            raise ValueError(ref)
        grid[ref] = dict(type=letter,width=int(width),depth=int(depth),values=values)
    if len(grid)!=56:
        raise ValueError(len(grid))
    return grid


if __name__=="__main__":
    data=convert(Path(sys.argv[1]).read_text(encoding="utf-8"))
    digest=hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest()
    Path(__file__).resolve().parents[1].joinpath("ui/src/lib/spanGrid.js").write_text(
        "// Generated with tools/kvt_span.py from "+SOURCE+"\nexport const fingerprint='"+digest+"';\n"
        +"export const pressure="+json.dumps([v/100 for v in pressure])+";\nexport const grid={\n"
        +",\n".join("  "+json.dumps(k)+":"+json.dumps(v,separators=(",",":")) for k,v in data.items())+"\n};\n",encoding="utf-8")
    print(len(data),digest)
