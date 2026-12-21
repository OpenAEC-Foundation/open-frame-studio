<script>
  import { _ } from "svelte-i18n";
  import { tick } from "svelte";
  import { invoke } from "../../lib/tauri.js";
  import { getSetting, saveSetting } from "../../lib/settings.js";
  import { project, markDirty } from "../../stores/project.js";
  import { toast } from "../../stores/toast.js";
  import {
    DEFAULT_PRICE_TABLE, RATE_GROUPS, applicablePriceTable, checkRates, draftOf, readPriceTable,
  } from "../../lib/priceTable.js";

  /** Called once other rates apply, so the estimate can be made again. */
  export let onchange = () => {};

  let open = false;
  let busy = false;
  let invalid = [];
  let draft = {};
  // The rates of this computer live with the app settings.
  let computerTable = readPriceTable(getSetting("price_table"));

  $: applied = applicablePriceTable($project?.priceTable, computerTable);
  $: own = applied.source === "project";
  // Fill the fields again only when other rates apply, not on every change
  // of the project: what is being typed stays.
  $: appliedKey = applied.source + JSON.stringify(applied.table);
  $: refill(appliedKey);

  function refill() {
    draft = draftOf(applied.table);
    invalid = [];
  }

  /** Give the project rates of its own, or (without a table) take them away. */
  async function storeProject(table) {
    await invoke("set_project_price_table", { tableJson: table ? JSON.stringify(table) : null });
    project.update((p) => {
      if (!p) return p;
      const { priceTable, ...rest } = p;
      return table ? { ...rest, priceTable: table } : rest;
    });
    markDirty();
  }

  async function storeComputer(table) {
    await saveSetting("price_table", table);
    computerTable = table;
  }

  async function run(work, done) {
    if (busy) return;
    busy = true;
    try {
      await work();
      if (done) toast.success($_(done));
      onchange();
    } catch (e) {
      toast.error($_("rates.saveFailed") + ": " + (e?.message ?? e));
    }
    busy = false;
  }

  function save() {
    const checked = checkRates(draft);
    invalid = checked.invalid;
    if (!checked.table) {
      toast.error($_("rates.invalid"));
      return;
    }
    run(() => (own ? storeProject(checked.table) : storeComputer(checked.table)), "rates.saved");
  }

  function reset() {
    run(async () => {
      // The project keeps rates of its own, now the standard ones; the
      // computer simply has none of its own any more.
      await (own ? storeProject(readPriceTable(DEFAULT_PRICE_TABLE)) : storeComputer(null));
      refill();
    }, "rates.resetDone");
  }

  async function toggleOwn(event) {
    const box = event.currentTarget;
    const wanted = box.checked;
    // The project starts from what is on the screen, if that is valid.
    const start = checkRates(draft).table ?? applied.table;
    await run(() => storeProject(wanted ? start : null));
    // If it failed, the box shows what the project still has.
    await tick();
    box.checked = own;
  }
</script>

<div class="rates-section">
  <button class="rates-header" onclick={() => (open = !open)} aria-expanded={open}>
    <span class="chevron" class:open>&#9656;</span>
    {$_('rates.title')}
    <span class="source">{$_('rates.source.' + applied.source)}</span>
  </button>
  {#if open}
    <div class="rates-body">
      <label class="own">
        <input type="checkbox" checked={own} disabled={busy || !$project} onchange={toggleOwn} />
        <span>{$_('rates.ownRates')}</span>
      </label>
      <p class="hint">{$_(own ? 'rates.editingProject' : 'rates.editingComputer')}</p>

      {#each RATE_GROUPS as group}
        <fieldset class="group">
          <legend>{$_('rates.group.' + group.id)}</legend>
          <div class="rates-grid">
            {#each group.rates as rate}
              <label class="field">
                <span>{$_(rate.label)}</span>
                <span class="entry">
                  <input
                    type="number"
                    min="0"
                    step="0.01"
                    bind:value={draft[rate.path]}
                    class:invalid={invalid.includes(rate.path)}
                    aria-invalid={invalid.includes(rate.path)}
                  />
                  <span class="unit">{$_('rates.unit.' + rate.unit)}</span>
                </span>
              </label>
            {/each}
          </div>
        </fieldset>
      {/each}

      {#if invalid.length}
        <p class="error" role="alert">{$_('rates.invalid')}</p>
      {/if}

      <div class="rates-actions">
        <button class="reset-btn" onclick={reset} disabled={busy}>{$_('rates.reset')}</button>
        <button class="save-btn" onclick={save} disabled={busy}>{$_('rates.save')}</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .rates-section {
    background: var(--bg-surface-alt);
    border: var(--border-default);
    border-radius: var(--radius-sm);
    margin-bottom: var(--sp-4);
  }

  .rates-header {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-3) var(--sp-4);
    background: none;
    border: none;
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    text-align: left;
    cursor: default;
  }

  .source {
    margin-left: auto;
    font-size: 11px;
    font-weight: 400;
    text-transform: none;
    letter-spacing: 0;
    color: var(--text-muted);
  }

  .chevron {
    display: inline-block;
    transition: transform 0.15s ease;
    color: var(--text-muted);
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .rates-body {
    padding: 0 var(--sp-4) var(--sp-4);
  }

  .own {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    font-size: 12px;
    color: var(--text-primary);
  }

  .hint {
    margin: var(--sp-1) 0 var(--sp-3);
    font-size: 11px;
    color: var(--text-muted);
  }

  .group {
    border: none;
    border-top: 1px solid var(--border-color, #e5e7eb);
    margin: 0 0 var(--sp-3);
    padding: var(--sp-2) 0 0;
    min-width: 0;
  }

  .group legend {
    padding: 0 var(--sp-2) 0 0;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
  }

  .rates-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: var(--sp-3);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
    min-width: 0;
  }

  .field > span:first-child {
    font-size: 11px;
    color: var(--text-muted);
  }

  .entry {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
  }

  .entry input {
    flex: 1;
    min-width: 0;
    padding: var(--sp-1) var(--sp-2);
    background: var(--bg-surface);
    border: var(--border-default);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .entry input.invalid {
    border-color: var(--oa-error, #b91c1c);
    outline: 1px solid var(--oa-error, #b91c1c);
  }

  .unit {
    flex: 0 0 64px;
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .error {
    margin: 0 0 var(--sp-3);
    font-size: 12px;
    color: var(--oa-error, #b91c1c);
  }

  .rates-actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--sp-2);
  }

  .save-btn,
  .reset-btn {
    padding: var(--sp-2) var(--sp-4);
    border-radius: var(--radius-sm);
    font-size: 12px;
    font-weight: 600;
    cursor: default;
  }

  .save-btn {
    background: var(--amber);
    color: var(--bg-surface);
    border: none;
  }

  .reset-btn {
    background: var(--bg-surface);
    color: var(--text-primary);
    border: var(--border-default);
  }

  .save-btn:disabled,
  .reset-btn:disabled {
    opacity: 0.6;
  }
</style>
