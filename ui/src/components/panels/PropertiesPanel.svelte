<script>
  async function editIdentity(event,key) {
    const field=event.currentTarget;
    const value=key==="interior"?field.value==="inside":field.value.trim();
    try { await setFrameIdentity({[key]:value}); }
    catch (e) { toast.error(String(e)); }
    if ($currentKozijn) field.value=key==="interior"?($currentKozijn.interior?"inside":"outside"):$currentKozijn[key];
  }
  import {readLibrary,applySet,clone as copyDesign,commit as saveDesign} from "../../lib/editFrames.js";
  async function chooseDesign(set){
    try{
      const k=copyDesign($currentKozijn);
      applySet(k,set,$allProfiles);
      await saveDesign([k]);
    }catch(error){toast.error(String(error))}
  }
  import InsideDoor from "./InsideDoor.svelte";
  import FinishPanel from "./FinishPanel.svelte";
  import EdgeSets from "./EdgeSets.svelte";
  let page="Basis";
  $: timberOnly=!!$currentKozijn?.frame.material?.wood;
  $: pages=["Basis","Randen",...(timberOnly?["Dorpel","Sierdelen","Verbinding"]:[])];
  $: if(!pages.includes(page))page="Basis";
  import PhotoTrace from "./PhotoTrace.svelte";
  import { historicalForms, historicalContour, curveForms } from "../../lib/historicalContours.js";
  import { historicalHead } from "../../lib/ornamentDesign.js";
  import { _, locale } from "svelte-i18n";
  import { invoke } from "../../lib/tauri.js";
  import {
    currentKozijn,
    currentGeometry,
    selectedCellIndex,
    selectedMember,
    selectedTimberJoints,
    selectedLayoutLeafId,
    setKozijnLayout,
    setFrameIdentity,
    updateDimensions,
    updateCellType,
    updateCellEscape,
    updateFrameProfile,
    updateSillProfile,
    updateFrameShape,
    updateGridSizes,
    updateFrameColors,
    calculateThermal,
    updateCellSashProfile,
    updateMemberProfile,
    addFrameExtension,
    removeFrameExtension,
    updateInnerArch,
    updateSubArches,
    updateCellSashWindow,
    updateWhiplash,
  } from "../../stores/kozijn.js";
  import { gridToLayout, ensureIds, layoutToRects } from "../../lib/layout.js";
  import VakVullingPanel from "./VakVullingPanel.svelte";
  import SashRailProfiles from "./SashRailProfiles.svelte";
  import { profileSetsEnabled } from "../../stores/ui.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { toast } from "../../stores/toast.js";
  import MullionBend from "./MullionBend.svelte";
  import { PANEL_TYPE_KEYS, panelLabel, memberLabel, timberMemberType } from "../../lib/labels.js";
  import { archJointLabel, endLabel, jointMemberLabel, receiverLabel } from "../../lib/dividerJoinery.js";
  import HardwarePanel from "./HardwarePanel.svelte";
  import CoreDoorsnede from "./CoreDoorsnede.svelte";
  import HardwareSchedule from "./HardwareSchedule.svelte";
  import JointPanel from "./JointPanel.svelte";
  import GlazingPanel from "./GlazingPanel.svelte";
  import GlazingDimensions from "./GlazingDimensions.svelte";
  import DividerEndMeasure from "./DividerEndMeasure.svelte";
  import ArchEndMeasure from "./ArchEndMeasure.svelte";
  import ReceivedMortises from "./ReceivedMortises.svelte";
  import PanelFillingPanel from "./PanelFillingPanel.svelte";
  import FrameOrnamentPanel from "./FrameOrnamentPanel.svelte";
  import TrimPartsPanel from "./TrimPartsPanel.svelte";
  import EdgePanel from "./EdgePanel.svelte";
  import CarvingPanel from "./CarvingPanel.svelte";
  import OrnamentLibraryPanel from "./OrnamentLibraryPanel.svelte";
  import GlaslatPanel from "./GlaslatPanel.svelte";
  import RoedenPanel from "./RoedenPanel.svelte";
  import SupplierRouting from "./SupplierRouting.svelte";
  import ProfileSelector from "./ProfileSelector.svelte";
  import PerimeterStopPanel from "./PerimeterStopPanel.svelte";
  import ProfileCrossSection from "./ProfileCrossSection.svelte";
  import { RAL_COLORS, ralToHex } from "../../lib/ral-colors.js";
  import { resolveProfileSnapshot } from "../../lib/profileSnapshot.js";

  let editWidth = 0;
  let editHeight = 0;
  let thermalResult = null;
  // A shape without input fields. A project that carries one shows it as a
  // disabled option; it is not offered anew.
  const EXPERIMENTAL_SHAPES = ["triangle"];
  let contourText = "";
  let formPreset = "basket";
  let risePct = 44;
  $: curvePreview=$currentKozijn&&historicalContour(formPreset,$currentKozijn.frame,$currentKozijn.frame.outerHeight*risePct/100);

  $: if ($currentKozijn) {
    editWidth = $currentKozijn.frame.outerWidth;
    editHeight = $currentKozijn.frame.outerHeight;
    calculateThermal().then(r => thermalResult = r);
  }

  $: selectedCell =
    $currentKozijn && $selectedCellIndex !== null
      ? $currentKozijn.cells[$selectedCellIndex]
      : null;

  function selectedOpening(k, geom, leafId, cellIndex) {
    if (!k || !geom) return null;
    if ((k.frame.shape?.shapeType ?? "rectangular") !== "rectangular" && !geom.curvedFrame) return null;
    const index = k.layout && leafId
      ? layoutToRects(ensureIds(k.layout), geom.innerRect, geom.layoutDividerWidth ?? k.frame.frameWidth).leaves.findIndex(l => l.node.id === leafId)
      : cellIndex;
    return geom.cellRects?.find(cr => cr.cellIndex === index);
  }
  $: opening = selectedOpening($currentKozijn, $currentGeometry, $selectedLayoutLeafId, $selectedCellIndex);
  $: systemMaterial = ["pvc", "aluminum"].includes($currentKozijn?.frame.material) ? $currentKozijn.frame.material : null;
  $: woodBased = typeof $currentKozijn?.frame.material === "object" || $currentKozijn?.frame.material === "wood_aluminum";
  $: activeShape = $currentKozijn?.frame.shape?.shapeType ?? "rectangular";
  // the leaves of a folding door are alike: one says it all
  $: folding = opening?.vulling?.doorKind === "vouw";
  $: supportedShapes = woodBased
    ? ["rectangular", "arched", "round", "elliptical", "trapezoid", "arched_trapezoid", "polygon"]
    : ["rectangular"];
  $: if (activeShape === "polygon") contourText = JSON.stringify($currentKozijn?.frame.shape?.polygonPoints ?? [], null, 2);
  $: supportsStop = ["rectangular", "arched", "round", "trapezoid", "arched_trapezoid"].includes(
    $currentKozijn?.frame.shape?.shapeType ?? "rectangular"
  ) && !containsOutsideLeaf($currentKozijn?.layout);

  async function setSashWindow(meetingRailMm, upperFixed, widthMm = selectedCell?.sashWindow?.meetingRailWidthMm ?? null) {
    try {
      await updateCellSashWindow($selectedCellIndex, meetingRailMm, upperFixed, widthMm);
    } catch (error) {
      toast.warning(String(error?.message || error));
      currentKozijn.update((k) => k);
    }
  }

  async function setSubArches(on) {
    try {
      await updateSubArches(on);
    } catch (error) {
      toast.warning(String(error?.message || error));
      currentKozijn.update((k) => k);
    }
  }

  async function setWhiplash(amplitudeMm) {
    try {
      await updateWhiplash(amplitudeMm);
    } catch (error) {
      toast.warning(String(error?.message || error));
      currentKozijn.update((k) => k);
    }
  }

  async function setInnerArch(offsetMm, legs = false) {
    try {
      await updateInnerArch(offsetMm, legs);
    } catch (error) {
      toast.warning(String(error?.message || error));
      // show the value that is still in force
      currentKozijn.update((k) => k);
    }
  }

  function containsOutsideLeaf(node) {
    return node?.kind === "leaf" ? node.vulling?.type === "buiten" : node?.children?.some(c => containsOutsideLeaf(c.node));
  }
  $: timber = $currentGeometry?.curvedTimber?.find(piece => timberMemberType(piece) === $selectedMember?.type && piece.index === $selectedMember.index);
  $: dividerParts = $currentGeometry?.curvedDividerTimber?.filter(p =>
    $selectedMember?.type === (p.vertical ? "divider_v" : "divider_h") && $selectedMember.index === p.sourceIndex) ?? [];
  $: divider = dividerParts.find(p => p.pieceIndex === ($selectedMember?.pieceIndex ?? 0));
  $: incoming = $selectedTimberJoints.filter(j => j.received && j.tenon).map(j => ({
    label: jointMemberLabel($_, $currentGeometry, j.piece),
    endLabel: j.corner == null ? endLabel($_, j.piece.vertical, j.side) : archJointLabel($_, j.corner, j.kind), tenon: j.tenon,
  }));
  $: outgoing = $selectedTimberJoints.filter(j => !j.received);
  $: timberMm = new Intl.NumberFormat($locale || "nl", { maximumFractionDigits: 1 });

  function handleDimensionChange() {
    if (editWidth > 0 && editHeight > 0) {
      updateDimensions(editWidth, editHeight);
    }
  }

  function maxArchHeight(frame) {
    return Math.max(0, Math.min(frame.outerWidth / 2, frame.outerHeight - frame.frameWidth));
  }

  function changeArchHeight(input, frame) {
    const max = maxArchHeight(frame);
    if (max <= 0) return;
    const previous = frame.shape.archHeight || frame.outerWidth / 4;
    const height = Math.min(max, Math.max(Math.min(1, max), input.valueAsNumber || previous));
    input.value = String(height);
    const { shapeType, topWidth, leftAngle, rightAngle } = frame.shape;
    updateFrameShape(shapeType, height, topWidth, leftAngle, rightAngle);
  }

  $: panelTypes = Object.keys(PANEL_TYPE_KEYS).map(value => ({
    value,
    label: panelLabel($_, value),
  }));

  function handlePanelTypeChange(e) {
    if ($selectedCellIndex === null) return;
    updateCellType($selectedCellIndex, e.target.value, null);
  }

  async function handleMaterialChange(material) {
    const candidates = ($allProfiles || []).filter(p => p.material === material && (p.applicableAs || []).includes("frame"));
    const profile = candidates.find(p => p.id === $currentKozijn?.frame?.profile?.id) || candidates[0];
    if (!profile) {
      toast.warning($_('frameMaterial.noProfile', { values: { material } }));
      return;
    }
    await updateFrameProfile(profile.id, profile.name, profile.width, profile.depth,
      resolveProfileSnapshot(profile), profile.material, profile.materialSubtype);
    if (material === "pvc" || material === "aluminum") {
      const current = $currentKozijn?.frame?.shape?.shapeType;
      if (current && current !== "rectangular") {
        await updateFrameShape("rectangular", null, null, null, null);
      }
    }
  }

  function setArtNouveauContour(mirror) {
    return updateFrameShape("polygon", null, null, null, null, historicalHead($currentKozijn.frame, mirror));
  }

  function applyContourText(event) {
    try {
      const points = JSON.parse(event.currentTarget.value);
      if (!Array.isArray(points) || points.length < 3 || points.some(p => !Array.isArray(p) || p.length !== 2 || !p.every(Number.isFinite))) {
        throw new Error($_('contour.errMin'));
      }
      const { outerWidth, outerHeight } = $currentKozijn.frame;
      if (points.length > 100 || points.some(([x, y]) => x < 0 || y < 0 || x > outerWidth || y > outerHeight)) {
        throw new Error($_('contour.errRange', { values: { width: outerWidth, height: outerHeight } }));
      }
      updateFrameShape("polygon", null, null, null, null, points);
    } catch (e) {
      toast.warning($_('contour.notUpdated', { values: { reason: e.message } }));
    }
  }

  function getMemberLabel(member) {
    if (!member) return "";
    const base = memberLabel($_, member.type);
    if (member.type === "divider_v" || member.type === "divider_h") {
      return `${base} ${member.index + 1}`;
    }
    return base;
  }

  // The profile override set on this specific member, or null when the
  // member follows the default frame profile. Divider i sits between
  // division i and i+1; ofs-core stores its profile on division i+1.
  function getMemberOverride(member, kozijn) {
    if (!member || !kozijn) return null;
    const frame = kozijn.frame;
    if (member.type === "frame_top") return frame.topProfile || null;
    if (member.type === "frame_bottom") return frame.bottomProfile || null;
    if (member.type === "frame_left") return frame.leftProfile || null;
    if (member.type === "frame_right") return frame.rightProfile || null;
    if (member.type === "divider_v") {
      return !kozijn.layout && kozijn.grid.columns[member.index + 1]?.dividerProfile || null;
    }
    if (member.type === "divider_h") {
      return !kozijn.layout && kozijn.grid.rows[member.index + 1]?.dividerProfile || null;
    }
    return null;
  }

  function getMemberProfile(member) {
    if (!member || !$currentKozijn) return null;
    if (member.type === "divider_v" || member.type === "divider_h") {
      const piece = $currentGeometry?.curvedDividerTimber?.find(p =>
        p.vertical === (member.type === "divider_v") && p.sourceIndex === member.index);
      if (piece?.profile) return piece.profile;
    }
    const override = getMemberOverride(member, $currentKozijn);
    if (override) return override;
    const frame = $currentKozijn.frame;
    if (member.type === "frame_bottom" && frame.shape?.shapeType !== "round") return frame.sillProfile || frame.profile;
    return frame.profile;
  }

  // The profile the kozijn's profile set gives this member, or null.
  function getSetProfile(member, kozijn) {
    const set = $profileSetsEnabled ? kozijn?.frame?.profileSet : null;
    if (!member || !set) return null;
    return {
      frame_top: set.bovendorpelProfile,
      frame_bottom: set.onderdorpelProfile,
      frame_left: set.stijlProfile,
      frame_right: set.stijlProfile,
      divider_v: set.tussenstijlProfile,
      divider_h: set.tussendorpelProfile,
    }[member.type] || null;
  }

  function getMemberProfileFilter(member) {
    if (!member) return "frame";
    if (member.type === "frame_bottom" && $currentKozijn?.frame.shape?.shapeType !== "round") return "sill";
    if (member.type === "divider_v" || member.type === "divider_h") return "divider";
    return "frame";
  }

  function getMemberProfileDefinition(member) {
    const ref = getMemberProfile(member);
    if (!ref) return null;
    return ($allProfiles || []).find(p => p.id === ref.id) || null;
  }

  function handleMemberProfileChange(detail) {
    const member = $selectedMember;
    if (!member) return;
    const memberIndex =
      member.type === "divider_v" || member.type === "divider_h" ? member.index : null;
    updateMemberProfile(member.type, memberIndex, detail.id, detail.name, detail.width, detail.depth)
      .catch((e) => toast.error(String(e)));
  }

  // ── Frame extensions (verlengde dorpel, extra stijl, ...) ──
  const EXTENSION_TYPE_KEYS = {
    dorpel: "props.extDorpel",
    stijl: "props.extStijl",
    balk: "props.extBalk",
    neut: "props.extNeut",
    spouwlat: "props.extSpouwlat",
  };

  let newExtType = "dorpel";
  let newExtSize = 100;

  function extensionLength(ext) {
    return Math.round(Math.hypot(ext.endX - ext.startX, ext.endY - ext.startY));
  }

  async function handleAddExtension() {
    const k = $currentKozijn;
    if (!k || !(newExtSize > 0)) return;
    const vertical = newExtType === "stijl";
    const ext = {
      extensionType: newExtType,
      profile: { id: k.frame.profile.id, name: k.frame.profile.name },
      startX: 0,
      startY: 0,
      endX: vertical ? 0 : newExtSize,
      endY: vertical ? newExtSize : 0,
      memberWidth: k.frame.frameWidth,
      connectsTo: [],
    };
    try {
      await addFrameExtension(ext);
    } catch (e) {
      toast.error(String(e));
    }
  }

  function handleRemoveExtension(index) {
    removeFrameExtension(index).catch((e) => toast.error(String(e)));
  }
</script>

<div class="panel">
  {#if $currentKozijn}
    <nav class="props-tabs" aria-label="Kozijneigenschappen">
      {#each pages as tab}<button class:chosen={page===tab} onclick={()=>page=tab}>{tab}</button>{/each}
    </nav>
    {#if page==="Sierdelen"&&timberOnly}
      <div class="inset">
        <FrameOrnamentPanel kozijn={$currentKozijn}/>
        <TrimPartsPanel kozijn={$currentKozijn}/>
        <CarvingPanel kozijn={$currentKozijn}/>
        <OrnamentLibraryPanel kozijn={$currentKozijn}/>
      </div>
    {:else if page==="Randen"}
      <EdgeSets/>
      <EdgePanel kozijn={$currentKozijn}/>
    {:else if page==="Dorpel"&&timberOnly}
      {#if $currentKozijn.interior}<div class="section"><InsideDoor/></div>{/if}
      {#if !$currentKozijn.interior||!["wet","dust","open"].includes($currentKozijn.studio?.base)}
      <div class="section"><h3>Onderdorpel en neuten</h3>
        <ProfileSelector label={$_('props.sillProfile')} interior={!!$currentKozijn.interior} filter="sill" material="wood" value={$currentKozijn.frame.sillProfile} onchange={(detail)=>updateSillProfile(detail.id,detail.name)}/>
        <small>Leveranciersprofielen en bijbehorende neuten staan bij de onderste rand. Een gekozen leveranciersartikel heeft voorrang.</small>
      </div>
      <EdgePanel kozijn={$currentKozijn} initialSide={3}/>{/if}
    {:else if page==="Verbinding"&&timberOnly}
      <JointPanel/>
      <div class="section">Deuvelposities en boordieptes volgen de werkplaatsmal. Geen automatische boorvrijgave.</div>
    {:else}
    <div class="section">
      <h3>{$_('props.kozijn')}</h3>
      <div class="field">
        <label>{$_('props.name')}</label>
        <input type="text" aria-label={$_("props.name")} value={$currentKozijn.name} onchange={(e)=>editIdentity(e,"name")} onkeydown={(e)=>{if(e.key==="Enter")e.currentTarget.blur()}} />
      </div>
      <div class="field">
        <label>{$_('props.mark')}</label>
        <input type="text" aria-label={$_("props.mark")} value={$currentKozijn.mark} onchange={(e)=>editIdentity(e,"mark")} onkeydown={(e)=>{if(e.key==="Enter")e.currentTarget.blur()}} />
      </div>
      <div class="field">
        <label for="frame-use">Kozijntype</label>
        <select id="frame-use" value={$currentKozijn.interior?"inside":"outside"} onchange={(e)=>editIdentity(e,"interior")}>
          <option value="outside">Buitenkozijn</option><option value="inside">Binnenkozijn</option>
        </select>
        <small>{$currentKozijn.interior?"Aanzicht vanaf zijde A · controleer wanddikte en aanslag.":"Aanzicht vanaf de buitenzijde van het gebouw."}</small>
      </div>
      <div class="field-row">
        {#if $currentKozijn.frame.shape?.shapeType === "round"}
        <div class="field">
          <label>{$_('props.diameter')}</label>
          <input type="number" min="200" max="4000" step="any"
            value={Math.min(editWidth, editHeight)}
            onchange={(e) => {
              const diameter = e.currentTarget.valueAsNumber;
              if (diameter > 0) updateDimensions(diameter, diameter);
            }} />
        </div>
        {:else}
        <div class="field">
          <label>{$_('props.width')}</label>
          <input
            type="number"
            bind:value={editWidth}
            onchange={handleDimensionChange}
            step="10"
            min="200"
            max="6000"
          />
        </div>
        <div class="field">
          <label>{$_('props.height')}</label>
          <input
            type="number"
            bind:value={editHeight}
            onchange={handleDimensionChange}
            step="10"
            min="200"
            max="4000"
          />
        </div>
        {/if}
      </div>
      <div class="field">
        <label>{$_('props.material')}</label>
        <div class="value">{$currentKozijn.frame.material?.wood ||
          $_('material.' + ($currentKozijn.frame.material === 'wood_aluminum' ? 'woodAluminum' : $currentKozijn.frame.material))}</div>
        <div class="material-switch" role="group" aria-label={$_('frameMaterial.choose')}>
          {#each [
            { id: "wood", label: "material.wood" },
            { id: "pvc", label: "frameMaterial.pvcShort" },
            { id: "aluminum", label: "material.aluminum" },
            { id: "wood_aluminum", label: "frameMaterial.woodAluShort" },
          ] as option}
            {@const selected = option.id === "wood"
              ? typeof $currentKozijn.frame.material === "object"
              : $currentKozijn.frame.material === option.id}
            <button type="button" class:active={selected} aria-pressed={selected}
              onclick={() => handleMaterialChange(option.id)}>{$_(option.label)}</button>
          {/each}
        </div>
        {#if !woodBased}
          <p class="hint-text">{$_('frameMaterial.rectOnly')}</p>
        {/if}
      </div>
    </div>

    <div class="section">
      {#if $currentKozijn.interior&&timberOnly}<InsideDoor/>{/if}
      <h3>{$_('props.colors')}</h3>
      <div class="field">
        <label>{$_('props.inside')}</label>
        <div class="color-row">
          <span class="color-swatch" style="background: {ralToHex($currentKozijn.frame.colorInside)}"></span>
          <select
            value={$currentKozijn.frame.colorInside}
            onchange={(e) => updateFrameColors(e.target.value, $currentKozijn.frame.colorOutside)}
          >
            {#each RAL_COLORS as ral}
              <option value={ral.code}>{ral.code} — {$_(`ral.${ral.code}`, { default: ral.name })}</option>
            {/each}
          </select>
        </div>
      </div>
      <div class="field">
        <label>{$_('props.outside')}</label>
        <div class="color-row">
          <span class="color-swatch" style="background: {ralToHex($currentKozijn.frame.colorOutside)}"></span>
          <select
            value={$currentKozijn.frame.colorOutside}
            onchange={(e) => updateFrameColors($currentKozijn.frame.colorInside, e.target.value)}
          >
            {#each RAL_COLORS as ral}
              <option value={ral.code}>{ral.code} — {$_(`ral.${ral.code}`, { default: ral.name })}</option>
            {/each}
          </select>
        </div>
      </div>
      <FinishPanel/>
    </div>

    <div class="section">
      <h3>{$_('props.profiles')}</h3>
      {#if $profileSetsEnabled && $currentKozijn.frame.profileSet}
        <p class="hint-text">{$_('props.profileSet')}: {$currentKozijn.frame.profileSet.name}</p>
      {/if}
      <details><summary>Profielset toepassen</summary>
      {#each readLibrary("profileSets") as set}
      <button onclick={()=>chooseDesign(set)}>{set.name}</button>
      {:else}Maak een set in Ontwerp → Profiel editor → Samenstelling.{/each}
      </details>
      {#if woodBased}
        <small>{$currentKozijn.interior?"Berkvens Berdu RZ 200 · kies eerst één deurvak. De set heeft een open onderzijde.":"Provix bu · kies één vast glasvak of één deurvak. De set vervangt de stijlen en bepaalt de bovendorpel."}</small>
      {/if}
      {#if woodBased && !/^(berdu-|provix-)/.test($currentKozijn.frame.profile.id)}
        <small>{$currentKozijn.interior?"Binnenkozijn stomp 56×90 · wand 70 · aanslag 42×12 indicatief.":"Stijl vast glas 67×114 · principe 14.01 met waterhol en afschot voor 24 mm glas en 15 mm glaslat."} Deze profielset vervangt de vier randprofielen. Controleer de werkelijke freesmal.</small>
        {#if $currentKozijn.interior && $currentKozijn.frame.sillProfile}
          <p>Controleer de onderdorpel. De profielkeuze blijft behouden bij een typewijziging.</p>
        {/if}
      {/if}
      <ProfileSelector
        interior={!!$currentKozijn.interior}
        label={$_('props.frameProfile')}
        filter="frame"
        value={$currentKozijn.frame.profile}
        onchange={(p) => updateFrameProfile(p.id, p.name, p.width, p.depth, p.snapshot, p.material, p.materialSubtype).catch(e=>toast.error(String(e)))}
      />
      {#key JSON.stringify([$currentKozijn.id,$currentKozijn.frame.profile.id,$currentKozijn.hingeRouting])}
        <SupplierRouting k={$currentKozijn}/>
      {/key}
      {#if $currentKozijn.frame.shape?.shapeType === "round"}
        <ProfileSelector label={$_('member.lowerArc')} filter="frame"
          value={$currentKozijn.frame.bottomProfile || $currentKozijn.frame.profile}
          onchange={(p) => updateMemberProfile("frame_bottom", null, p.id, p.name, p.width, p.depth)} />
      {:else if !$currentKozijn.frame.profile.id.startsWith("berdu-rz200-")}
        <ProfileSelector
          label={$_('props.sillProfile')}
          interior={!!$currentKozijn.interior}
          filter="sill"
          systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
          value={$currentKozijn.frame.sillProfile}
          onchange={(detail) => updateSillProfile(detail.id, detail.name)}
        />
      {/if}
    </div>

    <div class="section">
      <h3>{$_('props.shape')}</h3>
      <div class="field">
        <label>{$_('props.frameShape')}</label>
        <select value={activeShape}
          onchange={(e) => updateFrameShape(e.target.value, e.target.value === "arched" || e.target.value === "arched_trapezoid" ? $currentKozijn.frame.outerWidth / 6 : null)}>
          {#if !supportedShapes.includes(activeShape)}
            <option value={activeShape} disabled>{EXPERIMENTAL_SHAPES.includes(activeShape)
              ? `${$_('props.' + activeShape)} (${$_('props.experimental')})`
              : `${activeShape} — ${$_('contour.notForMaterial')}`}</option>
          {/if}
          {#each supportedShapes as shape}
            <option value={shape}>{shape === "polygon" ? $_('contour.polygon') : $_(`props.${shape === "arched_trapezoid" ? "archedTrapezoid" : shape}`)}</option>
          {/each}
        </select>
      </div>
      {#if activeShape === "polygon"}
        <div class="field">
          <label>{$_('contour.title')}</label>
          <button type="button" class="convert-btn" onclick={() => setArtNouveauContour(false)}>{$_('contour.whiplash')}</button>
          <button type="button" class="convert-btn" onclick={() => setArtNouveauContour(true)}>{$_('contour.whiplashMirrored')}</button>
          {#key $currentKozijn.id}
            <PhotoTrace frame={$currentKozijn.frame} apply={points=>updateFrameShape("polygon",null,null,null,null,points)}/>
          {/key}
          <label for="historic-contour">{$_('contour.historic')}</label>
          <select id="historic-contour" bind:value={formPreset}>
            {#each historicalForms as [value]}<option {value}>{$_('contour.form.' + value)}</option>{/each}
            {#each curveForms as [value,name]}<option {value}>{name}</option>{/each}
          </select>
          {#if curveForms.some(c=>c[0]===formPreset)}
            <label for="curve-rise">Booghoogte {Math.round($currentKozijn.frame.outerHeight*risePct/100)} mm</label>
            <input id="curve-rise" type="range" min="10" max="90" bind:value={risePct}/>
          {/if}
          <svg viewBox={"0 0 "+$currentKozijn.frame.outerWidth+" "+$currentKozijn.frame.outerHeight} width="100%" height="125" aria-label="Buitencontour">
            <polygon points={curvePreview.map(p=>p.join(",")).join(" ")} fill="#18837b22" stroke="currentColor" vector-effect="non-scaling-stroke" stroke-width="2"/>
          </svg>
          <button type="button" class="convert-btn" onclick={() => updateFrameShape("polygon", null, null, null, null, curvePreview)}>{$_('contour.apply')}</button>
          <p class="hint-text">{$_('contour.pointsHint')}</p>
          <textarea rows="7" value={contourText} onblur={applyContourText} spellcheck="false" aria-label={$_('contour.pointsLabel')}></textarea>
        </div>
      {/if}
      {#if $currentKozijn.frame.shape?.shapeType === "arched" || $currentKozijn.frame.shape?.shapeType === "arched_trapezoid"}
        <div class="field">
          <label>{$_('props.archHeight')}</label>
          <input
            type="number"
            value={Math.min(maxArchHeight($currentKozijn.frame), $currentKozijn.frame.shape.archHeight || $currentKozijn.frame.outerWidth / 4)}
            onchange={(e) => changeArchHeight(e.currentTarget, $currentKozijn.frame)}
            min={Math.min(1, maxArchHeight($currentKozijn.frame))}
            max={maxArchHeight($currentKozijn.frame)}
            step="any"
          />
        </div>
      {/if}
      {#if $currentKozijn.frame.shape?.shapeType === "arched" && woodBased && !$currentKozijn.layout}
        <!-- Vorktracering (#17): the first transom as a small arch over each column -->
        <div class="field">
          <label style="display:flex;align-items:flex-start;gap:8px;text-transform:none;letter-spacing:0">
            <input type="checkbox" style="width:auto;flex:none;margin-top:2px" checked={!!$currentKozijn.grid.subArches}
              disabled={$currentKozijn.grid.rows.length < 2 && !$currentKozijn.grid.subArches}
              onchange={(e) => setSubArches(e.currentTarget.checked)} />
            {$_('props.subArches')}
          </label>
          {#if $currentKozijn.grid.subArches && !$currentGeometry?.innerArch?.subArches}
            <p class="hint-text">{$_('props.subArchesNotMade')}</p>
          {/if}
        </div>
        <!-- Zweepslag (#17): the mullions as an S from the sill to the head -->
        <div class="field">
          <label style="display:flex;align-items:flex-start;gap:8px;text-transform:none;letter-spacing:0">
            <input type="checkbox" style="width:auto;flex:none;margin-top:2px" checked={$currentKozijn.grid.whiplash != null}
              disabled={$currentKozijn.grid.whiplash == null && $currentKozijn.grid.columns.length < 2}
              onchange={(e) => setWhiplash(e.currentTarget.checked ? 60 : null)} />
            {$_('props.whiplash')}
          </label>
          {#if $currentKozijn.grid.whiplash != null}
            <label>{$_('props.whiplashAmplitude')}</label>
            <input type="number" min="10" step="1" value={$currentKozijn.grid.whiplash}
              onchange={(e) => setWhiplash(Number(e.currentTarget.value))} />
            {#if !$currentGeometry?.innerArch?.whiplash}<p class="hint-text">{$_('props.whiplashNotMade')}</p>{/if}
          {:else if $currentKozijn.grid.columns.length < 2}
            <p class="hint-text">{$_('props.whiplashNeeds')}</p>
          {/if}
        </div>
        <!-- Binnenboog (#17): the first transom parallel to the head -->
        <div class="field">
          <label style="display:flex;align-items:flex-start;gap:8px;text-transform:none;letter-spacing:0">
            <input type="checkbox" style="width:auto;flex:none;margin-top:2px" checked={$currentKozijn.grid.innerArchOffset != null}
              disabled={$currentKozijn.grid.rows.length < 2 && $currentKozijn.grid.innerArchOffset == null}
              onchange={(e) => setInnerArch(e.currentTarget.checked ? 120 : null, !!$currentKozijn.grid.innerArchLegs)} />
            {$_('props.innerArch')}
          </label>
          <label style="display:flex;align-items:flex-start;gap:8px;text-transform:none;letter-spacing:0">
            <input type="checkbox" style="width:auto;flex:none;margin-top:2px" checked={!!$currentKozijn.grid.innerArchLegs}
              disabled={$currentKozijn.grid.rows.length < 2}
              onchange={(e) => setInnerArch($currentKozijn.grid.innerArchOffset ?? 120, e.currentTarget.checked)} />
            {$_('props.innerArchLegs')}
          </label>
          {#if $currentKozijn.grid.rows.length < 2}
            <p class="hint-text">{$_('props.innerArchLegsNeeds')}</p>
          {/if}
          {#if $currentKozijn.grid.innerArchOffset != null}
            <label>{$_('props.innerArchOffset')}</label>
            <input type="number" min="40" step="1" value={$currentKozijn.grid.innerArchOffset}
              onchange={(e) => setInnerArch(Number(e.currentTarget.value), !!$currentKozijn.grid.innerArchLegs)} />
            {#if !$currentGeometry?.innerArch}<p class="hint-text">{$_('props.innerArchNotMade')}</p>{/if}
          {:else if $currentKozijn.grid.rows.length < 2}
            <p class="hint-text">{$_('props.innerArchNeedsTransom')}</p>
          {/if}
        </div>
      {/if}
      {#if $currentKozijn.frame.shape?.shapeType === "trapezoid" || $currentKozijn.frame.shape?.shapeType === "arched_trapezoid"}
        {@const shape = $currentKozijn.frame.shape}
        {@const shapeType = shape.shapeType}
        <div class="field-row">
          <div class="field">
            <label>{$_('props.leftAngle') || "Hoek links (°)"}</label>
            <input
              type="number"
              value={shape.leftAngle ?? 90}
              onchange={(e) => {
                const angle = parseFloat(e.target.value);
                updateFrameShape(shapeType, shape.archHeight, shape.topWidth, angle, shape.rightAngle ?? 90);
              }}
              min="45" max="90" step="1"
            />
          </div>
          <div class="field">
            <label>{$_('props.rightAngle') || "Hoek rechts (°)"}</label>
            <input
              type="number"
              value={shape.rightAngle ?? 90}
              onchange={(e) => {
                const angle = parseFloat(e.target.value);
                updateFrameShape(shapeType, shape.archHeight, shape.topWidth, shape.leftAngle ?? 90, angle);
              }}
              min="45" max="90" step="1"
            />
          </div>
        </div>
        <!-- Geen topWidth-veld: de bovenbreedte volgt uit de hoeken; het
             top_width-parameter bereikt de geometrie niet (ongebruikt in
             ofs-core geometry.rs). -->
      {/if}
    </div>

    {#if $currentKozijn.layout}
      <div class="section">
        <h3>{$_('props.gridSizes')}</h3>
        <button class="convert-btn" onclick={() => { selectedLayoutLeafId.set(null); setKozijnLayout(null); }}>
          {$_("props.backToGrid")}
        </button>
        <p class="hint-text">{$_("props.backToGridHint")}</p>
        <p class="hint-text">{$_("props.freeLayoutActiveHint")}</p>
      </div>
    {:else}
    <div class="section">
      <h3>{$_('props.gridSizes')}</h3>
      <div class="field">
        <button class="convert-btn" onclick={() => setKozijnLayout(gridToLayout($currentKozijn, $currentGeometry))}>
          {$_("props.enableFreeLayout")}
        </button>
        <p class="hint-text">{$_("props.enableFreeLayoutHint")}</p>
      </div>
      <div class="field">
        <label>{$_('props.columns')}</label>
        {#each $currentKozijn.grid.columns as col, i}
          <div class="field-row" style="margin-bottom: 4px;">
            <span class="col-label">{i + 1}</span>
            <input
              type="number"
              value={Math.round(col.size)}
              onchange={(e) => {
                const sizes = $currentKozijn.grid.columns.map(c => c.size);
                sizes[i] = parseFloat(e.target.value) || sizes[i];
                updateGridSizes(sizes, $currentKozijn.grid.rows.map(r => r.size));
              }}
              min="100"
              step="10"
            />
          </div>
        {/each}
      </div>
      <div class="field">
        <label>{$_('props.rows')}</label>
        {#each $currentKozijn.grid.rows as row, i}
          <div class="field-row" style="margin-bottom: 4px;">
            <span class="col-label">{i + 1}</span>
            <input
              type="number"
              value={Math.round(row.size)}
              onchange={(e) => {
                const sizes = $currentKozijn.grid.rows.map(r => r.size);
                sizes[i] = parseFloat(e.target.value) || sizes[i];
                updateGridSizes($currentKozijn.grid.columns.map(c => c.size), sizes);
              }}
              min="100"
              step="10"
              disabled={!!$currentGeometry?.innerArch && !$currentGeometry.innerArch.subArches && !$currentGeometry.innerArch.whiplash && (i === 0 || (i === 1 && $currentKozijn.grid.rows.length === 2))}
            />
          </div>
        {/each}
        {#if $currentGeometry?.innerArch && !$currentGeometry.innerArch.subArches && !$currentGeometry.innerArch.whiplash}
          <!-- the binnenboog sets the two lights it lies between (#17) -->
          <p class="hint-text">{$_('props.innerArchRowsHint')}</p>
        {/if}
      </div>
    </div>
    {/if}

    {#if $currentKozijn.layout && $selectedLayoutLeafId}
      <VakVullingPanel />
      <RoedenPanel visible={true} />
      <HardwareSchedule leaves={opening?.hardwareLeaves ?? []} />
    {/if}
    {#if opening?.fit && !$selectedMember}
      <GlazingDimensions fit={opening.fit} leaf={opening.secondFit && !folding ? "left" : null}
        paired={!!opening.secondFit && !opening.fit.contours?.sashOuter && !opening.fit.systemSeals}
        timber={typeof $currentKozijn.frame.material === "object" || $currentKozijn.frame.material === "wood_aluminum"} />
      {#if opening.secondFit?.sashOuter && !folding}
        <GlazingDimensions fit={opening.secondFit} leaf="right"
          timber={typeof $currentKozijn.frame.material === "object" || $currentKozijn.frame.material === "wood_aluminum"} />
      {/if}
    {/if}

    {#if $selectedMember}
      {@const memberOverride = getMemberOverride($selectedMember, $currentKozijn)}
      <div class="section">
        <h3>{$_('member.title')}</h3>
        <div class="field">
          <label>{$_('member.type')}</label>
          <div class="value">{timber?.arc ? memberLabel($_, "frame_arc", timber.profileSide) : getMemberLabel($selectedMember)}
            {#if divider && dividerParts.length > 1} · {$_("divider.partNumber", { values: { n: divider.pieceIndex + 1 } })}{/if}
          </div>
        </div>
        {#if divider}
          <div class="divider-measures">
            <div class="field"><label>{$_("production.net")}</label><div class="value">{timberMm.format(divider.netLengthMm)} mm</div></div>
            {#if divider.start.sawAllowanceMm > 0 || divider.end.sawAllowanceMm > 0}
              <p class="joint-key">{$_("divider.sawExtent")}</p>
            {/if}
            <div class="field-row">
              <div class="field"><label>{$_(divider.vertical ? "divider.top" : "divider.left")}</label><div class="value">
                <DividerEndMeasure end={divider.start} vertical={divider.vertical} receiverName={receiverLabel($_, $currentGeometry, outgoing.find(j => j.side === "start"))} />
              </div></div>
              <div class="field"><label>{$_(divider.vertical ? "divider.bottom" : "divider.right")}</label><div class="value">
                <DividerEndMeasure end={divider.end} vertical={divider.vertical} receiverName={receiverLabel($_, $currentGeometry, outgoing.find(j => j.side === "end"))} />
              </div></div>
            </div>
          </div>
        {/if}
        {#if $selectedMember.type === "divider_v" && !$currentKozijn.layout && !["pvc", "aluminum"].includes($currentKozijn.frame.material)
          && (!$currentGeometry?.innerArch || $currentGeometry.innerArch.whiplash || $currentGeometry.mullionLines?.length)}
          <MullionBend index={$selectedMember.index} />
        {/if}
        {#each $selectedTimberJoints.filter(j => j.corner != null) as joint}
          <ArchEndMeasure {joint} received={joint.received} mate={jointMemberLabel($_, $currentGeometry, joint.received ? joint.piece : joint.receiver)} />
        {/each}
        {#if incoming.length}<ReceivedMortises entries={incoming} />{/if}
        {#if $selectedTimberJoints.some(j => j.tenon)}<p class="joint-key">{$_("joinery.overlayKey")}</p>{/if}
        {#if timber?.arc}
          <div class="field-row">
            <div class="field"><label>{$_("production.outerRadius")}</label><div class="value">{timberMm.format(timber.arc.outerRadiusMm)} mm</div></div>
            <div class="field"><label>{$_("production.outerArcLength")}</label><div class="value">{timberMm.format(timber.arc.outerLengthMm)} mm</div></div>
          </div>
        {/if}
        {#if divider && $currentKozijn.layout}
          <div class="field"><label>{$_('member.profile')}</label><div class="value">{getMemberProfile($selectedMember)?.name}</div></div>
        {:else}
        <ProfileSelector
          label={$_('member.profile')}
          filter={getMemberProfileFilter($selectedMember)}
          systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
          value={getMemberProfile($selectedMember)}
          onchange={(detail) => handleMemberProfileChange(detail)}
        />
        {/if}
        {#if getSetProfile($selectedMember, $currentKozijn) && !$currentKozijn.layout
          && getSetProfile($selectedMember, $currentKozijn).id !== getMemberProfile($selectedMember)?.id}
          <p class="hint-text">{$_('props.notInProfileSet', { values: {
            set: $currentKozijn.frame.profileSet.name,
            profile: getSetProfile($selectedMember, $currentKozijn).name } })}</p>
        {/if}
        <div class="field">
          <label>{$_('props.memberOverride')}</label>
          {#if memberOverride}
            <div class="value override-value">{memberOverride.name}</div>
          {:else}
            <div class="value override-default">{$_('props.memberStandard')}</div>
          {/if}
        </div>
        {#if getMemberProfile($selectedMember)}
          {@const profileDef = getMemberProfileDefinition($selectedMember)}
          <div class="field-row">
            <div class="field">
              <label>{$_('props.width')}</label>
              <div class="value">{getMemberProfile($selectedMember)?.width || profileDef?.width || "—"}</div>
            </div>
            <div class="field">
              <label>{$_('member.depth')}</label>
              <div class="value">{getMemberProfile($selectedMember)?.depth || profileDef?.depth || "—"}</div>
            </div>
          </div>
          {#if profileDef?.sponning}
            <div class="field">
              <label>{$_('member.rebate')}</label>
              <div class="value">{profileDef.sponning.width}x{profileDef.sponning.depth}mm ({profileDef.sponning.position})</div>
            </div>
          {/if}
          {#if profileDef?.ufValue}
            <div class="field">
              <label>{$_(profileDef.ufValueBasis === "system" ? "member.systemUfValue" : "member.ufValue")}</label>
              <div class="value">{profileDef.ufValue} W/m²K</div>
            </div>
          {/if}
          {#if profileDef?.crossSection?.length > 2}
            <div class="field">
              <label>{$_('member.crossSection')}</label>
              <ProfileCrossSection
                profile={profileDef}
                crossSection={profileDef.crossSection}
                innerWalls={profileDef.innerWalls}
                sponning={profileDef.sponning}
              />
            </div>
          {/if}
        {/if}
      </div>
      {#if timber}<JointPanel />{/if}
    {:else if selectedCell && !$currentKozijn.layout}
      <!-- Cel-eigenschappen horen bij de matrix; op een vrije-indeling-kozijn
           zouden ze de onzichtbare (vestigiale) cellen muteren zonder effect. -->
      <div class="section">
        <h3>{$_('props.cell', { values: { index: $selectedCellIndex + 1 } })}</h3>
        <div class="field">
          <label>{$_('props.panelType')}</label>
          <select value={selectedCell.panelType} onchange={handlePanelTypeChange}>
            {#each panelTypes as pt}
              <option value={pt.value}>{pt.label}</option>
            {/each}
          </select>
        </div>

        {#if !["fixed_glass", "panel", "ventilation"].includes(selectedCell.panelType)}
          <label style="display:flex;align-items:center;gap:6px;font-size:12px;margin:2px 0;">
            <input type="checkbox" checked={selectedCell.isEscape || false}
              onchange={(e) => updateCellEscape($selectedCellIndex, e.target.checked)} />
            <span>{$_('props.escapeWindow')}</span>
          </label>
        {/if}

        {#if selectedCell.panelType === "sash_window"}
          <!-- Verticaal schuifraam: where its two sashes meet -->
          <div class="field">
            <label>{$_('props.meetingRail')}</label>
            <input type="number" min="1" step="1" placeholder={$_('props.meetingRailHalf')}
              value={selectedCell.sashWindow?.meetingRailMm ?? ""}
              onchange={(e) => setSashWindow(e.currentTarget.value === "" ? null : Number(e.currentTarget.value), !!selectedCell.sashWindow?.upperFixed)} />
            <label>{$_('props.meetingRailWidth')}</label>
            <input type="number" min="20" max="120" step="1" placeholder="40"
              value={selectedCell.sashWindow?.meetingRailWidthMm ?? ""}
              onchange={(e) => setSashWindow(selectedCell.sashWindow?.meetingRailMm ?? null, !!selectedCell.sashWindow?.upperFixed, e.currentTarget.value === "" ? null : Number(e.currentTarget.value))} />
            <label style="display:flex;align-items:flex-start;gap:8px;text-transform:none;letter-spacing:0">
              <input type="checkbox" style="width:auto;flex:none;margin-top:2px" checked={!!selectedCell.sashWindow?.upperFixed}
                onchange={(e) => setSashWindow(selectedCell.sashWindow?.meetingRailMm ?? null, e.currentTarget.checked)} />
              {$_('props.upperSashFixed')}
            </label>
            <p class="hint-text">{$_('props.sashWindowHint')}</p>
            <label>{$_('props.meetingRailSection')}</label>
            <CoreDoorsnede kozijn={$currentKozijn} side={4} />
          </div>
        {/if}
        {#if ["turn_tilt", "turn", "sliding", "lift_slide"].includes(selectedCell.panelType)}
          <div class="field">
            <label>{$_('props.openingDirection')}</label>
            <select value={selectedCell.openingDirection || "left"}
              onchange={(e) => updateCellType($selectedCellIndex, selectedCell.panelType, e.target.value)}>
              <option value="left">{$_('props.left')}</option>
              <option value="right">{$_('props.right')}</option>
            </select>
          </div>
        {/if}
        {#if ["turn_tilt", "turn", "tilt", "top_hung", "bottom_hung", "pivot", "sliding", "lift_slide", "sash_window"].includes(selectedCell.panelType)}
          <ProfileSelector
            label={$_(systemMaterial ? 'system.sashProfile' : 'props.sashProfile')}
            filter={systemMaterial && ["sliding", "lift_slide"].includes(selectedCell.panelType) ? "sliding_sash" : "sash"}
            inwardWindow={["turn_tilt", "turn", "tilt"].includes(selectedCell.panelType) && selectedCell.openingDirection !== "outward"}
            material={systemMaterial}
            systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
            value={selectedCell.sashProfile}
            onchange={(detail) => updateCellSashProfile($selectedCellIndex, detail.id, detail.name, detail.width, detail.depth, detail.snapshot)}
          />
          {#if selectedCell.sashProfile}
            <SashRailProfiles cell={selectedCell} cellIndex={$selectedCellIndex}
              material={systemMaterial} systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
              profileSet={$profileSetsEnabled ? $currentKozijn.frame.profileSet : null} />
            <div class="field-row">
              <div class="field">
                <label>{$_('props.sashWidth')}</label>
                <div class="value">{selectedCell.sashWidth ?? (systemMaterial ? $currentKozijn.frame.frameWidth : 69)} mm</div>
              </div>
              <div class="field">
                <label>{$_('props.sashDepth')}</label>
                <div class="value">{selectedCell.sashDepth ?? (systemMaterial ? $currentKozijn.frame.frameDepth : 90)} mm</div>
              </div>
            </div>
          {/if}
        {/if}

        {#if selectedCell.panelType === "door"}
          <div class="field">
            <label>{$_('props.openingDirection')}</label>
            <select value={selectedCell.openingDirection || "inward"}
              onchange={(e) => updateCellType($selectedCellIndex, "door", e.target.value)}>
              <option value="inward">{$_('props.inward')}</option>
              <option value="outward">{$_('props.outward')}</option>
              <option value="left">{$_('props.left')}</option>
              <option value="right">{$_('props.right')}</option>
            </select>
          </div>
          <ProfileSelector
            label={$_(systemMaterial ? 'system.doorProfile' : 'props.doorProfile')}
            filter="sash" material={systemMaterial}
            systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
            value={selectedCell.sashProfile}
            onchange={(detail) => updateCellSashProfile($selectedCellIndex, detail.id, detail.name, detail.width, detail.depth, detail.snapshot)}
          />
          {#if selectedCell.sashProfile}
            <SashRailProfiles cell={selectedCell} cellIndex={$selectedCellIndex} door={true}
              material={systemMaterial} systemProfile={systemMaterial ? $currentKozijn.frame.profile : null}
              profileSet={$profileSetsEnabled ? $currentKozijn.frame.profileSet : null} />
          {/if}
        {/if}
      </div>
      <GlazingPanel />
      <GlaslatPanel visible={true} />
      <RoedenPanel visible={true} />
      <PanelFillingPanel visible={true} />
      <HardwarePanel leaves={opening?.hardwareLeaves ?? []} />
      <JointPanel visible={true} />
    {:else}
      <div class="section hint">
        <p>{$_('props.hint')}</p>
      </div>
    {/if}

    {#if thermalResult}
      <div class="section">
        <h3>{$_('props.thermal')}</h3>
        <div class="field">
          <label>{$_('thermal.uwValue')}</label>
          <div class="value thermal-badge" class:thermal-a={thermalResult.rating === "A"} class:thermal-b={thermalResult.rating === "B"} class:thermal-c={thermalResult.rating === "C"} class:thermal-d={thermalResult.rating === "D"}>
            {thermalResult.uwValue} W/m²K
            <span class="rating">{thermalResult.rating}</span>
          </div>
        </div>
        <div class="field-row">
          <div class="field">
            <label>{$_('thermal.ufFrame')}</label>
            <div class="value">{thermalResult.ufValue}</div>
          </div>
          <div class="field">
            <label>{$_('thermal.ugGlass')}</label>
            <div class="value">{thermalResult.ugValue}</div>
          </div>
          <div class="field">
            <label>Ψg</label>
            <div class="value">{thermalResult.psiValue}</div>
          </div>
        </div>
        <div class="field-row">
          <div class="field">
            <label>{$_('thermal.glassPercent')}</label>
            <div class="value">{thermalResult.areaTotalM2 > 0 ? Math.round(thermalResult.areaGlassM2 / thermalResult.areaTotalM2 * 100) : 0}%</div>
          </div>
          <div class="field">
            <label>{$_('thermal.area')}</label>
            <div class="value">{thermalResult.areaTotalM2}</div>
          </div>
        </div>
        {#if thermalResult.barsAddition > 0}
          <div class="field">
            <label>{$_('thermal.barsAddition')}</label>
            <div class="value">+ {thermalResult.barsAddition} W/m²K</div>
          </div>
        {/if}
        {#each thermalResult.notes ?? [] as note}<p class="thermal-note">{note}</p>{/each}
      </div>
    {/if}

    <div class="section">
      <h3>{$_('props.grid')}</h3>
      <div class="field-row">
        <div class="field">
          <label>{$_('props.columnsCount')}</label>
          <div class="value">{$currentKozijn.grid.columns.length}</div>
        </div>
        <div class="field">
          <label>{$_('props.rowsCount')}</label>
          <div class="value">{$currentKozijn.grid.rows.length}</div>
        </div>
      </div>
    </div>

    {#if systemMaterial}
      {#key JSON.stringify([$currentKozijn.id, $currentKozijn.frame.perimeterStop])}
        <PerimeterStopPanel frame={$currentKozijn.frame} geometry={$currentGeometry?.perimeterStop} supported={supportsStop} />
      {/key}
    {/if}

    <div class="section">
      <h3>{$_('props.extensions')}</h3>
      {#if ($currentKozijn.extensions || []).length > 0}
        <ul class="ext-list">
          {#each $currentKozijn.extensions as ext, i}
            <li class="ext-item">
              <span class="ext-type" title={ext.profile?.name || ""}>
                {EXTENSION_TYPE_KEYS[ext.extensionType] ? $_(EXTENSION_TYPE_KEYS[ext.extensionType]) : ext.extensionType}
              </span>
              <span class="ext-size">{extensionLength(ext)} mm</span>
              <button
                class="ext-remove"
                title={$_('props.extensionRemove')}
                aria-label={$_('props.extensionRemove')}
                onclick={() => handleRemoveExtension(i)}
              >×</button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="ext-empty">{$_('props.extensionsEmpty')}</p>
      {/if}
      <div class="field-row">
        <div class="field">
          <label>{$_('props.extensionType')}</label>
          <select bind:value={newExtType}>
            {#each Object.keys(EXTENSION_TYPE_KEYS) as et}
              <option value={et}>{$_(EXTENSION_TYPE_KEYS[et])}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label>{$_('props.extensionSize')}</label>
          <input type="number" bind:value={newExtSize} min="10" max="6000" step="10" />
        </div>
      </div>
      <button class="ext-add" onclick={handleAddExtension}>
        {$_('props.extensionAdd')}
      </button>
    </div>
    {/if}
  {:else}
    <div class="empty">
      <p>{$_('props.empty')}</p>
    </div>
  {/if}
</div>

<style>
  .thermal-note { font-size: 11px; color: var(--text-secondary); margin: var(--sp-1) 0 0; }
  .props-tabs{position:sticky;top:0;z-index:4;display:flex;flex-wrap:wrap;gap:4px;padding:8px;background:var(--bg-surface);border-bottom:1px solid var(--border-color)}
  .props-tabs button{font:inherit;font-size:12px;padding:6px 8px;border-radius:4px;cursor:pointer;background:var(--bg-panel);color:var(--text-secondary)}
  .props-tabs .chosen{color:var(--text-primary);background:var(--oa-docbar);box-shadow:inset 0 -3px var(--amber);font-weight:600}
  .inset{padding:10px 12px;line-height:1.55}
  .panel :global(input:not([type=checkbox])),.panel :global(select){min-width:0;box-sizing:border-box;max-width:100%;min-height:28px}
  .panel :global(button){white-space:normal;overflow-wrap:anywhere;max-width:100%}
  .panel :global(small){display:block;line-height:1.45;margin:4px 0}
  .panel :global(.field-row > *){min-width:0}
  .panel > :global(*){flex-shrink:0;min-width:0}
  .panel :global(.side){padding-inline:10px;box-sizing:border-box}.panel{scrollbar-gutter:stable;overflow-wrap:anywhere}

  .joint-key { margin: 6px 0; font-size: 11px; color: var(--text-secondary); }
  .panel {
    width: 100%;
    height: 100%;
    background: var(--bg-surface);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }

  .section {
    padding: 10px 12px 6px;
    border-bottom: 1px solid var(--border-color, rgba(0,0,0,0.06));
  }

  .hint-text {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
    margin: 4px 0 0;
  }

  .convert-btn {
    width: 100%;
    padding: 6px 8px;
    background: var(--bg-surface-alt);
    color: var(--amber, #D97706);
    border: 1px solid var(--amber, #D97706);
    border-radius: var(--radius-sm, 4px);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    text-align: left;
  }
  .convert-btn:hover {
    background: var(--amber, #D97706);
    color: #1a1a1a;
  }

  .section h3 {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    margin: 0 0 8px 0;
    padding: 0;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    border: none;
  }

  .field {
    margin-bottom: 6px;
  }

  .field label {
    display: block;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    margin-bottom: 2px;
  }

  .field input, .field select {
    width: 100%;
    padding: 4px 6px;
    background: var(--bg-surface-alt);
    border: 1px solid var(--border-color, rgba(0,0,0,0.12));
    border-radius: 2px;
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-body);
    height: 24px;
  }

  .field input:focus, .field select:focus {
    outline: none;
    border-color: var(--amber);
  }

  .field input:disabled {
    opacity: 0.6;
    background: transparent;
    border-color: transparent;
  }

  .field-row {
    display: flex;
    gap: 6px;
    align-items: flex-start;
  }

  .field-row .field {
    flex: 1;
  }

  .col-label {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-muted);
    min-width: 14px;
    line-height: 24px;
  }

  .value {
    font-size: 12px;
    color: var(--text-primary);
    padding: 3px 0;
    line-height: 1.4;
  }

  .hint {
    color: var(--text-muted);
    font-size: 12px;
  }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 200px;
    color: var(--text-muted);
    text-align: center;
    font-size: 12px;
  }

  .color-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .color-row select {
    flex: 1;
    padding: 4px 6px;
    background: var(--bg-surface-alt);
    border: 1px solid var(--border-color, rgba(0,0,0,0.12));
    border-radius: 2px;
    color: var(--text-primary);
    font-size: 11px;
    height: 24px;
  }

  .color-row select:focus {
    outline: none;
    border-color: var(--amber);
  }

  .color-swatch {
    display: inline-block;
    width: 18px;
    height: 18px;
    border-radius: 2px;
    border: 1px solid var(--border-color, rgba(0,0,0,0.15));
    flex-shrink: 0;
  }

  .thermal-badge {
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
  }

  .rating {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    font-size: 10px;
    font-weight: 700;
    color: white;
  }

  .thermal-a .rating { background: var(--success); }
  .thermal-b .rating { background: #84CC16; }
  .thermal-c .rating { background: var(--warning); }
  .thermal-d .rating { background: var(--error); }

  .override-value {
    font-weight: 600;
  }

  .override-default {
    color: var(--text-muted);
    font-style: italic;
  }

  .ext-list {
    list-style: none;
    margin: 0 0 8px 0;
    padding: 0;
  }

  .ext-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 0;
    border-bottom: 1px solid var(--border-color, rgba(0,0,0,0.06));
    font-size: 12px;
    color: var(--text-primary);
  }

  .ext-item:last-child {
    border-bottom: none;
  }

  .ext-type {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ext-size {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
  }

  .ext-remove {
    flex-shrink: 0;
    width: 18px;
    height: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: 1px solid var(--border-color, rgba(0,0,0,0.12));
    border-radius: 2px;
    color: var(--text-muted);
    font-size: 12px;
    line-height: 1;
    cursor: pointer;
    padding: 0;
  }

  .ext-remove:hover {
    color: var(--error);
    border-color: var(--error);
  }

  .ext-empty {
    margin: 0 0 8px 0;
    font-size: 12px;
    color: var(--text-muted);
    font-style: italic;
  }

  .ext-add {
    width: 100%;
    margin-bottom: 6px;
    padding: 4px 6px;
    background: var(--bg-surface-alt);
    border: 1px solid var(--border-color, rgba(0,0,0,0.12));
    border-radius: 2px;
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-body);
    cursor: pointer;
  }

  .ext-add:hover {
    border-color: var(--amber);
    color: var(--amber);
  }

  .material-switch {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
    margin-top: 6px;
  }

  .material-switch button {
    padding: 6px 4px;
    border: var(--border-default);
    border-radius: var(--radius-sm);
    background: var(--bg-surface-alt);
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 11px;
  }

  .material-switch button.active {
    border-color: var(--amber);
    color: var(--text-primary);
    box-shadow: inset 0 0 0 1px var(--amber);
  }

  textarea {
    width: 100%;
    resize: vertical;
    padding: 6px;
    border: var(--border-default);
    border-radius: var(--radius-sm);
    background: var(--bg-surface-alt);
    color: var(--text-primary);
    font: 11px/1.45 var(--font-mono, monospace);
  }
</style>
