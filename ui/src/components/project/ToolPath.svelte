<script>
 export let mill,size;
 let step=0,axis=2;
 $: route=mill.paths.flatMap(path=>path.passes.flatMap(pass=>[pass.points,pass.perimeter,...pass.reliefs].flatMap((points,n)=>{
  const move=pass.moves?.[n];
  return (move?[move.entry,...points,move.exit]:points).map(p=>({p,face:path.face,phase:path.phase,gap:path.minGap}))
 })));
 $: current=route[Math.min(step,route.length-1)];
 $: axes=[0,1,2].filter(a=>a!==axis);
 $: pad=Math.max(...size)*.12;
</script>
{#if current}
<details><summary>Gereedschapsbaan · {route.length} meetpunten</summary>
<select aria-label="Projectievlak" bind:value={axis}><option value={2}>U/V</option><option value={1}>U/W</option><option value={0}>V/W</option></select>
<input type="range" min="0" max={route.length-1} bind:value={step} aria-label="Freespositie"/>
<p>{current.phase} · {current.face} · U/V/W {current.p.join(" / ")} mm · kleinste afstand op dit vlak {current.gap} mm</p>
<svg style="background:#edf1f3;width:100%;height:230px" viewBox={[-pad,-pad,size[axes[0]]+2*pad,size[axes[1]]+2*pad].join(" ")}>
<rect width={size[axes[0]]} height={size[axes[1]]} fill="#e1c49f"/>
<polyline fill="none" stroke="#28665d" stroke-width={pad*.012} points={route.slice(0,step+1).map(r=>axes.map(i=>r.p[i]).join(",")).join(" ")}/>
<circle cx={current.p[axes[0]]} cy={current.p[axes[1]]} r={pad*.055} fill="#c04027"/>
</svg><p>Projectie van de berekende passages. Verbindingslijnen zijn schematisch. Geen machineprogramma.</p>
</details>{/if}
