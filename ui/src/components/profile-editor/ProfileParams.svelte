<script>
  import { _ } from "svelte-i18n";
  import { profileEditor, editorProfile, editorBounds, editorIsDirty, editorDimensions, editorParametric, editorJointPlanes, editorVertices, stepsOffPlanes } from "../../stores/profileEditor.js";
  import FigurePanel from "./FigurePanel.svelte";
  import { invoke } from "../../lib/tauri.js";
  import { refreshCustomProfiles } from "../../stores/profiles.js";
  import { markDirty, refreshProject } from "../../stores/project.js";
  import { toast } from "../../stores/toast.js";

  let profile = $derived($editorProfile);
  let bounds = $derived($editorBounds);

  let kind=$state("draaikiep"),rw=$state(51),rh=$state(17),lip=$state(13),issue=$state("");
  const variants={draaikiep:["Draaikiep",51,17],schuif:["Schuifpui · dubbele geleiding",14,8],hefschuif:["Hefschuif · railgroeven",22,12],stomp:["Berlegno stomp",45,17],opdek:["Berlegno opdek",25.5,19.5],binnen:["Binnenbeglazing",51,17],buiten:["Buitenbeglazing",51,17],dubbel:["Dubbel / tussenstijl",40,17]};
  let sponning = $derived($profileEditor.sponning);

  function updateName(e) {
    profileEditor.updateProfile({ name: e.target.value });
  }

  function updateMaterial(e) {
    profileEditor.updateProfile({ material: e.target.value });
  }

  function updateSeries(e) {
    profileEditor.updateProfile({ series: e.target.value });
  }

  function updateUf(e) {
    profileEditor.updateProfile({ ufValue: parseFloat(e.target.value) || 0 });
  }

  function updateWidth(e) {
    const newW = parseFloat(e.target.value);
    if (newW > 0 && newW !== bounds.width) {
      if (!profileEditor.scaleToSize(newW, bounds.height)) e.target.value = bounds.width;
    }
  }

  function updateDepth(e) {
    const newH = parseFloat(e.target.value);
    if (newH > 0 && newH !== bounds.height) {
      if (!profileEditor.scaleToSize(bounds.width, newH)) e.target.value = bounds.height;
    }
  }

  function updateRebateSize(e, field) {
    const value = e.target.valueAsNumber;
    if (!Number.isFinite(value) || value < 0 || !profileEditor.updateSponning({ ...sponning, [field]: value })) {
      e.target.value = sponning[field];
    }
  }

  function updateSponningPos(e) {
    const position = e.target.value;
    const sponningType = position === "buiten" ? "buitensponning" : position === "dubbel"
      ? "dubbele_sponning" : sponning.sponningType === "draaikiep" ? "draaikiep" : "binnensponning";
    if (!profileEditor.updateSponning({ ...sponning, position, sponningType })) {
      e.target.value = sponning.position;
    }
  }

  function toggleApplicable(type) {
    const current = profile?.applicableAs || [];
    const next = current.includes(type)
      ? current.filter((t) => t !== type)
      : [...current, type];
    profileEditor.updateProfile({ applicableAs: next });
  }

  async function handleSave() {
    if (!profile?.name?.trim()) {
      toast.warning($_("profileEditor.nameRequired") || "Voer een profielnaam in.");
      return;
    }

    const data = profileEditor.getExportData();
    const id = data.id || `custom-${data.name.toLowerCase().replace(/\s+/g, "-")}-${Date.now()}`;
    const profileJson = JSON.stringify({ ...data, id });

    try {
      await invoke("add_custom_profile", { profileJson });
      markDirty();
      await refreshProject();
      await refreshCustomProfiles(true);
      toast.success($_("profileEditor.saved") || `Profiel "${data.name}" opgeslagen.`);
      profileEditor.update((s) => ({ ...s, isDirty: false, profile: { ...s.profile, id } }));
    } catch (e) {
      toast.error(($_("profileEditor.saveFailed") || "Opslaan mislukt") + ": " + e);
    }
  }

  const applicableTypes = [
    { key: "frame", labelKey: "profileEditor.applies.frame" },
    { key: "sash", labelKey: "profileEditor.applies.sash" },
    { key: "divider", labelKey: "profileEditor.applies.divider" },
    { key: "sill", labelKey: "profileEditor.applies.sill" },
    { key: "kozijn_stijl", labelKey: "profileEditor.applies.kozijnStijl" },
    { key: "bovendorpel", labelKey: "profileEditor.applies.bovendorpel" },
    { key: "onderdorpel", labelKey: "profileEditor.applies.onderdorpel" },
    { key: "tussenstijl", labelKey: "profileEditor.applies.tussenstijl" },
    // a batten for the side of a frame: it can then be picked under Randen
    { key: "spouwlat", labelKey: "profileEditor.applies.spouwlat" },
  ];
</script>

{#if profile}
<div class="params-panel">
  <div class="section">
    <div class="section-header">{$_("profileEditor.identity") || "Identiteit"}</div>
    <label class="field">
      <span class="label">{$_("profileEditor.name") || "Naam"}</span>
      <input type="text" value={profile.name} oninput={updateName}
        placeholder={$_("profileEditor.namePlaceholder") || "Profielnaam..."} />
    </label>
    <div class="field-row">
      <label class="field">
        <span class="label">{$_("profileEditor.material") || "Materiaal"}</span>
        <select value={profile.material} onchange={updateMaterial}>
          <option value="wood">{$_("material.wood")}</option>
          <option value="aluminum">{$_("material.aluminum")}</option>
          <option value="pvc">{$_("frameMaterial.pvcShort")}</option>
          <option value="wood_aluminum">{$_("status.woodAlu")}</option>
        </select>
      </label>
      <label class="field">
        <span class="label">{$_("profileEditor.series") || "Serie"}</span>
        <input type="text" value={profile.series || ""} oninput={updateSeries} placeholder={$_("profileEditor.seriesPlaceholder")} />
      </label>
    </div>
  </div>

  <div class="section">
    <div class="section-header">{$_("profileEditor.dimensions") || "Afmetingen"}</div>
    <div class="field-row">
      <label class="field">
        <span class="label">{$_("profileEditor.width") || "Breedte (mm)"}</span>
        <input type="number" value={Math.round(bounds.width * 10) / 10}
          onchange={updateWidth} min="10" step="1" />
      </label>
      <label class="field">
        <span class="label">{$_("profileEditor.depth") || "Diepte (mm)"}</span>
        <input type="number" value={Math.round(bounds.height * 10) / 10}
          onchange={updateDepth} min="10" step="1" />
      </label>
    </div>
    <div class="computed-row">
      <span>{$_("profileEditor.sightline", { values: { value: $editorDimensions.sightline } })}</span>
      <span>{$_("profileEditor.glazingRebate", { values: { value: $editorDimensions.glazingRebate } })}</span>
    </div>
  </div>

  <div class="section">
    <div class="section-header">{$_("profileEditor.sponning") || "Sponning"}</div>
    {#if $editorProfile?.material==="wood"}
    <details><summary>Sponningvorm kiezen</summary>
      <select aria-label="Sponningvorm" value={kind} onchange={e=>{kind=e.target.value;rw=variants[kind][1];rh=variants[kind][2]}}>
        {#each Object.entries(variants) as [id,v]}<option value={id}>{v[0]}</option>{/each}
      </select>
      <label>Breedte mm<input type="number" step=".1" bind:value={rw}/></label>
      <label>Hoogte mm<input type="number" step=".1" bind:value={rh}/></label>
      {#if kind==="draaikiep"}<label>Opdek mm<input type="number" bind:value={lip}/></label>{/if}
      <p>Vervangt de contour. Ontwerpmaat, controleer de beslag- en railtekening.</p>
      <button onclick={()=>issue=profileEditor.applyRebate(kind,rw,rh,lip)?"":"Maat past niet in profiel"}>Contour opbouwen</button>{issue}
    </details>
    {/if}
    {#if !$editorParametric}
      <span class="meta">{$_("profileEditor.freeformRebate")}</span>
    {/if}
    <label class="field">
      <span class="label">{$_("profileEditor.position") || "Positie"}</span>
      <select value={sponning.position} onchange={updateSponningPos}>
        <option value="buiten">{$_("profileEditor.outside") || "Buiten"}</option>
        <option value="binnen">{$_("profileEditor.inside") || "Binnen"}</option>
        <option value="midden">{$_("profileEditor.center") || "Midden"}</option>
        <option value="dubbel">{$_("profileEditor.double") || "Dubbel (voor+achter)"}</option>
      </select>
    </label>
    <div class="field-row">
      <label class="field">
        <span class="label">{$_("profileEditor.sponningWidth") || "Breedte (mm)"}</span>
        <input type="number" value={sponning.width} onchange={e => updateRebateSize(e, "width")}
          min="0" max={bounds.height} step="0.1" />
      </label>
      <label class="field">
        <span class="label">{$_("shapeManager.heightMm")}</span>
        <input type="number" value={sponning.depth} onchange={e => updateRebateSize(e, "depth")}
          min="0" max={bounds.width} step="0.1" />
      </label>
    </div>
  </div>

  <FigurePanel />

  <div class="section" data-testid="joint-plane-params">
    <div class="section-header">{$_("profileEditor.jointPlanes")}</div>
    <span class="meta">{$_("profileEditor.jointPlanesHint")}</span>
    {#each $editorJointPlanes as y, index (index + ":" + y)}
      <div class="plane-row">
        <input type="number" aria-label={$_("profileEditor.jointPlanes") + " " + (index + 1)} value={y}
          min={bounds.minY} max={bounds.maxY} step="0.05"
          onchange={(e) => profileEditor.setJointPlane(index, e.target.valueAsNumber) || (e.target.value = y)} />
        <span class="unit">mm</span>
        <button class="plane-remove" title="×" onclick={() => profileEditor.removeJointPlane(index)}>×</button>
      </div>
    {/each}
    {#if $editorJointPlanes.length && stepsOffPlanes($editorVertices, $editorJointPlanes).length}
      <span class="meta plane-warning" data-testid="joint-plane-warning">
        {$_("profileEditor.jointPlaneOffStep", { values: { steps: stepsOffPlanes($editorVertices, $editorJointPlanes).join(", ") } })}
      </span>
    {/if}
    <div class="plane-actions">
      <button class="plane-add" onclick={() => profileEditor.addJointPlane()}>+ {$_("profileEditor.addJointPlane")}</button>
      <button class="plane-add" data-testid="joint-plane-suggest" onclick={() => profileEditor.suggestJointPlanes()}>{$_("profileEditor.suggestJointPlanes")}</button>
    </div>
  </div>

  <div class="section">
    <div class="section-header">{$_("profileEditor.thermal") || "Thermisch"}</div>
    <label class="field">
      <span class="label">{profile.ufValueBasis === "system" ? $_("member.systemUfValue") : "Uf"} ({$_("profileEditor.ufUnit") || "W/m²K"})</span>
      <input type="number" value={profile.ufValue || 0} onchange={updateUf}
        min="0.5" max="5.0" step="0.1" />
    </label>
  </div>

  <div class="section">
    <div class="section-header">{$_("profileEditor.application") || "Toepassing"}</div>
    <div class="checkbox-grid">
      {#each applicableTypes as t}
        <label class="checkbox-label">
          <input type="checkbox"
            checked={(profile.applicableAs || []).includes(t.key)}
            onchange={() => toggleApplicable(t.key)} />
          <span>{$_(t.labelKey)}</span>
        </label>
      {/each}
    </div>
  </div>

  <div class="section actions">
    <button class="btn-primary" onclick={handleSave} disabled={!$editorIsDirty && !!profile.id}>
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M19 21H5a2 2 0 01-2-2V5a2 2 0 012-2h11l5 5v11a2 2 0 01-2 2z"/>
        <polyline points="17 21 17 13 7 13 7 21"/>
        <polyline points="7 3 7 8 15 8"/>
      </svg>
      {$_("profileEditor.save") || "Opslaan"}
    </button>
    <button class="btn-secondary" onclick={() => profileEditor.newProfile()}>
      {$_("profileEditor.newProfile") || "Nieuw profiel"}
    </button>
  </div>

  <div class="section vertices-info">
    <div class="section-header">{$_("profileEditor.geometry")}</div>
    <span class="meta">{$editorBounds.width ? `${Math.round(bounds.width)}×${Math.round(bounds.height)}mm` : "—"}</span>
    <span class="meta">{$editorProfile ? `${($editorProfile.crossSection || []).length || bounds.width ? "✓" : "—"} ${$_("profileEditor.vertices")}` : "—"}</span>
  </div>
</div>
{/if}

<style>
  .params-panel {
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .plane-row { display: flex; align-items: center; gap: 6px; margin: 4px 0; }
  .plane-row input { width: 80px; }
  .plane-row .unit { font-size: 11px; color: var(--text-muted); }
  .plane-remove, .plane-add {
    font-size: 11px; padding: 2px 8px; border-radius: var(--radius-sm);
    border: 1px solid var(--border-color, #444); background: transparent; color: var(--text-secondary);
  }
  .plane-add { margin-top: 4px; }
  .plane-remove:hover, .plane-add:hover { color: var(--amber); border-color: var(--amber); }

  .section {
    padding: 8px 0;
    border-bottom: 1px solid var(--border-color);
  }
  .section:last-child {
    border-bottom: none;
  }

  .section-header {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    margin-bottom: 6px;
  }

  .field {
    display: block;
    margin-bottom: 4px;
  }

  .label {
    display: block;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary, var(--text-muted));
    margin-bottom: 2px;
  }

  input, select {
    width: 100%;
    height: 26px;
    padding: 4px 6px;
    font-size: 12px;
    background: var(--bg-surface-alt);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    outline: none;
  }

  input:focus, select:focus {
    border-color: var(--amber);
    box-shadow: 0 0 0 2px rgba(217, 119, 6, 0.15);
  }

  .field-row {
    display: flex;
    gap: 6px;
  }
  .field-row .field {
    flex: 1;
  }

  .computed-row {
    display: flex;
    gap: 12px;
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 4px;
  }
  .computed-row strong {
    color: var(--text-primary);
  }

  .checkbox-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
  }

  .checkbox-label {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    color: var(--text-primary);
    cursor: pointer;
  }

  .checkbox-label input {
    width: auto;
    height: auto;
    accent-color: var(--amber);
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 10px;
  }

  .btn-primary {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px 16px;
    background: var(--amber);
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    border-radius: var(--radius-sm);
    transition: background 0.15s;
  }
  .btn-primary:hover {
    background: #c2790a;
  }
  .btn-primary:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-secondary {
    padding: 6px 12px;
    font-size: 12px;
    color: var(--text-muted);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    transition: all 0.15s;
  }
  .btn-secondary:hover {
    background: var(--bg-surface-alt);
    color: var(--text-primary);
  }

  .vertices-info {
    font-size: 11px;
  }
  .meta {
    display: block;
    color: var(--text-muted);
    font-family: "JetBrains Mono", monospace;
    font-size: 10px;
  }
  .plane-actions { display: flex; gap: 6px; flex-wrap: wrap; }
  .plane-warning { color: var(--warning, #b45309); }
</style>
