<script>
  import { _ } from "svelte-i18n";
  import { currentGeometry, currentKozijn, updateCornerJoints, updateFreeCorner, updateSashJoint } from "../../stores/kozijn.js";
  import { archJointLabel, ringSeamCorners } from "../../lib/dividerJoinery.js";

  let { visible = true } = $props();
  let shape = $derived($currentKozijn?.frame.shape?.shapeType);
  let round = $derived(shape === "round");
  let system = $derived(["pvc", "aluminum"].includes($currentKozijn?.frame.material));
  let arched = $derived(shape === "arched" || shape === "arched_trapezoid");
  // Finger joints need two straight members meeting at 90° (WinMaster ADR-0018).
  let fingerFrame = $derived(!system && (!shape || shape === "rectangular"));

  const CORNER_KEYS = ["joint.corner.topLeft", "joint.corner.topRight", "joint.corner.bottomLeft", "joint.corner.bottomRight"];

  const JOINT_TYPES = [
    { value: "pen_slis", labelKey: "joint.penSlis" },
    { value: "verstek", labelKey: "joint.miter45" },
    { value: "contramal", labelKey: "joint.contramal" },
    { value: "stomp", labelKey: "joint.butt" },
    { value: "finger", labelKey: "joint.finger.name" },
  ];

  // Options may carry a translation key (labelKey) or a plain label.
  const optionLabel = (option) => option.labelKey ? $_(option.labelKey) : option.label;

  const FINGER_FIELDS = [
    { key: "tenonShoulderMm", label: "joint.finger.tenonShoulder" },
    { key: "throughShoulderMm", label: "joint.finger.throughShoulder" },
    { key: "endDeductionMm", label: "joint.finger.endDeduction" },
  ];

  const OPERABLE = new Set(["turn_tilt", "turn", "tilt", "door", "top_hung", "bottom_hung", "pivot"]);
  let timberSashes = $derived(!system && ($currentKozijn?.cells ?? []).some(c => OPERABLE.has(c.panelType)));
  let sashJoint = $derived($currentKozijn?.frame.sashJoint ?? null);

  /** Defaults when the joint type changes: angle, pen length and finger numbers. */
  function withType(joint, jointType) {
    return {
      ...joint,
      jointType,
      angle: jointType === "verstek" ? 45 : 90,
      penLength: jointType === "pen_slis" ? 20 : 0,
      finger: jointType === "finger" ? (joint.finger ?? null) : null,
    };
  }

  function fingerValue(joint, key) {
    return joint?.finger?.[key] ?? 0;
  }

  function withFinger(joint, key, input) {
    const value = input.valueAsNumber;
    if (!Number.isFinite(value) || value < 0) {
      input.value = fingerValue(joint, key);
      return null;
    }
    return { ...joint, finger: { tenonShoulderMm: 0, throughShoulderMm: 0, endDeductionMm: 0, ...joint.finger, [key]: value } };
  }

  async function editCornerFinger(index, key, input) {
    const joints = [...getJoints()];
    const next = withFinger(joints[index], key, input);
    if (!next) return;
    joints[index] = next;
    await updateCornerJoints(joints);
  }

  async function setSashType(value) {
    if (value === "default") return updateSashJoint(null);
    const base = sashJoint ?? { jointType: "pen_slis", throughMember: "stijl", angle: 90, penLength: 20 };
    await updateSashJoint(withType(base, value));
  }

  async function setSashField(field, value) {
    await updateSashJoint({ ...sashJoint, [field]: value });
  }

  async function editSashFinger(key, input) {
    const next = withFinger(sashJoint, key, input);
    if (next) await updateSashJoint(next);
  }

  const THROUGH_TYPES = [
    { value: "stijl", labelKey: "joint.throughStile" },
    { value: "dorpel", labelKey: "joint.throughRail" },
  ];

  // a free contour, a trapezium or a triangle has as many corners as its shape
  let freeForm = $derived(["polygon", "trapezoid", "triangle"].includes(shape) && !!$currentGeometry?.curvedFrame);
  const FREE_KINDS = { pen_slis: "free_tenon", loose_tongue: "loose_tongue", finger_scarf: "finger_scarf" };
  const freeName = kind => $_("freeJoint." + FREE_KINDS[kind]);

  let indexes = $derived.by(() => {
    if (freeForm) return [];
    if (!round) return [0, 1, 2, 3];
    const frame = $currentKozijn.frame;
    const timber = m => m?.wood != null || m === "wood_aluminum";
    if (![frame.topMaterial ?? frame.material, frame.bottomMaterial ?? frame.material].every(timber)) return [];
    return ringSeamCorners($currentGeometry);
  });

  function getJoints() {
    const k = $currentKozijn;
    if (k?.frame.jointsConfigured && k.frame.cornerJoints?.length >= 4) return k.frame.cornerJoints;
    if ($currentGeometry?.cornerSettings) return $currentGeometry.cornerSettings;
    if (!k || !k.frame.cornerJoints || k.frame.cornerJoints.length < 4) {
      // Default: 4 pen/slis joints
      return Array(4).fill(null).map(() => ({
        jointType: "pen_slis",
        throughMember: "stijl",
        angle: 90,
        penLength: 20,
      }));
    }
    return k.frame.cornerJoints;
  }

  function typeLabel(type, archFoot) {
    if (type.value === "finger") return $_("joint.finger.name");
    if (type.value === "pen_slis" && (round || archFoot)) return $_("archJoint.penAndMortise");
    if (round && type.value === "stomp") return $_("ringJoint.butt");
    if (arched && type.value === "verstek") return $_("member.miter");
    return $_(type.labelKey);
  }

  function throughLabel(type, archFoot) {
    if (round) return $_(type.value === "dorpel" ? "member.lowerArc" : "member.upperArc");
    if (archFoot) return $_(type.value === "dorpel" ? "archJoint.throughArc" : "archJoint.throughStile");
    return $_(type.labelKey);
  }

  async function updateJoint(index, field, value) {
    const joints = [...getJoints()];
    joints[index] = { ...joints[index], [field]: value };

    // Auto-set angle based on joint type
    if (field === "jointType") joints[index] = withType(joints[index], value);

    await updateCornerJoints(joints);
  }

  function editPenLength(index, input, previous) {
    if (Number.isFinite(input.valueAsNumber) && input.validity.valid) {
      updateJoint(index, "penLength", input.valueAsNumber);
    } else {
      input.value = previous;
    }
  }

  /** Apply same joint type to all 4 corners at once */
  async function applyToAll(jointType) {
    const joints = getJoints().map(j => withType(j, jointType));
    await updateCornerJoints(joints);
  }
</script>

{#if visible && $currentKozijn && !(system && (round || freeForm))}
  <div class="joint-panel">
    <h3>{freeForm ? $_("freeJoint.title") : round ? $_("ringJoint.title") : $_("joint.title")}</h3>
    {#if freeForm}
      <p class="joint-note">{$_("freeJoint.hint")}</p>
      {#each $currentGeometry.freeCorners ?? [] as c (c.corner)}
        <div class="corner-config">
          <div class="corner-header">
            <span class="corner-indicator" style="background: {c.kind === 'pen_slis' ? '#22c55e' : c.kind === 'loose_tongue' ? '#3b82f6' : '#a855f7'}"></span>
            <span class="corner-name">{$_("freeJoint.corner", { values: { n: c.corner + 1 } })} · {$_("freeJoint.turn", { values: { n: Math.round(180 - c.turnDeg) } })}</span>
          </div>
          <div class="corner-fields">
            <select aria-label={$_("freeJoint.corner", { values: { n: c.corner + 1 } })} value={c.kind === c.usual ? "" : c.kind}
              onchange={(e) => updateFreeCorner(c.corner, e.currentTarget.value || null)}>
              <option value="">{$_("freeJoint.usual", { values: { joint: freeName(c.usual) } })}</option>
              {#each Object.keys(FREE_KINDS).filter(k => k !== c.usual && (k !== "pen_slis" || c.tenonPossible)) as kind}
                <option value={kind}>{freeName(kind)}</option>
              {/each}
            </select>
          </div>
        </div>
      {/each}
    {:else if round}
      <p class="joint-note">{$_("member.radialJoints")}</p>
    {:else}
    {#if arched}<p class="joint-note">{$_("member.archConnections")}</p>{/if}
    <!-- Quick apply buttons -->
    <div class="quick-apply">
      <span class="label">{$_("joint.allCorners")}</span>
      {#if !system}<button class="chip" onclick={() => applyToAll("contramal")}>{$_("joint.contramal")}</button>{/if}
      {#if !system}<button class="chip" onclick={() => applyToAll("pen_slis")}>{$_("joint.penSlis")}</button>{/if}
      <button class="chip" onclick={() => applyToAll("verstek")}>{$_("member.miter")}</button>
      <button class="chip" onclick={() => applyToAll("stomp")}>{$_("joint.butt")}</button>
      {#if fingerFrame}<button class="chip" onclick={() => applyToAll("finger")}>{$_("joint.finger.name")}</button>{/if}
    </div>
    {/if}

    {#each indexes as i (i)}
      {@const joint = getJoints()[i]}
      {@const archFoot = arched && i < 2}
      <div class="corner-config">
        <div class="corner-header">
          <span class="corner-indicator" style="background: {joint.jointType === 'pen_slis' ? '#22c55e' : joint.jointType === 'verstek' ? '#3b82f6' : joint.jointType === 'contramal' ? '#f59e0b' : joint.jointType === 'finger' ? '#a855f7' : '#ef4444'}"></span>
          <span class="corner-name">{round || archFoot ? archJointLabel($_, i, round ? "ring_seam" : "springing") : $_(CORNER_KEYS[i])}</span>
        </div>
        <div class="corner-fields">
          <select
            aria-label={$_("archJoint.type")}
            value={round && joint.jointType !== "pen_slis" ? "stomp" : joint.jointType}
            onchange={(e) => updateJoint(i, "jointType", e.target.value)}
          >
            {#each JOINT_TYPES.filter(t => round ? ["pen_slis", "stomp"].includes(t.value) :
              !system || ["verstek", "stomp", joint.jointType].includes(t.value)) as jt}
              {#if jt.value !== "finger" || fingerFrame || joint.jointType === "finger"}
              <option value={jt.value}>{typeLabel(jt, archFoot)}</option>
              {/if}
            {/each}
          </select>
          {#if (!round || joint.jointType === "pen_slis") && !(system && joint.jointType === "verstek")}
          {#if round}<label for={`ring-donor-${i}`}>{$_("archJoint.tenonOn")}</label>{/if}
          <select id={round ? `ring-donor-${i}` : undefined}
            aria-label={$_(round ? "archJoint.tenonOn" : "archJoint.through")}
            value={joint.throughMember}
            onchange={(e) => updateJoint(i, "throughMember", e.target.value)}
          >
            {#each THROUGH_TYPES as tt}
              <option value={tt.value}>{throughLabel(tt, archFoot)}</option>
            {/each}
          </select>
          {/if}
          {#if joint.jointType === "pen_slis"}
            <div class="pen-length">
              <label for={`joint-length-${i}`}>{$_("joinery.tenonLength")}</label>
              <input
                id={`joint-length-${i}`}
                type="number"
                value={joint.penLength}
                onchange={(e) => editPenLength(i, e.target, joint.penLength)}
                min="10" max="50" step="any"
              />
              <span class="unit">mm</span>
            </div>
          {/if}
          {#if joint.jointType === "finger"}
            {#each FINGER_FIELDS as field}
              <div class="pen-length">
                <label for={`finger-${field.key}-${i}`}>{$_(field.label)}</label>
                <input id={`finger-${field.key}-${i}`} type="number" min="0" step="any"
                  value={fingerValue(joint, field.key)}
                  onchange={(e) => editCornerFinger(i, field.key, e.target)} />
                <span class="unit">mm</span>
              </div>
            {/each}
          {/if}
        </div>
      </div>
    {/each}

    {#if timberSashes}
      <h3 class="sash-title">{$_("joint.sash.title")}</h3>
      <div class="corner-config" data-testid="sash-joint">
        <div class="corner-fields">
          <select aria-label={$_("joint.sash.type")} value={sashJoint?.jointType ?? "default"}
            onchange={(e) => setSashType(e.target.value)}>
            <option value="default">{$_("joint.sash.default")}</option>
            {#each JOINT_TYPES.filter(t => t.value !== "contramal") as jt}
              <option value={jt.value}>{optionLabel(jt)}</option>
            {/each}
          </select>
          {#if sashJoint && sashJoint.jointType !== "verstek"}
            <select aria-label={$_("archJoint.through")} value={sashJoint.throughMember}
              onchange={(e) => setSashField("throughMember", e.target.value)}>
              {#each THROUGH_TYPES as tt}<option value={tt.value}>{optionLabel(tt)}</option>{/each}
            </select>
          {/if}
          {#if sashJoint?.jointType === "pen_slis"}
            <div class="pen-length">
              <label for="sash-pen-length">{$_("joinery.tenonLength")}</label>
              <input id="sash-pen-length" type="number" min="10" max="50" step="any" value={sashJoint.penLength}
                onchange={(e) => Number.isFinite(e.target.valueAsNumber) && e.target.validity.valid
                  ? setSashField("penLength", e.target.valueAsNumber) : (e.target.value = sashJoint.penLength)} />
              <span class="unit">mm</span>
            </div>
          {/if}
          {#if sashJoint?.jointType === "finger"}
            {#each FINGER_FIELDS as field}
              <div class="pen-length">
                <label for={`sash-finger-${field.key}`}>{$_(field.label)}</label>
                <input id={`sash-finger-${field.key}`} type="number" min="0" step="any"
                  value={fingerValue(sashJoint, field.key)}
                  onchange={(e) => editSashFinger(field.key, e.target)} />
                <span class="unit">mm</span>
              </div>
            {/each}
          {/if}
          {#if sashJoint?.jointType === "finger"}<p class="joint-note">{$_("joint.finger.planesHint")}</p>{/if}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .joint-panel {
    padding: var(--sp-3);
  }

  .joint-note { font-size: 12px; line-height: 1.4; color: var(--text-secondary); }
  .sash-title { margin-top: var(--sp-4); }

  h3 {
    font-size: 13px;
    font-weight: 700;
    color: var(--text-primary);
    margin: 0 0 var(--sp-3);
  }

  .quick-apply {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    margin-bottom: var(--sp-3);
    flex-wrap: wrap;
  }

  .quick-apply .label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .chip {
    padding: 2px 8px;
    font-size: 10px;
    font-weight: 600;
    border: 1px solid var(--border-color, #444);
    border-radius: 10px;
    background: transparent;
    color: var(--text-secondary);
    cursor: default;
    transition: all 0.15s;
  }

  .chip:hover {
    background: var(--amber);
    color: var(--bg-surface);
    border-color: var(--amber);
  }

  .corner-config {
    margin-bottom: var(--sp-3);
    padding: var(--sp-2);
    background: var(--bg-surface-alt);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-color, #333);
  }

  .corner-header {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    margin-bottom: var(--sp-2);
  }

  .corner-indicator {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .corner-name {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .corner-fields {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
  }

  .corner-fields select {
    width: 100%;
    padding: 3px 6px;
    font-size: 11px;
    background: var(--bg-surface);
    color: var(--text-primary);
    border: 1px solid var(--border-color, #444);
    border-radius: var(--radius-sm);
  }

  .pen-length label { flex: 1; }

  .pen-length {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    font-size: 11px;
    color: var(--text-secondary);
  }

  .pen-length input {
    width: 50px;
    padding: 2px 4px;
    font-size: 11px;
    background: var(--bg-surface);
    color: var(--text-primary);
    border: 1px solid var(--border-color, #444);
    border-radius: var(--radius-sm);
    text-align: center;
  }

  .unit {
    color: var(--text-muted);
    font-size: 10px;
  }
</style>
