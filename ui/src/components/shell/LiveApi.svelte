<script>
  import { onMount } from "svelte";
  import { Channel } from "@tauri-apps/api/core";
  import { invoke } from "../../lib/tauri.js";
  import { FrameToolError } from "../../lib/frameTools.js";
  import { liveRequest } from "../../lib/liveTools.js";
  import { project, projectPath, isDirty, hostFileRef, markDirty, refreshProject } from "../../stores/project.js";
  import { currentKozijn, selectKozijn, refreshGeometry } from "../../stores/kozijn.js";
  import { currentVliesgevel, clearVliesgevelSelection } from "../../stores/vliesgevel.js";
  import { activeWorkspaceView } from "../../stores/ui.js";

  import { pushSnapshot } from "../../stores/history.js";
  import { toast } from "../../stores/toast.js";
  let write=false, exportIfc=false, applying=false;
  let modal, port=19762, control=false, session=null, pending=false, message="", error="", calls=0;
  let format="MCP";
  let pairing=null, remember=false, attempted=false;
  onMount(()=>{
    (async()=>{
      await invoke("live_stop");
      pairing=await invoke("live_profile");
    })().catch(e=>error=String(e));
  });
  $: linked=pairing?.profile;
  $: matches=!!linked && !$hostFileRef && linked.projectId===$project?.id && linked.path===$projectPath;
  $: if(!pending){
    if(session && (session.projectId!==$project?.id || session.path!==$projectPath)) stop();
    else if(!matches) attempted=false;
    else if(!session && !attempted) {
      attempted=true;
      ({port,control,write,exportIfc}=linked);
      remember=true;
      start(true);
    }
  }
  async function forget(){
    pending=true;
    try{
      await invoke("live_forget");
      pairing={...pairing,profile:null};
      session=null;remember=write=exportIfc=control=false;
      message="Automatisch verbinden uitgeschakeld.";
    }catch(e){error=String(e)}
    finally{pending=false}
  }
  $: config=session ? format==="MCP" ? JSON.stringify({mcpServers:{"open-frame-studio":{
    type:"http",url:session.url+"/mcp",headers:{Authorization:"Bearer "+session.token}
  }}},null,2) : format==="Codex" && session.remember ?
    '[mcp_servers.open_frame_studio]\ncommand = '+JSON.stringify(pairing.executable)+'\nargs = ["--codex-mcp"]' :
    format==="Codex" ?
    '[mcp_servers.open_frame_studio]\nurl = "'+session.url+'/mcp"\nhttp_headers = { Authorization = "Bearer '+session.token+'" }' :
    'Invoke-RestMethod -Method Post -Uri "'+session.url+'/api/frame_stand" -Headers @{ Authorization = "Bearer '+session.token+'" } -ContentType application/json -Body "{}"' : "";

  async function show(id,view){
    if(document.querySelector("dialog[open]"))throw new FrameToolError("dialoog_open");
    if($currentKozijn?.id!==id){
      clearVliesgevelSelection();
      await selectKozijn(id);
    }
    if(!session || $currentKozijn?.id!==id)throw new FrameToolError("selectie_gewijzigd");
    activeWorkspaceView.set(view==="3d"?"viewer3d":"editor");
  }
  async function apply(requestId,action,args){
    if(applying||document.querySelector("dialog[open]"))throw new FrameToolError("editor_bezet");
    const exporting=action==="frame_export_ifc";
    if(!exporting && $hostFileRef?.readOnly)throw new FrameToolError("alleen_lezen");
    applying=true;
    try{
      const result=await invoke("live_apply",{requestId,action,args});
      if(exporting){
        toast.success("API · IFC opgeslagen in Downloads/Open Frame Studio");
      }else{
        markDirty();
        if($currentKozijn?.id===result.id)pushSnapshot();
        const refreshed=await refreshProject();
        if($currentKozijn?.id===result.id && refreshed){
          currentKozijn.set(refreshed.kozijnen.find(k=>k.id===result.id));
          await refreshGeometry(result.id);
        }
        toast.success("API · "+result.mark+(result.created?" aangemaakt":" gewijzigd"));
      }
      return result;
    }catch(e){throw new FrameToolError("opdracht_mislukt",String(e))}
    finally{applying=false}
  }
  async function start(resume=false){
    pending=true; error=message=""; calls=0;
    const projectId=$project.id,path=$projectPath;
    const channel=new Channel();
    channel.onmessage=async req=>{
      if(session?.channel!==channel || projectId!==$project?.id || path!==$projectPath)return;
      calls++;
      let reply;
      try{
        reply=await liveRequest(req,{previewParts:async k=>JSON.parse(await invoke("preview_parts",{data:JSON.stringify(k)})),project:$project,dirty:$isDirty,hostFileRef:$hostFileRef,
          write:session.write&&!$hostFileRef?.readOnly?apply.bind(null,req.id):null,
          exportIfc:session.exportIfc?apply.bind(null,req.id):null,
          selectedKozijnId:$currentKozijn?.id,selectedVliesgevelId:$currentVliesgevel?.id,show:session.control?show:null});
      } catch { reply={error:"opdracht_mislukt"} }
      await invoke("live_reply",{id:req.id,reply}).catch(e=>error=String(e));
    };
    try{
      const permissions={write:write&&!$hostFileRef?.readOnly,exportIfc,control};
      const tools=await liveRequest({path:"/api/tools"},{...permissions,previewParts:true,show:control});
      const result=await invoke("live_start",{port,channel,projectId,...permissions,remember,resume,tools});
      session={...result,channel,projectId,path,remember,...permissions};
      if(remember){
        attempted=true;
        pairing={...pairing,profile:{port,projectId,path,...permissions}};
        format="Codex";
      }
    }
    catch(e){error=String(e);if(remember)toast.error("Codex starten mislukt. "+error)}
    finally{pending=false}
  }
  async function stop(){
    pending=true; message=error="";
    try{await invoke("live_stop");session=null;remember=write=exportIfc=control=false}
    catch(e){error=String(e)}
    finally{pending=false}
  }
  async function copy(value){
    try{await navigator.clipboard.writeText(value);message="Gekopieerd. Bewaar de sleutel privé."}
    catch{error="Kopiëren mislukt. Controleer de klembordtoegang."}
  }
</script>

<svelte:window onofs-api={()=>{message="";modal.showModal()}}/>
<dialog bind:this={modal} aria-label="API / MCP">
  <header><h2>API / MCP</h2><button onclick={()=>modal.close()}>Sluiten</button></header>
  <p>Verbind een lokale assistent of script met het geopende project, inclusief niet-opgeslagen wijzigingen. Bij een ander project stopt de koppeling.</p>
  <section>
    <strong>{session?"Actief · "+calls+" verzoeken":"Uitgeschakeld"}</strong>
    {#if session}
      <p>{session.url}/mcp<br/>{session.url}/api/tools</p>
      <p>{["Lezen",session.control&&"bediening",session.write&&"bewerken",session.exportIfc&&"IFC-export"].filter(Boolean).join(" · ")}</p>
      {#if session.remember}<p>Codex wordt na herstart opnieuw verbonden met dit project.</p>{/if}
      <button onclick={stop} disabled={pending}>{session.remember?"Pauzeren tot herstart":"Koppeling stoppen"}</button>
    {:else}
      <label>Lokale poort <input type="number" min="1024" max="65535" bind:value={port}/></label>
      <label><input type="checkbox" bind:checked={control}/> Selectie en 2D/3D-weergave laten bedienen</label>
      <label><input type="checkbox" disabled={!!$hostFileRef?.readOnly} bind:checked={write}/> Kozijnen aanmaken en wijzigen</label>
      <label><input type="checkbox" bind:checked={exportIfc}/> IFC opslaan in Downloads/Open Frame Studio</label>
      {#if pairing?.available}
        <label><input type="checkbox" disabled={!$projectPath||!!$hostFileRef} bind:checked={remember}/> Dit project en de gekozen rechten onthouden voor Codex</label>
        {#if !$projectPath || $hostFileRef}<p>Sla eerst een lokaal OFS-bestand op.</p>
        {:else if remember}<p>Bij het opstarten opent dit bestand automatisch. De koppeling geldt alleen voor dit pad en dit project-ID.</p>{/if}
      {/if}
      {#if write || exportIfc}<p>Een gekoppelde client mag deze opdrachten direct uitvoeren. Projectwijzigingen sla je zelf op.</p>{/if}
      <button class="primary" onclick={()=>start()} disabled={pending||!$project?.id||!Number.isInteger(port)||port<1024||port>65535}>Koppeling starten</button>
    {/if}
    {#if linked}
      <p style="overflow-wrap:anywhere">Onthouden project · {linked.path}</p>
      <button onclick={forget} disabled={pending}>Stoppen en koppeling vergeten</button>
    {/if}
  </section>
  {#if session}
    <h3>Client instellen</h3>
    <label>Configuratie <select bind:value={format}><option>MCP</option><option>Codex</option><option>PowerShell</option></select></label>
    <button onclick={()=>copy(config)}>Configuratie kopiëren</button>
    <button onclick={()=>copy(session.token)}>Sleutel kopiëren</button>
    {#if format==="Codex" && session.remember}
      <p>Neem deze configuratie eenmalig op in Codex. De lokale verbinding leest bij elke opdracht de actuele sleutel.</p>
    {:else}
      <p>De configuratie bevat een tijdelijke sleutel. Bij een herstart verandert deze.</p>
    {/if}
    <p>Sluit dit venster om verder te werken.</p>
  {/if}
  <p>Beschikbare functies · projectstatus, kozijnen zoeken, eigenschappen, oppervlakte en IFC-plaatsingen per merk.</p>
  {#if message}<p role="status">{message}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
</dialog>
{#if session}
  <button class="indicator" title="Lokale koppeling actief" onclick={()=>modal.showModal()}>● API / MCP</button>
{/if}
<style>
  dialog{position:fixed;inset:0;margin:auto;padding:20px;width:min(490px,90vw);max-height:90vh;overflow:auto;background:#202632;color:#f1f5fa;border:1px solid #546475;border-radius:9px;font:14px/1.45 system-ui;text-align:left;white-space:normal}
  dialog::backdrop{background:#0008}header{display:flex;align-items:center;justify-content:space-between}
  h2,h3{margin:0}h3{margin-top:16px}p,label{display:block;margin:10px 0}
  section{background:#151a23;border-radius:6px;padding:14px}strong,[role=status]{color:#87dfbc}
  button,input,select{background:#303c4d;color:white;border:1px solid #637790;padding:7px;border-radius:4px}
  button{cursor:pointer}button:hover{border-color:orange}.primary{background:#ffbb46;color:#152336}
  .indicator{color:#8ce5c5;background:#19302d;padding:3px 6px;font-size:12px;white-space:nowrap}
  [role=alert]{color:#ffb5a4}
</style>
