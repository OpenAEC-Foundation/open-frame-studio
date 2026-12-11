export function panelDetailPaths(rect, composition) {
    if (!composition) return [];
    const { x, y, width: w, height: h } = rect;
    const inset = Math.min(w, h) * 0.075;
    const x0 = x + inset, y0 = y + inset, x1 = x + w - inset, y1 = y + h - inset;
    const paths = [];
    const relief = composition.relief || "plain";
    if (relief !== "plain") {
      paths.push({ d: `M${x0} ${y0}H${x1}V${y1}H${x0}Z`, opacity: 0.8, width: relief === "beaded" ? 1.7 : 1.25 });
      const second = relief === "beaded" ? inset * 1.45 : inset * 1.28;
      paths.push({ d: `M${x + second} ${y + second}H${x + w - second}V${y + h - second}H${x + second}Z`, opacity: relief === "recessed" ? 0.42 : 0.9, width: 0.75 });
    }
    const hd = Math.max(0, Math.min(4, Number(composition.horizontalDivisions) || 0));
    const vd = Math.max(0, Math.min(4, Number(composition.verticalDivisions) || 0));
    for (let i = 1; i <= hd; i++) {
      const yy = y0 + (y1 - y0) * i / (hd + 1);
      paths.push({ d: `M${x0} ${yy}H${x1}`, opacity: 0.8, width: 1.1 });
    }
    for (let i = 1; i <= vd; i++) {
      const xx = x0 + (x1 - x0) * i / (vd + 1);
      paths.push({ d: `M${xx} ${y0}V${y1}`, opacity: 0.8, width: 1.1 });
    }
    const cx = x + w / 2, cy = y + h / 2, size = Math.min(w, h) * 0.12;
    if (composition.ornament === "rosette") {
      paths.push({ d: `M${cx - size} ${cy}a${size} ${size} 0 1 0 ${size * 2} 0a${size} ${size} 0 1 0 ${-size * 2} 0 M${cx} ${cy - size * 0.65}V${cy + size * 0.65} M${cx - size * 0.65} ${cy}H${cx + size * 0.65}`, opacity: 0.9, width: 1.1 });
    } else if (composition.ornament === "fanlight") {
      for (let i = -2; i <= 2; i++) {
        const ex = cx + size * i / 2;
        paths.push({ d: `M${cx} ${cy + size}L${ex} ${cy - size}`, opacity: 0.85, width: 0.9 });
      }
      paths.push({ d: `M${cx - size} ${cy}Q${cx} ${cy - size * 1.35} ${cx + size} ${cy}`, opacity: 0.85, width: 0.9 });
    } else if (composition.ornament === "art_nouveau") {
      paths.push({ d: `M${cx - size * 1.4} ${cy + size}C${cx - size * 0.2} ${cy + size * 1.3} ${cx - size * 0.3} ${cy - size * 1.2} ${cx + size * 0.9} ${cy - size * 0.8}C${cx + size * 1.8} ${cy - size * 0.5} ${cx + size * 0.7} ${cy + size * 0.3} ${cx + size * 0.1} ${cy - size * 0.1}C${cx - size * 0.7} ${cy - size * 0.7} ${cx - size * 0.8} ${cy + size * 0.8} ${cx + size * 1.35} ${cy + size * 0.8}`, opacity: 0.9, width: 1.3 });
    }
    for (const stroke of composition.strokes || []) {
      if (stroke.length < 2) continue;
      const d = stroke.map(([u,v], i) => (i ? "L" : "M") + (x + u*w) + " " + (y + v*h)).join(" ");
      paths.push({ d, opacity: 1, width: 1.8 });
    }
    return paths;
  }
