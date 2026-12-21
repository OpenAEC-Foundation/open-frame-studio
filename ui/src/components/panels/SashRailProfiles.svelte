<script>
  // Head and bottom rail of a sash may be articles of their own (a bottom
  // rail with a water nose); empty = the sash profile. The kozijn's profile
  // set fills them in; a rail that differs from the set is pointed out.
  import { _ } from "svelte-i18n";
  import ProfileSelector from "./ProfileSelector.svelte";
  import { updateCellSashRailProfile } from "../../stores/kozijn.js";
  import { toast } from "../../stores/toast.js";

  let { cell, cellIndex, door = false, material = null, systemProfile = null, profileSet = null } = $props();

  let rails = $derived([
    ...(door ? [] : [{ rail: "top", label: $_("props.sashTopProfile"), value: cell.sashTopProfile, set: profileSet?.raamhoutTopProfile }]),
    {
      rail: "bottom",
      label: $_(door ? "props.doorBottomProfile" : "props.sashBottomProfile"),
      value: cell.sashBottomProfile,
      set: door ? profileSet?.deurhoutBottomProfile : profileSet?.raamhoutBottomProfile,
    },
  ]);
  let setSash = $derived(door ? profileSet?.deurhoutProfile : profileSet?.raamhoutProfile);

  async function choose(rail, profile) {
    try {
      await updateCellSashRailProfile(cellIndex, rail, profile?.id, profile?.name);
    } catch (e) {
      toast.error(String(e));
    }
  }
</script>

{#each rails as r (r.rail)}
  <ProfileSelector
    label={r.label}
    filter="sash"
    {material}
    {systemProfile}
    value={r.value || null}
    noneLabel={$_("props.sameAsSash")}
    onchange={(p) => choose(r.rail, p)}
  />
  {#if profileSet && setSash?.id === cell.sashProfile?.id && (r.value?.id || null) !== (r.set?.id || null)}
    <p class="hint-text">{$_("props.notInProfileSet", { values: { set: profileSet.name, profile: r.set?.name || $_("props.sameAsSash") } })}</p>
  {/if}
{/each}

<style>
  .hint-text {
    font-size: 11px;
    color: var(--warning, var(--text-muted));
    line-height: 1.4;
    margin: -4px 0 var(--sp-3);
  }
</style>
