<script>
  import { _ } from "svelte-i18n";
  import { aansluitingFindings, updateAansluiting, updateEdgeConfig } from "../../stores/kozijn.js";
  import CoreDoorsnede from "./CoreDoorsnede.svelte";
  import DividerDoorsneden from "./DividerDoorsneden.svelte";
  import AansluitDoorsnede from "./AansluitDoorsnede.svelte";
  import { memberOutline, rebateSize, withWallSide } from "../../lib/aansluitDoorsnede.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { toast } from "../../stores/toast.js";
  import {
    BUILD_KINDS, CARRIER_KINDS, DELIVERIES, FINISHES, FIXINGS, FOLIE_TYPES, INNER_LEAVES, JOINTS, LAT_KINDS, LOOD_PONDS,
    LOOD_WIDTHS, MADE_CARRIERS, MAX_LATTEN, MAX_PARTS, PART_KINDS, SEAL_PLANES, SEAL_TYPES, SPONNINGEN, SUPPLY_CLASSES,
    WATER_MATERIALS, asKind, carrierOf, carrierProblem, copyOfSide, defaultLat, defaultPart, latProblem, latProfiles,
    nameForWidth, overigOf, withProfile,
  } from "../../lib/edgeLatten.js";

  let { kozijn, initialSide=null } = $props();

  const SIDES = ["left", "right", "top", "bottom"];
  let open = $state(initialSide);
  let wallOpen = $state(false);
  let findings = $state([]);
  let sections = $derived(latProfiles($allProfiles));
  let edges = $derived(kozijn.frame.edges || []);
  let aansluiting = $derived(kozijn.frame.aansluiting || {});
  let wall = $derived(aansluiting.wall || {});
  let supply = $derived(aansluiting.supply || {});
  let raam = $derived(aansluiting.raam || {});

  // The rules are the core's; they are asked again whenever the frame changes.
  $effect(() => {
    const id = kozijn.id;
    void kozijn.frame;
    aansluitingFindings(id).then((found) => { findings = found; }).catch(() => { findings = []; });
  });

  const failed = (error) => toast.warning($_("edge.notSaved", { values: { reason: String(error?.message || error) } }));
  function resize(side, size, change) {
    const points = memberOutline(kozijn, side, $allProfiles).points;
    const next = { customRebate: true, randsponningWidth: size.width, randsponningDepth: size.depth, ...change };
    if (withWallSide(points, edges[side].randsponningType, next) === points) {
      toast.warning($_("edge.sectionNote.rebateConflict"));
      return;
    }
    save(side, next);
  }
  async function save(side, changes) {
    try {
      // the forms of older projects are let go once a side is written again
      await updateEdgeConfig(side, { ...changes, latten: undefined, spouwlat: undefined, sealType: undefined });
    } catch (error) {
      failed(error);
    }
  }
  async function saveWhole(changes) {
    try {
      await updateAansluiting(changes);
    } catch (error) {
      failed(error);
    }
  }

  const number = (event) => Number(event.currentTarget.value);
  const optional = (event) => (event.currentTarget.value === "" ? undefined : Number(event.currentTarget.value));

  function saveCarrier(side, carrier) {
    const bad = carrierProblem(carrier);
    if (bad) return toast.warning($_(bad));
    // a batten that grows past 100 mm is called what it is
    const named = carrier ? { ...carrier, kind: nameForWidth(carrier) } : null;
    return save(side, { carrier: named || undefined, overig: overigOf(edges[side]) });
  }
  const setKind = (side, kind) => saveCarrier(side, kind ? asKind(carrierOf(edges[side]), kind) : null);
  const patchCarrier = (side, values) => saveCarrier(side, { ...carrierOf(edges[side]), ...values });
  const pickSection = (side, id) =>
    saveCarrier(side, withProfile(carrierOf(edges[side]), sections.find((p) => p.id === id) || null));

  function saveOverig(side, overig) {
    const bad = overig.map(latProblem).find(Boolean);
    if (bad) return toast.warning($_(bad));
    return save(side, { carrier: carrierOf(edges[side]) || undefined, overig });
  }
  const patchLat = (side, index, values) =>
    saveOverig(side, overigOf(edges[side]).map((lat, i) => (i === index ? { ...lat, ...values } : lat)));

  const partsOf = (side) => edges[side]?.parts || [];
  const patchPart = (side, index, values) =>
    save(side, { parts: partsOf(side).map((part, i) => (i === index ? { ...part, ...values } : part)) });

  async function copyToAll(from) {
    for (const side of [0, 1, 2, 3].filter((s) => s !== from)) {
      const copy=copyOfSide(edges[from]);
      delete copy.dtsArticle;
      delete copy.sillFastener;
      if(copy.timberDetail) copy.timberDetail.measuredGaps=edges[side]?.timberDetail?.measuredGaps ?? {};
      await save(side, copy);
    }
  }

  const summary = (edge) => {
    const carrier = carrierOf(edge);
    if (!carrier) return $_("edge.noCarrier");
    const extra = overigOf(edge).length + (edge?.parts?.length || 0);
    return `${$_("edge.carrier." + carrier.kind)} ${carrier.height}×${carrier.width}${extra ? ` +${extra}` : ""}`;
  };
  const findingText = (finding) =>
    `${$_("edge.side." + SIDES[finding.side])}: ${$_("edge.finding." + finding.code, { values: { found: finding.found, limit: finding.limit } })}`;
</script>

<div class="section">
  <h3>{$_("edge.title")}</h3>

  <div class="side" hidden={initialSide===3}>
    <button class="side-head" type="button" onclick={() => (wallOpen = !wallOpen)}>
      <span class="collapse-icon" class:open={wallOpen}>&#9656;</span>
      <strong>{$_("edge.wall")}</strong>
      <small>{$_("edge.build." + (wall.build || "nieuwbouw"))}, {$_("edge.innerLeaf." + (wall.innerLeaf || "steen"))}</small>
    </button>
    {#if wallOpen}
      <div class="field-row">
        <label>{$_("edge.build")}
          <select value={wall.build || "nieuwbouw"} onchange={(e) => saveWhole({ wall: { build: e.currentTarget.value } })}>
            {#each BUILD_KINDS as kind}<option value={kind}>{$_("edge.build." + kind)}</option>{/each}
          </select>
        </label>
        <label>{$_("edge.innerLeaf")}
          <select value={wall.innerLeaf || "steen"} onchange={(e) => saveWhole({ wall: { innerLeaf: e.currentTarget.value } })}>
            {#each INNER_LEAVES as leaf}<option value={leaf}>{$_("edge.innerLeaf." + leaf)}</option>{/each}
          </select>
        </label>
      </div>
      <div class="field-row">
        <label>{$_("edge.negge")}
          <input type="number" min="-2000" value={wall.neggeMm ?? ""} onchange={(e) => saveWhole({ wall: { neggeMm: optional(e) } })} /></label>
        <label>{$_("edge.cavity")}
          <input type="number" min="0" value={wall.cavityMm ?? ""} onchange={(e) => saveWhole({ wall: { cavityMm: optional(e) } })} /></label>
        <label>{$_("edge.insulation")}
          <input type="number" min="0" value={wall.insulationMm ?? ""} onchange={(e) => saveWhole({ wall: { insulationMm: optional(e) } })} /></label>
      </div>
      <div class="field-row">
        <label>{$_("edge.outerLeafMm")}
          <input type="number" min="0" value={wall.outerLeafMm ?? ""} onchange={(e) => saveWhole({ wall: { outerLeafMm: optional(e) } })} /></label>
        <label>{$_("edge.innerLeafMm")}
          <input type="number" min="0" value={wall.innerLeafMm ?? ""} onchange={(e) => saveWhole({ wall: { innerLeafMm: optional(e) } })} /></label>
      </div>
      <label class="block">{$_("edge.airClass")}
        <input value={aansluiting.airClass || ""} maxlength="120" onchange={(e) => saveWhole({ airClass: e.currentTarget.value.trim() })} /></label>

      <p class="sub">{$_("edge.supply")}</p>
      <div class="supply">
        {#each SUPPLY_CLASSES as part}
          <label>{$_("edge.supply." + part)}
            <select value={supply[part] || "derden"} onchange={(e) => saveWhole({ supply: { [part]: e.currentTarget.value } })}>
              {#each DELIVERIES as who}<option value={who}>{$_("edge.delivery." + who)}</option>{/each}
            </select>
          </label>
        {/each}
      </div>
      <p class="hint-text">{$_("edge.supplyHint")}</p>

      <p class="sub">{$_("edge.raam")}</p>
      <label class="check">
        <input type="checkbox" checked={raam.show !== false} onchange={(e) => saveWhole({ raam: { show: e.currentTarget.checked } })} />
        {$_("edge.raamShow")}
      </label>
      <div class="field-row">
        <label>{$_("edge.clearanceOut")}
          <input type="number" min="0" step="0.1" value={raam.clearanceOutMm ?? 3.1} onchange={(e) => saveWhole({ raam: { clearanceOutMm: number(e) } })} /></label>
        <label>{$_("edge.clearanceIn")}
          <input type="number" min="0" step="0.1" value={raam.clearanceInMm ?? 4.9} onchange={(e) => saveWhole({ raam: { clearanceInMm: number(e) } })} /></label>
      </div>
      <div class="field-row">
        <label>{$_("edge.behindOutside")}
          <input type="number" min="0" step="0.1" value={raam.behindOutsideMm ?? 22} onchange={(e) => saveWhole({ raam: { behindOutsideMm: number(e) } })} /></label>
        <label>{$_("edge.insideRecess")}
          <input type="number" min="0" step="0.1" value={raam.insideRecessMm ?? 1.3} onchange={(e) => saveWhole({ raam: { insideRecessMm: number(e) } })} /></label>
      </div>
      <div class="field-row">
        <label>{$_("edge.doorBehindOutside")}
          <input type="number" min="0" step="0.1" value={raam.doorBehindOutsideMm ?? 24} onchange={(e) => saveWhole({ raam: { doorBehindOutsideMm: number(e) } })} /></label>
      </div>
      {#if kozijn.frame.material?.wood}
        <div class="field-row">
          <label>{$_("edge.sillMake")}
            <select value={aansluiting.dorpel || "hout"} onchange={(e) => saveWhole({ dorpel: e.currentTarget.value })}>
              <option value="aluminium">{$_("edge.sillMake.aluminium")}</option>
              <option value="hout">{$_("edge.sillMake.hout")}</option>
            </select>
          </label>
        </div>
        <p class="hint-text">{$_("edge.sillMake.hint")}</p>
      {/if}
      <div class="field-row">
        <label>{$_("edge.threshold")}
          <select value={aansluiting.threshold || "geen"} onchange={(e) => saveWhole({ threshold: e.currentTarget.value })}>
            <option value="geen">{$_("edge.threshold.geen")}</option>
            <option value="premax_bu">{$_("edge.threshold.premax_bu")}</option>
            <option value="premax_bi">{$_("edge.threshold.premax_bi")}</option>
            <option value="holonite">{$_("edge.threshold.holonite")}</option>
            <option value="dts">{$_("edge.threshold.dts")}</option>
          </select>
        </label>
      </div>
      <div class="field-row">
        <label>{$_("edge.doorInsideRecess")}
          <input type="number" min="0" step="0.1" value={raam.doorInsideRecessMm ?? 7} onchange={(e) => saveWhole({ raam: { doorInsideRecessMm: number(e) } })} /></label>
        {#if aansluiting.threshold === "premax_bi"}
          <label>{$_("edge.doorBiClearance")}
            <input type="number" min="0" step="0.1" value={raam.doorBiClearanceMm ?? 4} onchange={(e) => saveWhole({ raam: { doorBiClearanceMm: number(e) } })} /></label>
        {/if}
      </div>
      {#if aansluiting.threshold === "premax_bu"}
        <label class="check">
          <input type="checkbox" checked={aansluiting.manchet === true} onchange={(e) => saveWhole({ manchet: e.currentTarget.checked })} />
          {$_("edge.manchet")}
        </label>
        <div class="field-row">
          <label>{$_("edge.doorSillOut")}
            <input type="number" min="0" step="0.1" value={raam.doorSillClearanceOutMm ?? 10.2} onchange={(e) => saveWhole({ raam: { doorSillClearanceOutMm: number(e) } })} /></label>
          <label>{$_("edge.doorSillIn")}
            <input type="number" min="0" step="0.1" value={raam.doorSillClearanceInMm ?? 6.1} onchange={(e) => saveWhole({ raam: { doorSillClearanceInMm: number(e) } })} /></label>
        </div>
      {/if}
      <p class="hint-text">{$_("edge.raamHint")}</p>
    {/if}
  </div>

  {#each SIDES as name, side}
    {@const edge = edges[side]}
    {@const carrier = carrierOf(edge)}
    {@const overig = overigOf(edge)}
    {@const parts = edge?.parts || []}
    <div class="side" hidden={initialSide===3 && side!==3}>
      <button class="side-head" type="button" onclick={() => (open = open === side ? null : side)}>
        <span class="collapse-icon" class:open={open === side}>&#9656;</span>
        <strong>{$_("edge.side." + name)}</strong>
        <small>{summary(edge)}</small>
      </button>

      {#if open === side}
        {#if initialSide===3 && side===3}<AansluitDoorsnede {kozijn} {side}/>{/if}
        <p class="sub">{$_("edge.carrier")}</p>
        <div class="field-row">
          <label>{$_("edge.carrierKind")}
            <select value={carrier?.kind || ""} onchange={(e) => setKind(side, e.currentTarget.value)}>
              <option value="">{$_("edge.noCarrier")}</option>
              {#each CARRIER_KINDS as kind}<option value={kind}>{$_("edge.carrier." + kind)}</option>{/each}
            </select>
          </label>
          {#if carrier}
            <label class="wide">{$_("edge.profile")}
              <select value={carrier.profile?.id || ""} onchange={(e) => pickSection(side, e.currentTarget.value)}>
                <option value="">{$_("edge.plain")}</option>
                {#if carrier.profile && !sections.some((p) => p.id === carrier.profile.id)}
                  <option value={carrier.profile.id}>{carrier.profile.name}</option>
                {/if}
                {#each sections as profile (profile.id)}<option value={profile.id}>{profile.name}</option>{/each}
              </select>
            </label>
          {/if}
        </div>
        {#if carrier}
          <label>Dieptepositie drager vanaf buitenvlak (mm)
            <input type="number" step="0.1" min="-1000" max="1000" value={carrier.offsetMm??0} onchange={e=>patchCarrier(side,{offsetMm:number(e)})}/>
          </label>
          {@const bridge=(wall.outerLeafMm??0)+(wall.cavityMm??0)-(wall.neggeMm??0)-(carrier.offsetMm??0)}
          {#if bridge>0&&bridge<=1000&&wall.innerLeafMm}
            <button type="button" onclick={()=>patchCarrier(side,{width:bridge})}>Tot binnenblad · {+bridge.toFixed(2)} mm</button>
            <small>Overlap binnenblad {+(carrier.width-bridge).toFixed(2)} mm · controleer oplegging</small>
          {/if}
          <div class="field-row">
            <label>{$_("edge.width")}
              <input type="number" min="1" value={carrier.width} onchange={(e) => patchCarrier(side, { width: number(e) })} /></label>
            <label>{$_("edge.thickness")}
              <input type="number" min="1" value={carrier.height} onchange={(e) => patchCarrier(side, { height: number(e) })} /></label>
            {#if MADE_CARRIERS.includes(carrier.kind)}
              <label>{$_("edge.material")}
                <input value={carrier.material || ""} onchange={(e) => patchCarrier(side, { material: e.currentTarget.value.trim() })} /></label>
            {/if}
          </div>
          {#if MADE_CARRIERS.includes(carrier.kind)}
            <div class="field-row">
              <label>{$_("edge.finish")}
                <select value={carrier.finish || "gegrond"} onchange={(e) => patchCarrier(side, { finish: e.currentTarget.value })}>
                  {#each FINISHES as finish}<option value={finish}>{$_("edge.finish." + finish)}</option>{/each}
                </select>
              </label>
              <label class="wide">{$_("edge.joint")}
                <select value={carrier.joint || "vlak_verlijmd"} onchange={(e) => patchCarrier(side, { joint: e.currentTarget.value })}>
                  {#each JOINTS as joint}<option value={joint}>{$_("edge.joint." + joint)}</option>{/each}
                </select>
              </label>
            </div>
          {/if}
        {/if}
        <div class="field-row">
          <label>{$_("edge.sponning")}
            <select value={edge?.randsponningType || "vlak"} onchange={(e) => save(side, { randsponningType: e.currentTarget.value, customRebate: false })}>
              {#each SPONNINGEN as type}<option value={type}>{$_("edge.sponning." + type)}</option>{/each}
            </select>
          </label>
          <label>{$_("edge.stelruimte")}
            <input type="number" min="0" value={edge?.stelruimteMm ?? 5} onchange={(e) => save(side, { stelruimteMm: number(e) })} /></label>
          <label>{$_("edge.anchors")}
            <input type="number" min="0" value={edge?.anchorSpacingMm ?? 700} onchange={(e) => save(side, { anchorSpacingMm: number(e) })} /></label>
        </div>

        {#if ["kalksponning","renovatie"].includes(edge?.randsponningType)}
          {@const size = rebateSize(memberOutline(kozijn,side,$allProfiles).points, edge.randsponningType, edge)}
          <div class="field-row">
            <label>{$_("edge.width")}<input type="number" min="0.1" step="0.1" value={size.width}
              onchange={e => { resize(side,size,{randsponningWidth:number(e)}); e.currentTarget.value = size.width; }} /></label>
            <label>{$_("edge.cutDepth")}<input type="number" min="0.1" step="0.1" value={size.depth}
              onchange={e => { resize(side,size,{randsponningDepth:number(e)}); e.currentTarget.value = size.depth; }} /></label>
            <button type="button" disabled={!edge.customRebate} onclick={() => save(side,{customRebate:false})}>{$_("edge.standard")}</button>
          </div>
          <p class="hint-text">{$_("edge.lip")} · {edge.randsponningType === "kalksponning" ? "2 × " : ""}{size.margin} mm</p>
        {/if}
        <p class="sub">{$_("edge.water")}</p>
        <div class="field-row">
          <label>{$_("edge.waterMaterial")}
            <select value={edge?.water?.material || "dpc"} onchange={(e) => save(side, { water: { ...edge?.water, material: e.currentTarget.value } })}>
              {#each WATER_MATERIALS as material}<option value={material}>{$_("edge.water." + material)}</option>{/each}
            </select>
          </label>
          <label>{$_("edge.waterWidth")}
            <input type="number" min="0" value={edge?.water?.widthMm ?? 150} onchange={(e) => save(side, { water: { ...edge?.water, widthMm: number(e) } })} /></label>
          <label>{$_("edge.fixing")}
            <select value={edge?.water?.fixing || "geniet"} onchange={(e) => save(side, { water: { ...edge?.water, fixing: e.currentTarget.value } })}>
              {#each FIXINGS as fixing}<option value={fixing}>{$_("edge.fixing." + fixing)}</option>{/each}
            </select>
          </label>
        </div>

        <p class="sub">{$_("edge.seals")}</p>
        <div class="field-row">
          {#each SEAL_PLANES as plane}
            <label>{$_("edge.plane." + plane)}
              <select value={edge?.seals?.[plane] || "geen"} onchange={(e) => save(side, { seals: { ...edge?.seals, [plane]: e.currentTarget.value } })}>
                {#each SEAL_TYPES as type}<option value={type}>{$_("edge.seal." + type)}</option>{/each}
              </select>
            </label>
          {/each}
        </div>
        <div class="field-row">
          <label>{$_("edge.folieBinnen")}
            <select value={edge?.folieBinnen || "geen"} onchange={(e) => save(side, { folieBinnen: e.currentTarget.value })}>
              {#each FOLIE_TYPES as type}<option value={type}>{$_("edge.folie." + type)}</option>{/each}
            </select>
          </label>
          <label>{$_("edge.folieBuiten")}
            <select value={edge?.folieBuiten || "geen"} onchange={(e) => save(side, { folieBuiten: e.currentTarget.value })}>
              {#each FOLIE_TYPES as type}<option value={type}>{$_("edge.folie." + type)}</option>{/each}
            </select>
          </label>
        </div>

        <p class="sub">{$_("edge.parts")}</p>
        {#each parts as part, index}
          <div class="field-row">
            <label>{$_("edge.partKind")}
              <select value={part.kind || "overig"} onchange={(e) => patchPart(side, index, defaultPart(e.currentTarget.value))}>
                {#each PART_KINDS as kind}<option value={kind}>{$_("edge.part." + kind)}</option>{/each}
              </select>
            </label>
            {#if part.kind === "lood"}
              <label>{$_("edge.width")}
                <select value={part.widthMm} onchange={(e) => patchPart(side, index, { widthMm: number(e) })}>
                  {#each LOOD_WIDTHS as width}<option value={width}>{width}</option>{/each}
                </select>
              </label>
              <label>{$_("edge.ponds")}
                <select value={part.ponds} onchange={(e) => patchPart(side, index, { ponds: number(e) })}>
                  {#each LOOD_PONDS as ponds}<option value={ponds}>{ponds}</option>{/each}
                </select>
              </label>
            {:else}
              <label class="wide">{$_("edge.note")}
                <input value={part.note || ""} maxlength="200" onchange={(e) => patchPart(side, index, { note: e.currentTarget.value.trim() })} /></label>
            {/if}
            <button class="remove-btn" type="button" title={$_("edge.remove")} onclick={() => save(side, { parts: parts.filter((_, i) => i !== index) })}>&times;</button>
          </div>
        {/each}
        {#each overig as lat, index}
          <div class="field-row">
            <label>{$_("edge.kind")}
              <select value={lat.kind || "overig"} onchange={(e) => patchLat(side, index, { kind: e.currentTarget.value })}>
                {#if !LAT_KINDS.includes(lat.kind)}<option value={lat.kind}>{$_("edge.kind." + lat.kind)}</option>{/if}
                {#each LAT_KINDS as kind}<option value={kind}>{$_("edge.kind." + kind)}</option>{/each}
              </select>
            </label>
            <label>{$_("edge.width")}
              <input type="number" min="1" value={lat.width} onchange={(e) => patchLat(side, index, { width: number(e) })} /></label>
            <label>{$_("edge.thickness")}
              <input type="number" min="1" value={lat.height} onchange={(e) => patchLat(side, index, { height: number(e) })} /></label>
            <label>{$_("edge.material")}
              <input value={lat.material || ""} onchange={(e) => patchLat(side, index, { material: e.currentTarget.value.trim() })} /></label>
            <button class="remove-btn" type="button" title={$_("edge.remove")} onclick={() => saveOverig(side, overig.filter((_, i) => i !== index))}>&times;</button>
          </div>
        {/each}
        <CoreDoorsnede {kozijn} {side} />
        <DividerDoorsneden {kozijn} />
        {#if side!==3 || (initialSide!==3 && aansluiting.dorpel!=="aluminium")}<details><summary>Werkplaatsdetail en leveranciersprofielen</summary>
          <AansluitDoorsnede {kozijn} {side} />
        </details>{/if}
        <div class="field-row buttons">
          {#if parts.length < MAX_PARTS}
            <button class="convert-btn" type="button" onclick={() => save(side, { parts: [...parts, defaultPart(side === 3 ? "waterslag" : side === 2 ? "lood" : "overig")] })}>+ {$_("edge.addPart")}</button>
          {/if}
          {#if overig.length < MAX_LATTEN}
            <button class="convert-btn" type="button" onclick={() => saveOverig(side, [...overig, defaultLat("aftimmerlat")])}>+ {$_("edge.addLat")}</button>
          {/if}
          <button class="convert-btn" type="button" onclick={() => copyToAll(side)}>{$_("edge.copyToAll")}</button>
        </div>
      {/if}
    </div>
  {/each}

  {#if findings.length}
    <ul class="findings">
      {#each findings as finding}<li>{findingText(finding)}</li>{/each}
    </ul>
  {/if}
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
  .sub { margin: 8px 0 0; font-size: 10px; font-weight: 600; color: var(--text-secondary); }
  .field-row { display: flex; gap: 6px; align-items: end; margin-top: 4px; }
  .field-row.buttons { flex-wrap: wrap; margin-top: 8px; }
  .supply { display: grid; grid-template-columns: 1fr 1fr; gap: 4px 6px; margin-top: 4px; }
  label { flex: 1; min-width: 0; font-size: 10px; color: var(--text-secondary); }
  label.wide { flex: 2; }
  label.block { display: block; margin-top: 4px; }
  select, input {
    min-width: 0; width: 100%; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .convert-btn { padding: 5px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; white-space: nowrap; }
  .remove-btn { flex: 0 0 auto; padding: 4px 6px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 14px; line-height: 1; }
  .remove-btn:hover { color: var(--text-primary); }
  .findings { margin: 8px 0 0; padding: 6px 8px 6px 20px; border-left: 2px solid var(--amber); font-size: 10px; color: var(--text-primary); }
  .findings li { margin: 2px 0; }
  .check { display: flex; gap: 6px; align-items: center; margin-top: 4px; font-size: 11px; color: var(--text-primary); }
  .check input { width: auto; }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
