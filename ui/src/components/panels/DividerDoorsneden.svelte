<script>
  import { locale } from "svelte-i18n";
  import { dividerSections } from "../../stores/kozijn.js";
  import CoreDoorsnede from "./CoreDoorsnede.svelte";

  // The tussendorpels and tussenstijlen in section, those that are alike once.
  let { kozijn, open = false } = $props();
  let sections = $state([]);
  let asked = 0;
  $effect(() => {
    const id = kozijn.id, language = $locale;
    void kozijn;
    const mine = ++asked;
    dividerSections(id, language)
      .then((result) => { if (mine === asked) sections = result || []; })
      .catch(() => { if (mine === asked) sections = []; });
  });
</script>

{#each sections as given (given.title)}
  <details {open}><summary>{given.title}</summary><CoreDoorsnede {kozijn} {given} /></details>
{/each}

<style>
  details { margin-top: 8px; }
  summary { cursor: pointer; font-size: 12px; }
</style>
