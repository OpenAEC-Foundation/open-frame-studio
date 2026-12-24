/** The leaves of a folding door, as the core counts them. */
export const foldingLeaves = (v, width) => Math.min(8, Math.max(2, v.leaves ?? Math.ceil(width / 900)));

export function vullingSymbols(v, r) {
    if (!v || (v.type !== "raam" && v.type !== "deur")) return [];
    const { x, y, width: w, height: h } = r;
    const mx = w * 0.14, my = h * 0.14;
    const left = (v.hingeSide || "links") === "links";
    const outward = v.opensOutward ?? (v.type === "raam" && v.openType === "uitzet");
    const turn = (rx, rw) => left
      ? `M${rx + rw * 0.14},${y + my} L${rx + rw * 0.86},${y + h / 2} L${rx + rw * 0.14},${y + h - my}`
      : `M${rx + rw * 0.86},${y + my} L${rx + rw * 0.14},${y + h / 2} L${rx + rw * 0.86},${y + h - my}`;
    const val = `M${x + mx},${y + h - my} L${x + w / 2},${y + my} L${x + w - mx},${y + h - my}`;
    const uitzet = `M${x + mx},${y + my} L${x + w / 2},${y + h - my} L${x + w - mx},${y + my}`;
    const arrow = (() => {
      const yMid = y + h / 2, x1 = x + w * 0.25, x2 = x + w * 0.75;
      const hd = Math.min(w, h) * 0.06;
      return left
        ? `M${x1},${yMid} L${x2},${yMid} M${x2 - hd},${yMid - hd} L${x2},${yMid} L${x2 - hd},${yMid + hd}`
        : `M${x2},${yMid} L${x1},${yMid} M${x1 + hd},${yMid - hd} L${x1},${yMid} L${x1 + hd},${yMid + hd}`;
    })();
    const syms = [];
    if (v.type === "deur") {
      if (v.doorKind === "dubbel") {
        // Stolp: twee vleugels, scharnieren op de buitenstijlen, punten op de naald.
        syms.push({ d: `M${x + w * 0.07},${y + my} L${x + w * 0.46},${y + h / 2} L${x + w * 0.07},${y + h - my}`, solid: outward });
        syms.push({ d: `M${x + w * 0.93},${y + my} L${x + w * 0.54},${y + h / 2} L${x + w * 0.93},${y + h - my}`, solid: outward });
      } else if (v.doorKind === "vouw") {
        // Zigzag: het eerste blad hangt aan de stijl, de volgende om en om.
        const n = foldingLeaves(v, w), rw = w / n;
        for (let i = 0; i < n; i++) {
          const rx = left ? x + i * rw : x + w - (i + 1) * rw;
          const [base, tip] = (i % 2 === 0) === left ? [0.14, 0.86] : [0.86, 0.14];
          syms.push({ d: `M${rx + rw * base},${y + my} L${rx + rw * tip},${y + h / 2} L${rx + rw * base},${y + h - my}`, solid: outward });
        }
      } else if (v.doorKind === "schuif" || v.doorKind === "hefschuif") {
        syms.push({ d: arrow, solid: true });
      } else {
        syms.push({ d: turn(x, w), solid: outward });
      }
      return syms;
    }
    switch (v.openType) {
      case "draaikiep":
        syms.push({ d: turn(x, w), solid: outward });
        syms.push({ d: val, solid: false });
        break;
      case "valraam":
        syms.push({ d: val, solid: false });
        break;
      case "uitzet":
        syms.push({ d: uitzet, solid: true });
        break;
      case "tuimel":
        syms.push({ d: uitzet, solid: outward });
        syms.push({ d: `M${x + mx},${y + h / 2} L${x + w - mx},${y + h / 2}`, solid: false });
        break;
      case "taats":
        syms.push({ d: turn(x, w), solid: outward });
        syms.push({ d: `M${x + w / 2},${y + my} L${x + w / 2},${y + h - my}`, solid: false });
        break;
      case "schuif":
      case "hefschuif":
        syms.push({ d: arrow, solid: true });
        break;
      case "verticaalschuif": {
        // the lower sash slides up, the upper one down
        const cx = x + w / 2, head = Math.min(w * 0.07, h * 0.05), meet = y + h / 2;
        const up = (from, to) => `M${cx},${from} L${cx},${to} M${cx - head},${to + Math.sign(from - to) * head * 1.4} L${cx},${to} L${cx + head},${to + Math.sign(from - to) * head * 1.4}`;
        syms.push({ d: up(y + h * 0.9, meet + h * 0.12), solid: true });
        syms.push({ d: up(y + h * 0.1, meet - h * 0.12), solid: true });
        break;
      }
      default: // draai
        syms.push({ d: turn(x, w), solid: outward });
    }
    return syms;
  }
