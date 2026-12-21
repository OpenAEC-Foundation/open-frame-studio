/**
 * Profile Editor store.
 * Beheert de state van de interactieve profieleditor.
 */
import { writable, derived, get } from "svelte/store";

import { profileRebate, woodCrossSection, woodSectionFits } from "../lib/profileContour.js";
import { composeMember, rebateOf, roundedOutline } from "../lib/sponningFiguur.js";

const standardRebate = { width: 51, depth: 17, position: "binnen", sponningType: "binnensponning" };
const roundMm = (value) => Math.round(value * 10) / 10;
const verticesOf = (points) => points.map(([x, y]) => ({ x, y, radius: 0 }));
// A profile that was saved with rounded corners keeps its corner points and
// their radii beside the drawn-out section: those are what is edited.
const editedOutline = (profile) => (Array.isArray(profile.outline) && profile.outline.length >= 3
  ? profile.outline.map(([x, y, radius]) => ({ x, y, radius: radius || 0 }))
  : verticesOf(profile.crossSection || []));
// A section that is moved by hand is no longer the one its figures describe.
const byHand = (profile) => {
  if (!profile?.figures) return profile;
  const { figures: _gone, ...free } = profile;
  return free;
};

// Joint planes (liitostasot) are depths in section coordinates (y), sorted.
const planesOf = (profile) => (Array.isArray(profile?.jointPlanes) ? profile.jointPlanes : [])
  .filter(Number.isFinite);
const withPlanes = (profile, planes) => {
  const sorted = [...new Set(planes.map(roundMm))].sort((a, b) => a - b);
  const { jointPlanes: _old, ...rest } = profile;
  return sorted.length ? { ...rest, jointPlanes: sorted } : rest;
};

/** Depths where the outline changes width (profile steps), inside the profile. */
export function profileSteps(vertices) {
  const ys = (vertices || []).map(v => roundMm(v.y)).filter(Number.isFinite);
  if (!ys.length) return [];
  const lo = Math.min(...ys), hi = Math.max(...ys);
  return [...new Set(ys)].filter(y => y > lo && y < hi).sort((a, b) => a - b);
}

/** Joint planes for counter-cutter fingers: one at every profile step, so
 * each finger is a plain rectangle, and layers thicker than `maxLayer` split
 * evenly. Values are rounded to 0.5 mm. */
export function suggestJointPlanes(vertices, maxLayer = 40) {
  const ys = (vertices || []).map(v => v.y).filter(Number.isFinite);
  if (!ys.length) return [];
  const levels = [Math.min(...ys), ...profileSteps(vertices), Math.max(...ys)];
  const planes = [];
  for (let i = 1; i < levels.length; i++) {
    const a = levels[i - 1], gap = levels[i] - a, n = Math.max(1, Math.ceil(gap / maxLayer - 1e-9));
    for (let k = 1; k < n; k++) planes.push(Math.round((a + gap * k / n) * 2) / 2);
    if (i < levels.length - 1) planes.push(levels[i]);
  }
  return planes;
}

/** Profile steps that fall inside a finger layer instead of on a plane. */
export function stepsOffPlanes(vertices, planes, tolerance = 0.25) {
  return profileSteps(vertices).filter(y => !(planes || []).some(p => Math.abs(p - y) <= tolerance));
}

function snapshot(s) {
  return JSON.stringify({ vertices: s.vertices, innerWalls: s.innerWalls, sponning: s.sponning, profile: s.profile });
}

function boundsOf(vertices) {
  if (!vertices.length) return { minX: 0, minY: 0, maxX: 100, maxY: 100, width: 100, height: 100 };
  const xs = vertices.map(v => v.x), ys = vertices.map(v => v.y);
  const minX = Math.min(...xs), maxX = Math.max(...xs);
  const minY = Math.min(...ys), maxY = Math.max(...ys);
  return { minX, minY, maxX, maxY, width: maxX - minX, height: maxY - minY };
}

function woodSpec(s) {
  const { width, height } = boundsOf(s.vertices);
  return { ...s.profile, width, depth: height, sponning: s.sponning };
}

// The same outline can start at any vertex and run clockwise or anticlockwise.
function isGeneratedWood(s) {
  if (s.profile?.material !== "wood" || !s.vertices.length) return false;
  const points = woodCrossSection(woodSpec(s));
  const n = points.length;
  if (n !== s.vertices.length) return false;
  const start = s.vertices.findIndex(({ x, y }) => x === points[0][0] && y === points[0][1]);
  if (start < 0) return false;
  return [1, -1].some(step => points.every(([u, v], i) => {
    const vertex = s.vertices[(start + i * step + n) % n];
    return u === vertex.x && v === vertex.y && !vertex.radius;
  }));
}

function dimensionsFor(s) {
  const { width } = boundsOf(s.vertices);
  const timber = ["wood", "wood_aluminum"].includes(s.profile?.material);
  const sightline = timber && s.sponning.depth ? roundMm(width - s.sponning.depth) : s.profile?.sightline ?? width;
  const glazingRebate = timber && (s.sponning.width || s.profile?.sponning)
    ? s.sponning.width : s.profile?.glazingRebate ?? s.sponning.depth;
  return { sightline, glazingRebate };
}

const MAX_UNDO = 40;

function createProfileEditorStore() {
  const { subscribe, set, update } = writable({
    profile: null,
    vertices: [],
    innerWalls: [],
    selectedVertex: -1,
    tool: "select",
    snap: true,
    gridSize: 1,
    zoom: 4,
    pan: { x: 0, y: 0 },
    undoStack: [],
    redoStack: [],
    isDirty: false,
    contextProfile: null,
    sponning: { ...standardRebate },
    referenceLines: [],
  });

  function cloneWalls(walls) {
    return (walls || []).map((poly) => poly.map(([x, y]) => [x, y]));
  }

  function pushUndo() {
    update((s) => {
      const stack = [...s.undoStack, snapshot(s)].slice(-MAX_UNDO);
      return { ...s, undoStack: stack, redoStack: [] };
    });
  }

  return {
    subscribe,
    set,
    update,

    loadProfile(profile) {
      const verts = editedOutline(profile);
      set({
        profile: { ...profile },
        vertices: verts,
        // Binnenstructuur (kamers/staal/isolatoren) — decoratieve tekenlaag
        innerWalls: cloneWalls(profile.innerWalls),
        selectedVertex: -1,
        tool: "select",
        snap: true,
        gridSize: 1,
        zoom: 4,
        pan: { x: 0, y: 0 },
        undoStack: [],
        redoStack: [],
        isDirty: false,
        contextProfile: null,
        sponning: profileRebate(profile.sponning),
        referenceLines: [],
      });
    },

    newProfile() {
      const defaultVerts = verticesOf(woodCrossSection({ width: 67, depth: 114, sponning: standardRebate }));
      set({
        profile: {
          id: null,
          name: "",
          material: "wood",
          series: "",
          manufacturer: "",
          width: 67,
          depth: 114,
          sightline: 50,
          glazingRebate: 51,
          ufValue: 1.8,
          applicableAs: ["frame"],
        },
        vertices: defaultVerts,
        innerWalls: [],
        selectedVertex: -1,
        tool: "select",
        snap: true,
        gridSize: 1,
        zoom: 4,
        pan: { x: 0, y: 0 },
        undoStack: [],
        redoStack: [],
        isDirty: false,
        contextProfile: null,
        sponning: { ...standardRebate },
        referenceLines: [],
      });
    },

    selectVertex(index) {
      update((s) => ({ ...s, selectedVertex: index }));
    },

    deselectAll() {
      update((s) => ({ ...s, selectedVertex: -1 }));
    },

    moveVertex(index, x, y) {
      update((s) => {
        const verts = [...s.vertices];
        verts[index] = { ...verts[index], x, y };
        return { ...s, vertices: verts, profile: byHand(s.profile), isDirty: true };
      });
    },

    beginDrag() {
      pushUndo();
    },

    addVertex(afterIndex, x, y) {
      pushUndo();
      update((s) => {
        const verts = [...s.vertices];
        verts.splice(afterIndex + 1, 0, { x, y, radius: 0 });
        return {
          ...s,
          profile: byHand(s.profile),
          vertices: verts,
          selectedVertex: afterIndex + 1,
          isDirty: true,
        };
      });
    },

    removeVertex(index) {
      const s = get({ subscribe });
      if (s.vertices.length <= 3) return;
      pushUndo();
      update((s) => {
        const verts = s.vertices.filter((_, i) => i !== index);
        return {
          ...s,
          profile: byHand(s.profile),
          vertices: verts,
          selectedVertex: -1,
          isDirty: true,
        };
      });
    },

    setVertexRadius(index, radius) {
      pushUndo();
      update((s) => {
        const verts = [...s.vertices];
        if (verts[index]) {
          verts[index] = { ...verts[index], radius: Math.max(0, radius) };
        }
        return { ...s, vertices: verts, isDirty: true };
      });
    },

    setTool(tool) {
      update((s) => ({ ...s, tool, selectedVertex: -1 }));
    },

    toggleSnap() {
      update((s) => ({ ...s, snap: !s.snap }));
    },

    mirrorH() {
      pushUndo();
      update((s) => {
        const maxX = Math.max(...s.vertices.map((v) => v.x));
        const verts = s.vertices.map((v) => ({ ...v, x: maxX - v.x }));
        const walls = (s.innerWalls || []).map((poly) => poly.map(([x, y]) => [maxX - x, y]));
        return { ...s, vertices: verts, innerWalls: walls, profile: byHand(s.profile), isDirty: true };
      });
    },

    /**
     * Turn the section a quarter, clockwise on the screen or the other way
     * round: width and depth change places. For a drawing that came in lying on its side (#23).
     * The joint planes are depths of the old section and do not turn along.
     */
    rotate90(counterclockwise = false) {
      const s = get({ subscribe });
      if (!s.vertices.length) return false;
      pushUndo();
      update((s) => {
        const { minX, maxX, minY, maxY } = boundsOf(s.vertices);
        const turn = counterclockwise
          ? (x, y) => [roundMm(y - minY), roundMm(maxX - x)]
          : (x, y) => [roundMm(maxY - y), roundMm(x - minX)];
        const verts = s.vertices.map((v) => { const [x, y] = turn(v.x, v.y); return { ...v, x, y }; });
        const walls = (s.innerWalls || []).map((poly) => poly.map(([x, y]) => turn(x, y)));
        return { ...s, vertices: verts, innerWalls: walls, profile: withPlanes(byHand(s.profile), []), selectedVertex: -1, isDirty: true };
      });
      return true;
    },

    /** Add a joint plane at depth `y`, by default halfway the deepest gap. */
    addJointPlane(y) {
      const s = get({ subscribe });
      const { minY, maxY } = boundsOf(s.vertices);
      let depth = y;
      if (!Number.isFinite(depth)) {
        const levels = [minY, ...planesOf(s.profile).filter(v => v > minY && v < maxY), maxY];
        let best = 0;
        for (let i = 1; i < levels.length; i++) if (levels[i] - levels[i - 1] > levels[best + 1] - levels[best]) best = i - 1;
        depth = (levels[best] + levels[best + 1]) / 2;
      }
      if (!(depth > minY && depth < maxY)) return false;
      pushUndo();
      update((s) => ({ ...s, profile: withPlanes(s.profile, [...planesOf(s.profile), depth]), isDirty: true }));
      return true;
    },

    /** Replace the planes with ones at the profile steps (counter-cutter rule). */
    suggestJointPlanes(maxLayer) {
      const s = get({ subscribe });
      const planes = suggestJointPlanes(s.vertices, maxLayer);
      if (!planes.length) return false;
      pushUndo();
      update((s) => ({ ...s, profile: withPlanes(s.profile, planes), isDirty: true }));
      return true;
    },

    setJointPlane(index, y) {
      const s = get({ subscribe });
      const { minY, maxY } = boundsOf(s.vertices);
      const planes = planesOf(s.profile);
      if (!(index >= 0 && index < planes.length && y > minY && y < maxY)) return false;
      pushUndo();
      update((s) => ({ ...s, profile: withPlanes(s.profile, planesOf(s.profile).map((v, i) => i === index ? y : v)), isDirty: true }));
      return true;
    },

    removeJointPlane(index) {
      pushUndo();
      update((s) => ({ ...s, profile: withPlanes(s.profile, planesOf(s.profile).filter((_, i) => i !== index)), isDirty: true }));
    },

    mirrorV() {
      pushUndo();
      update((s) => {
        const maxY = Math.max(...s.vertices.map((v) => v.y));
        const verts = s.vertices.map((v) => ({ ...v, y: maxY - v.y }));
        const walls = (s.innerWalls || []).map((poly) => poly.map(([x, y]) => [x, maxY - y]));
        const position = { binnen: "buiten", buiten: "binnen" }[s.sponning.position] ?? s.sponning.position;
        const sponning = { ...s.sponning, position };
        if (["binnensponning", "buitensponning"].includes(sponning.sponningType) && ["binnen", "buiten"].includes(position)) {
          sponning.sponningType = position === "binnen" ? "binnensponning" : "buitensponning";
        }
        if (position === "dubbel") {
          sponning.width = s.sponning.secondWidth ?? s.sponning.width;
          sponning.depth = s.sponning.secondDepth ?? s.sponning.depth;
          sponning.secondWidth = s.sponning.width;
          sponning.secondDepth = s.sponning.depth;
        }
        const profile = withPlanes(byHand(s.profile), planesOf(s.profile).map((y) => maxY - y));
        return { ...s, vertices: verts, innerWalls: walls, sponning, profile, isDirty: true };
      });
    },

    scaleToSize(newWidth, newHeight) {
      const s = get({ subscribe });
      if (s.vertices.length === 0) return;
      const xs = s.vertices.map((v) => v.x);
      const ys = s.vertices.map((v) => v.y);
      const oldW = Math.max(...xs) - Math.min(...xs);
      const oldH = Math.max(...ys) - Math.min(...ys);
      if (oldW === 0 || oldH === 0) return false;
      // a section made of figures keeps its rebates and takes the new timber size
      if (s.profile?.figures) {
        if (!(newWidth > 1 && newHeight > 1)) return false;
        pushUndo();
        update((s) => ({
          ...s,
          vertices: composeMember({ ...s.profile.figures, width: newWidth, depth: newHeight }),
          selectedVertex: -1,
          isDirty: true,
        }));
        return true;
      }
      if (isGeneratedWood(s)) {
        const resized = { ...woodSpec(s), width: newWidth, depth: newHeight };
        if (!woodSectionFits(resized)) return false;
        pushUndo();
        update(s => ({ ...s, vertices: verticesOf(woodCrossSection(resized)), selectedVertex: -1, isDirty: true }));
        return true;
      }
      pushUndo();
      const sx = newWidth / oldW;
      const sy = newHeight / oldH;
      const minX = Math.min(...xs);
      const minY = Math.min(...ys);
      update((s) => ({
        ...s,
        vertices: s.vertices.map((v) => ({
          ...v,
          x: Math.round((minX + (v.x - minX) * sx) * 10) / 10,
          y: Math.round((minY + (v.y - minY) * sy) * 10) / 10,
        })),
        profile: withPlanes({ ...s.profile, sightline: roundMm((s.profile.sightline ?? oldW) * sx),
          glazingRebate: roundMm((s.profile.glazingRebate || 0) * (["wood", "wood_aluminum"].includes(s.profile.material) ? sy : sx)) },
          planesOf(s.profile).map((y) => minY + (y - minY) * sy)),
        sponning: profileRebate({ ...s.sponning,
          width: roundMm(s.sponning.width * sy), depth: roundMm(s.sponning.depth * sx),
          secondWidth: s.sponning.secondWidth == null ? undefined : roundMm(s.sponning.secondWidth * sy),
          secondDepth: s.sponning.secondDepth == null ? undefined : roundMm(s.sponning.secondDepth * sx),
        }),
        innerWalls: (s.innerWalls || []).map((poly) =>
          poly.map(([x, y]) => [
            Math.round((minX + (x - minX) * sx) * 10) / 10,
            Math.round((minY + (y - minY) * sy) * 10) / 10,
          ])
        ),
        isDirty: true,
      }));
      return true;
    },

    undo() {
      update((s) => {
        if (s.undoStack.length === 0) return s;
        const stack = [...s.undoStack];
        const prev = JSON.parse(stack.pop());
        const redo = [...s.redoStack, snapshot(s)];
        return {
          ...s,
          ...prev,
          undoStack: stack,
          redoStack: redo,
          selectedVertex: -1,
          isDirty: true,
        };
      });
    },

    redo() {
      update((s) => {
        if (s.redoStack.length === 0) return s;
        const stack = [...s.redoStack];
        const next = JSON.parse(stack.pop());
        const undo = [...s.undoStack, snapshot(s)];
        return {
          ...s,
          ...next,
          undoStack: undo,
          redoStack: stack,
          selectedVertex: -1,
          isDirty: true,
        };
      });
    },

    applyRebate(kind,width,depth,lip) {
      const current=get({subscribe});
      const spec=woodSpec(current),w=spec.width,d=spec.depth;
      const tracks=kind==="schuif"||kind==="hefschuif";
      const position=kind==="buiten"?"buiten":tracks||kind==="dubbel"?"dubbel":"binnen";
      const sponning=profileRebate({position,width,depth,opdekWidth:kind==="draaikiep"?lip:0,
        sponningType:kind==="draaikiep"?kind:position==="buiten"?"buitensponning":position==="dubbel"?"dubbele_sponning":"binnensponning"});
      if(!(width>0&&depth>0&&depth<w&&width<d&&lip>=0)|| (tracks?width*2>=d:!woodSectionFits({...spec,sponning})))return false;
      const a=(d-2*width)/3;
      const points=tracks?[[0,0],[w,0],[w,a],[w-depth,a],[w-depth,a+width],[w,a+width],[w,2*a+width],[w-depth,2*a+width],[w-depth,d-a],[w,d-a],[w,d],[0,d]]:woodCrossSection({...spec,sponning});
      pushUndo();
      update(s=>({...s,profile:byHand(s.profile),sponning,vertices:verticesOf(points),innerWalls:[],selectedVertex:-1,isDirty:true}));
      return true;
    },

    updateSponning(sponning) {
      const current = get({ subscribe });
      if (isGeneratedWood(current) && !woodSectionFits({ ...woodSpec(current), sponning })) return false;
      pushUndo();
      update((s) => {
        const generated = isGeneratedWood(s);
        const next = profileRebate(sponning);
        const vertices = generated
          ? verticesOf(woodCrossSection({ ...woodSpec(s), sponning: next }))
          : s.vertices;
        return { ...s, sponning: next, vertices, selectedVertex: -1, isDirty: true };
      });
      return true;
    },

    /**
     * The section as two figures and a thickness: a figure on the daylight
     * side, one on the wall side, the timber size the section has now.
     */
    setFigures(figures) {
      pushUndo();
      update((s) => {
        const { width, height } = boundsOf(s.vertices);
        const vertices = composeMember({ ...figures, width, depth: height });
        const rebate = rebateOf(figures.dag);
        return {
          ...s,
          profile: { ...s.profile, figures },
          vertices,
          sponning: rebate ? profileRebate({ ...s.sponning, ...rebate }) : s.sponning,
          selectedVertex: -1,
          isDirty: true,
        };
      });
    },

    updateProfile(partial) {
      update((s) => {
        const profile = { ...s.profile, ...partial };
        const next = { ...s, profile, isDirty: true };
        if (partial.applicableAs && isGeneratedWood(s) && woodSectionFits(woodSpec(next))) {
          next.vertices = verticesOf(woodCrossSection(woodSpec(next)));
          next.selectedVertex = -1;
        }
        return next;
      });
    },

    getExportData() {
      const s = get({ subscribe });
      const { width, height: depth } = boundsOf(s.vertices);
      // Rounded corners are drawn out in the section the program reads; the
      // corner points themselves go along so the profile opens as it was drawn.
      const rounded = s.vertices.some((v) => v.radius > 0);
      const { outline: _was, ...profile } = s.profile;
      return {
        ...profile,
        width: Math.round(width * 10) / 10,
        depth: Math.round(depth * 10) / 10,
        ...dimensionsFor(s),
        crossSection: rounded ? roundedOutline(s.vertices) : s.vertices.map((v) => [v.x, v.y]),
        ...(rounded ? { outline: s.vertices.map((v) => [v.x, v.y, v.radius || 0]) } : {}),
        // Meegespiegeld/-geschaald met de contour; bij losse punt-edits
        // blijft de binnenstructuur als decoratieve laag ongewijzigd.
        innerWalls: cloneWalls(s.innerWalls),
        sponning: !s.profile.sponning && !s.sponning.depth && !s.sponning.width ? null : { ...s.sponning },
      };
    },
  };
}

export const profileEditor = createProfileEditorStore();

// Derived stores for convenience
export const editorVertices = derived(profileEditor, ($s) => $s.vertices);
export const editorInnerWalls = derived(profileEditor, ($s) => $s.innerWalls || []);
export const editorTool = derived(profileEditor, ($s) => $s.tool);
export const editorSnap = derived(profileEditor, ($s) => $s.snap);
export const editorSelectedVertex = derived(profileEditor, ($s) => $s.selectedVertex);
export const editorIsDirty = derived(profileEditor, ($s) => $s.isDirty);
export const editorProfile = derived(profileEditor, ($s) => $s.profile);
export const editorJointPlanes = derived(profileEditor, ($s) => planesOf($s.profile));

export const editorBounds = derived(profileEditor, ($s) => boundsOf($s.vertices));
export const editorDimensions = derived(profileEditor, dimensionsFor);
export const editorParametric = derived(profileEditor, isGeneratedWood);
