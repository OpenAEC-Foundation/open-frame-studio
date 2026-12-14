<script>
  import { _ } from "svelte-i18n";
  import { updateEdgeConfig } from "../../stores/kozijn.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { toast } from "../../stores/toast.js";
  import {
    FOLIE_TYPES, LAT_KINDS, MAX_LATTEN, SEAL_TYPES, defaultLat, latProblem, latProfiles, lattenOf, withProfile,
  } from "../../lib/edgeLatten.js";

  let { kozijn } = $props();

  const SIDES = ["left", "right", "top", "bottom"];
  const SPONNINGEN = ["haaks", "kalksponning", "renovatie", "vlak"];
  let open = $state(null);
  let battens = $derived(latProfiles($allProfiles));
  let edges = $derived(kozijn.frame.edges || []);

  async function save(side, changes) {
    try {
      await updateEdgeConfig(side, changes);
    } catch (error) {
      toast.warning($_("edge.notSaved", { values: { reason: String(error?.message || error) } }));
    }
  }

  // The whole list goes to the backend; the old single `spouwlat` is let go.
  function saveLatten(side, latten) {
    const bad = latten.map(latProblem).find(Boolean);
    if (bad) {
      toast.warning($_(bad));
      return;
    }
    return save(side, { latten, spouwlat: undefined });
  }

  const add = (side, kind) => saveLatten(side, [...lattenOf(edges[side]), defaultLat(kind)]);
  const patch = (side, index, values) =>
    saveLatten(side, lattenOf(edges[side]).map((lat, i) => (i === index ? { ...lat, ...values } : lat)));
  const remove = (side, index) => saveLatten(side, lattenOf(edges[side]).filter((_, i) => i !== index));
  const pick = (side, index, id) =>
    saveLatten(side, lattenOf(edges[side]).map((lat, i) => (i === index ? withProfile(lat, battens.find((p) => p.id === id) || null) : lat)));
  const number = (event) => Number(event.currentTarget.value);
  const summary = (edge) => {
    const latten = lattenOf(edge);
    return latten.length ? latten.map((lat) => `${$_("edge.kind." + (lat.kind || "spouwlat"))} ${lat.height}×${lat.width}`).join(" + ") : $_("edge.noLatten");
  };
</script>

<div class="section">
  <h3>{$_("edge.title")}</h3>
  {#each SIDES as name, side}
    {@const edge = edges[side]}
    {@const latten = lattenOf(edge)}
    <div class="side">
      <button class="side-head" type="button" onclick={() => (open = open === side ? null : side)}>
        <span class="collapse-icon" class:open={open === side}>&#9656;</span>
        <strong>{$_("edge.side." + name)}</strong>
        <small>{summary(edge)}</small>
      </button>

      {#if open === side}
        <div class="field-row">
          <label>{$_("edge.sponning")}
            <select value={edge?.randsponningType || "haaks"} onchange={(e) => save(side, { randsponningType: e.currentTarget.value })}>
              {#each SPONNINGEN as type}
                <option value={type}>{$_("edge.sponning." + type)}</option>
              {/each}
            </select>
          </label>
          <label>{$_("edge.seal")}
            <select value={edge?.sealType || "compriband"} onchange={(e) => save(side, { sealType: e.currentTarget.value })}>
              {#each SEAL_TYPES as type}
                <option value={type}>{$_("edge.seal." + type)}</option>
              {/each}
            </select>
          </label>
        </div>
        <div class="field-row">
          <label>{$_("edge.folieBinnen")}
            <select value={edge?.folieBinnen || "geen"} onchange={(e) => save(side, { folieBinnen: e.currentTarget.value })}>
              {#each FOLIE_TYPES as type}
                <option value={type}>{$_("edge.folie." + type)}</option>
              {/each}
            </select>
          </label>
          <label>{$_("edge.folieBuiten")}
            <select value={edge?.folieBuiten || "geen"} onchange={(e) => save(side, { folieBuiten: e.currentTarget.value })}>
              {#each FOLIE_TYPES as type}
                <option value={type}>{$_("edge.folie." + type)}</option>
              {/each}
            </select>
          </label>
        </div>

        {#each latten as lat, index}
          <div class="lat">
            <div class="field-row">
              <label>{$_("edge.kind")}
                <select value={lat.kind || "spouwlat"} onchange={(e) => patch(side, index, { kind: e.currentTarget.value })}>
                  {#each LAT_KINDS as kind}
                    <option value={kind}>{$_("edge.kind." + kind)}</option>
                  {/each}
                </select>
              </label>
              <label class="wide">{$_("edge.profile")}
                <select value={lat.profile?.id || ""} onchange={(e) => pick(side, index, e.currentTarget.value)}>
                  <option value="">{$_("edge.plain")}</option>
                  {#if lat.profile && !battens.some((p) => p.id === lat.profile.id)}
                    <option value={lat.profile.id}>{lat.profile.name}</option>
                  {/if}
                  {#each battens as profile (profile.id)}
                    <option value={profile.id}>{profile.name}</option>
                  {/each}
                </select>
              </label>
            </div>
            <div class="field-row">
              <label>{$_("edge.width")}
                <input type="number" min="1" value={lat.width} onchange={(e) => patch(side, index, { width: number(e) })} /></label>
              <label>{$_("edge.thickness")}
                <input type="number" min="1" value={lat.height} onchange={(e) => patch(side, index, { height: number(e) })} /></label>
              <label>{$_("edge.material")}
                <input value={lat.material || ""} onchange={(e) => patch(side, index, { material: e.currentTarget.value.trim() })} /></label>
            </div>
            <button class="remove-btn" type="button" onclick={() => remove(side, index)}>{$_("edge.removeLat")}</button>
          </div>
        {/each}
        {#if latten.length < MAX_LATTEN}
          <div class="field-row">
            {#each LAT_KINDS.slice(0, 2) as kind}
              <button class="convert-btn" type="button" onclick={() => add(side, kind)}>+ {$_("edge.kind." + kind)}</button>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
  {/each}
  <p class="hint-text">{$_("edge.hint")}</p>
</div>

<style>
  .section { padding: var(--sp-3) 0; border-bottom: 1px solid var(--border-color, #333); }
  h3 { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin: 0 0 var(--sp-2) 0; }
  .side { margin-top: 4px; }
  .side-head { display: flex; align-items: baseline; gap: 6px; width: 100%; padding: 3px 0; background: transparent; border: 0; color: var(--text-primary); cursor: pointer; text-align: left; font-size: 11px; }
  .side-head small { flex: 1; min-width: 0; color: var(--text-muted); font-size: 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .collapse-icon { display: inline-block; transition: transform 0.15s; font-size: 10px; color: var(--text-muted); }
  .collapse-icon.open { transform: rotate(90deg); }
  .field-row { display: flex; gap: 6px; align-items: end; margin-top: 4px; }
  label { flex: 1; min-width: 0; font-size: 10px; color: var(--text-secondary); }
  label.wide { flex: 2; }
  select, input {
    min-width: 0; width: 100%; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .lat { margin-top: 6px; padding: 6px; border: var(--border-default); border-radius: var(--radius-sm); }
  .convert-btn { padding: 5px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; white-space: nowrap; }
  .remove-btn { margin-top: 5px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 10px; }
  .remove-btn:hover { color: var(--text-primary); }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
