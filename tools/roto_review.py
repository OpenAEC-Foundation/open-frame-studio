"""Audit Roto IMO_324_DE_v1 page 80. Never interpret scaled vectors as drilling instructions.
Run python tools/roto_review.py IMO_324_DE_v1.pdf (PyMuPDF).
"""
import hashlib
import sys
import pymupdf as pdf

with pdf.open(sys.argv[1]) as doc:
    page = doc[79]
    assert "s20a1287-900" in page.get_text()
    boxes = [p["rect"] for p in page.get_drawings()]

def near(expected):
    points = {round(r.y0, 3) for r in boxes if r.width > 4 and
              340 < r.x1 < 362 and r.height < .01 and abs(r.y0 - expected) < .02}
    assert points and max(points)-min(points)<.002
    return min(points)

end, back, rear_in, front_in = map(near, [168.798, 202.811, 409.723, 481.092])
scale = (rear_in - back) / 365
assert abs((back-end)/scale - 60) < .01

def centres(x, diameter, count):
    ys = sorted({round((r.y0+r.y1)/2, 3) for r in boxes if
                 abs(r.width-diameter)<.005 and abs(r.height-diameter)<.005
                 and abs((r.x0+r.x1)/2-x)<.25 and end < r.y0 < 720}, reverse=True)
    assert len(ys)==count,ys
    return [round((y-front_in if y>front_in else y-end)/scale,1) for y in ys]

axes=centres(313.525,5.726,4)
holes=centres(128.84,5.385,5)
print("SHA256",hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())
print("Reference only, mm. Front from inner mill end, rear from leaf end.")
print("Axles",axes,"countersinks",holes)
