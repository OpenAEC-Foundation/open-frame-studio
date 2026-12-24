<script>
  import { _ } from "svelte-i18n";
  import { currentKozijn, selectedLayoutLeafId, setKozijnLayout } from "../../stores/kozijn.js";
  import CoreDoorsnede from "./CoreDoorsnede.svelte";
  import {
    ensureIds, findNode, setVulling, patchVulling,
    RAAM_OPENTYPES, DEUR_SOORTEN,
  } from "../../lib/layout.js";

  // Vulling-editor voor het geselecteerde vak van een vrije-indeling-kozijn.
  // Spiegelt de proto-tab-controls maar muteert de boom op het echte kozijn,
  // zodat vakvullingen in de hoofd-editor bewerkbaar zijn (klacht: na
  // "Toepassen" kon glas niet meer naar raam/deur/paneel worden gezet).

  let tree = $derived(ensureIds($currentKozijn?.layout ?? null));
  let leaf = $derived(tree && $selectedLayoutLeafId ? findNode(tree, $selectedLayoutLeafId) : null);
  let v = $derived(leaf && leaf.kind === "leaf" ? leaf.vulling : null);

  const isGlazed = (t) => t === "glas" || t === "raam" || t === "deur";
  const isOperable = (t) => t === "raam" || t === "deur";

  let typeValue = $derived(
    !v ? "" : v.type === "raam" ? `raam:${v.openType || "draai"}`
      : v.type === "deur" ? `deur:${v.doorKind || "enkel"}`
      : v.type
  );

  function changeType(e) {
    if (!leaf || !v) return;
    const val = e.target.value;
    // Compatibele extras (glaslat/scharnier/draairichting/beslag) overleven een
    // type-wissel — anders raakt de gebruiker zijn instellingen kwijt.
    const keep = (t) => ({
      ...(isGlazed(t) && v.glaslat != null ? { glaslat: v.glaslat } : {}),
      ...(isGlazed(t) && v.roeden != null ? { roeden: v.roeden } : {}),
      ...(isOperable(t) && v.hingeSide != null ? { hingeSide: v.hingeSide } : {}),
      ...(isOperable(t) && v.opensOutward != null ? { opensOutward: v.opensOutward } : {}),
      ...(isOperable(t) && v.hardware != null ? { hardware: v.hardware } : {}),
    });
    let nv;
    if (val.startsWith("raam:")) nv = { ...keep("raam"), type: "raam", openType: val.slice(5),
      ...(val === "raam:verticaalschuif" && v.sashWindow ? { sashWindow: v.sashWindow } : {}) };
    else if (val.startsWith("deur:")) nv = { ...keep("deur"), type: "deur", doorKind: val.slice(5) };
    else nv = { ...keep(val), type: val };
    setKozijnLayout(setVulling(tree, leaf.id, nv));
  }

  function patch(p) {
    if (leaf) setKozijnLayout(patchVulling(tree, leaf.id, p));
  }

  // The wisseldorpels of a verticaal schuifraam: an empty field is the usual
  // (halfway up, 40 wide), and nothing set leaves the vulling as it was.
  function setSashWindow(key, text) {
    const next = { ...(v.sashWindow || {}) };
    if (text === "" || !(Number(text) > 0)) delete next[key];
    else next[key] = Number(text);
    patch({ sashWindow: Object.keys(next).length ? next : undefined });
  }
</script>

{#if v}
  <div class="section">
    <h3>{$_("filling.cellFill")}</h3>
    <div class="field">
      <label for="vv-type">{$_("filling.fill")}</label>
      <select id="vv-type" value={typeValue} onchange={changeType}>
        <option value="glas">{$_("panel.fixedGlass")}</option>
        <optgroup label={$_("filling.window")}>
          {#each Object.entries(RAAM_OPENTYPES) as [k, lbl]}
            <option value={`raam:${k}`}>{$_(`layout.raam.${k}`, { default: lbl })}</option>
          {/each}
        </optgroup>
        <optgroup label={$_("panel.door")}>
          {#each Object.entries(DEUR_SOORTEN) as [k, lbl]}
            <option value={`deur:${k}`}>{$_(`layout.deur.${k}`, { default: lbl })}</option>
          {/each}
        </optgroup>
        <option value="paneel">{$_("panel.panel")}</option>
        <option value="rooster">{$_("panel.ventilation")}</option>
        <option value="buiten">{$_("filling.outsideFrame")}</option>
      </select>
    </div>
    {#if isGlazed(v.type)}
      <div class="field">
        <label for="vv-glaslat">{$_("shapeManager.validation.glazingBead")}</label>
        <select id="vv-glaslat" value={v.glaslat || "geen"}
                onchange={(e) => patch({ glaslat: e.target.value === "geen" ? null : e.target.value })}>
          <option value="geen">{$_("glazing.profileDefault")}</option>
          <option value="binnen">{$_("profileEditor.inside")}</option>
          <option value="buiten">{$_("profileEditor.outside")}</option>
        </select>
      </div>
    {/if}
    {#if v.type === "deur" && v.doorKind === "vouw"}
      <div class="field">
        <label for="vv-leaves">{$_("filling.leaves")}</label>
        <select id="vv-leaves" value={v.leaves ?? ""} onchange={(e) => patch({ leaves: e.target.value ? +e.target.value : null })}>
          <option value="">{$_("filling.leavesByWidth")}</option>
          {#each [2, 3, 4, 5, 6, 7, 8] as n}<option value={n}>{n}</option>{/each}
        </select>
      </div>
    {/if}
    {#if isOperable(v.type)}
      <div class="field">
        <label for="vv-hinge">{$_("filling.hingeSide")}</label>
        <select id="vv-hinge" value={v.hingeSide || "links"} onchange={(e) => patch({ hingeSide: e.target.value })}>
          <option value="links">{$_("props.left")}</option>
          <option value="rechts">{$_("props.right")}</option>
        </select>
      </div>
      <div class="field">
        <label for="vv-dir">{$_("filling.openingDirection")}</label>
        <select id="vv-dir" value={(v.opensOutward ?? (v.type === "raam" && v.openType === "uitzet")) ? "buiten" : "binnen"}
                onchange={(e) => patch({ opensOutward: e.target.value === "buiten" })}>
          <option value="binnen">{$_("filling.inwardOpening")}</option>
          <option value="buiten">{$_("filling.outwardOpening")}</option>
        </select>
      </div>
      <label class="check">
        <input type="checkbox" checked={v.hardware ?? ["pvc", "aluminum"].includes($currentKozijn?.frame.material)} onchange={(e) => patch({ hardware: e.target.checked })} />
        {$_("filling.hardware")}
      </label>
    {/if}
    {#if v.type === "raam" && v.openType === "verticaalschuif" && $currentKozijn}
      <div class="field">
        <label for="vv-meet">{$_("props.meetingRail")}</label>
        <input id="vv-meet" type="number" min="1" step="1" placeholder={$_("props.meetingRailHalf")}
          value={v.sashWindow?.meetingRailMm ?? ""} onchange={(e) => setSashWindow("meetingRailMm", e.currentTarget.value)} />
      </div>
      <div class="field">
        <label for="vv-meetw">{$_("props.meetingRailWidth")}</label>
        <input id="vv-meetw" type="number" min="20" max="120" step="1" placeholder="40"
          value={v.sashWindow?.meetingRailWidthMm ?? ""} onchange={(e) => setSashWindow("meetingRailWidthMm", e.currentTarget.value)} />
      </div>
      <div class="field">
        <label>{$_("props.meetingRailSection")}</label>
        <CoreDoorsnede kozijn={$currentKozijn} side={4} />
      </div>
    {/if}
  </div>
{/if}

<style>
  .section {
    padding: var(--sp-3) 0;
    border-bottom: 1px solid var(--border-color, #333);
  }
  .section h3 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    margin: 0 0 var(--sp-2) 0;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-bottom: var(--sp-2);
  }
  .field label {
    font-size: 11px;
    color: var(--text-muted);
  }
  .field select {
    padding: var(--sp-1) var(--sp-2);
    background: var(--bg-surface-alt);
    border: 1px solid var(--border-color, #333);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: 12px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    font-size: 12px;
    color: var(--text-primary);
  }
</style>
