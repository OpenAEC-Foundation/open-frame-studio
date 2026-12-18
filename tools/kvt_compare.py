"""Compare downloaded KVT 30 and 30.B7 HTML files with the shipped grid."""
from kvt_span import cells, convert, pressure
from pathlib import Path
import csv
import json
import sys

root = Path(__file__).resolve().parents[1]
grid = convert(Path(sys.argv[1]).read_text(encoding="utf8"))
shipped = (root/"ui/src/lib/spanGrid.js").read_text(encoding="utf8")
if json.loads(shipped.split("export const grid=")[1].strip().rstrip(";")) != grid:
    raise ValueError("Katern wijkt af van de app")
rows = filter(None,cells(Path(sys.argv[2]).read_text(encoding="utf8")))
report = []
for k in range(1, 9):
    key = f"30.7.{k}"
    g = grid[key]
    header = next(rows)
    if not header.startswith("Tabel "+key+" ") or f"{g['width']} x {g['depth']}" not in header:
        raise ValueError(header)
    next(rows)
    if [int(v.replace(",","")) for v in next(rows).split()] != pressure:
        raise ValueError(key)
    for i, series in enumerate(g["values"]):
        span = 400+i*200
        if [int(v.replace(".","")) for v in next(rows).split()] != [span,*series]:
            raise ValueError((key,span))
        for j, v in enumerate(series):
            limit = min(series[:j+1])
            if v > limit or (j+1<len(series) and series[j+1]>v):
                report.append([key,span,format(pressure[j]/100,".2f").replace(".",","),v,limit,
                    "begin" if v==limit else "stijging" if v>series[j-1] else "plateau"])
if next(rows,None) is not None or len(report)!=8:
    raise ValueError("Controleer gewijzigde bijlage")
with (root/"docs/Orderproeven/KVT-broncontrole.csv").open("w",encoding="utf-8-sig",newline="") as out:
    writer = csv.writer(out,delimiter=";")
    writer.writerow(["Tabel","Vakmaat mm","Stuwdruk kN/m²","Katern en bijlage mm","OFS-grens mm","Positie"])
    writer.writerows(report)
print("7056 waarden vergeleken met app, 1008 met bijlage")
