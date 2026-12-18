<script>
 import CadOutline from "./CadOutline.svelte";
 import EdgeSets from "../panels/EdgeSets.svelte";
  import { _ } from "svelte-i18n";
  import ProfileLibrary from "./ProfileLibrary.svelte";
  import Assembly from "./Assembly.svelte";
  import {currentKozijn} from "../../stores/kozijn.js";
  import {invoke} from "../../lib/tauri.js";
  let assembly=null,problem="";
  async function showAssembly(tab,standalone=false){
    try{
      problem="";
      const sample=standalone||!$currentKozijn;
      assembly={tab,standalone:sample,base:sample?await invoke("profile_example"):$currentKozijn};
    }catch(e){problem=String(e)}
  }
  import ProfileCanvas from "./ProfileCanvas.svelte";
  import ProfileParams from "./ProfileParams.svelte";
  import WorkspacePanel from "../shell/WorkspacePanel.svelte";
  import ProfileToolbar from "./ProfileToolbar.svelte";
  import { profileEditor, editorProfile } from "../../stores/profileEditor.js";

  let viewportWidth = window.innerWidth;
  let openPanel = null;
  let showLibrary = true;
  let showProperties = true;
  $: compact = viewportWidth <= 760;
  $: if (!compact) openPanel = null;

  // Start met leeg nieuw profiel
  if (!$editorProfile) {
    profileEditor.newProfile();
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="profile-editor-view">
  <WorkspacePanel side="left" width={260} label={$_("profileEditor.library")} open={compact ? openPanel === "left" : showLibrary}
    ontoggle={() => { if (compact) openPanel = openPanel === "left" ? null : "left"; else showLibrary = !showLibrary; }}>
    <ProfileLibrary />
  </WorkspacePanel>

  <div class="pe-canvas-area">
    <ProfileToolbar />
    <button class="assemble" onclick={()=>showAssembly("profiel")}>Samenstelling · profielsets</button>
    {#if assembly}<Assembly {...assembly} close={()=>assembly=null}/>{/if}
    <ProfileCanvas />
  </div>

  <WorkspacePanel side="right" width={280} label={$_("workspace.properties")} open={compact ? openPanel === "right" : showProperties}
    ontoggle={() => { if (compact) openPanel = openPanel === "right" ? null : "right"; else showProperties = !showProperties; }}>
    <div class="connections">
      <strong>Samenstelling en aansluiting</strong>
      <CadOutline/>
      <button onclick={()=>showAssembly("rand")}>Spouwlat, stelkozijn en folie</button>
      <button onclick={()=>showAssembly("glas")}>Raam-, deurhout en glaslatten</button>
      <button onclick={()=>showAssembly("wand")}>Wand en voegen</button>
      <button onclick={()=>showAssembly("finish")}>Aftimmering en vensterbank</button>
      <button onclick={()=>showAssembly("profiel",true)}>Losse profielset ontwerpen</button>
      {#if problem}<p>{problem}</p>{/if}
    </div>
    <EdgeSets/>
    <ProfileParams />
  </WorkspacePanel>
</div>

<style>
 .connections{display:grid;gap:4px;padding:10px;border-bottom:1px solid var(--border-color)}
 .connections button{background:var(--bg-surface);border:1px solid var(--border-color);color:var(--text-primary);padding:6px;border-radius:4px;text-align:left;cursor:pointer}
 .connections button:hover{border-color:var(--amber)}
 .assemble{position:absolute;bottom:12px;left:8px;z-index:5;padding:8px;background:var(--bg-surface);border:1px solid var(--amber);border-radius:5px;color:var(--text-primary)}
  .profile-editor-view {
    display: flex;
    flex: 1;
    min-width: 0;
    position: relative;
    overflow: hidden;
    background: var(--bg-surface);
  }

  .pe-canvas-area {
    flex: 1;
    position: relative;
    overflow: hidden;
    background: var(--editor-bg, var(--bg-surface-alt));
  }

</style>
