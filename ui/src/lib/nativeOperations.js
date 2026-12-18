// Paths come from a verified installation file. No default vendor schema.
export function operationKeys(bos,mode){
  return bos?(mode==="wmc"?["X","Y","Z","D"]:["X","Y","Z"]):["face","phase","count"];
}
export function operationAudit(rows,index,part,batch,config){
  const bos=batch.model.family==="bos",mode=batch.interfaceRef?.sideMode;
  const keys=operationKeys(bos,mode),errors=[],records=[];
  const root=config.operationRoot?.trim()??"";
  const paths=keys.map(k=>config["op"+k]?.trim());
  const result={root,paths,keys,mode,errors,records,release:false};
  if(root.split("#").length!==2||root.split("[*]").length>2||
     (bos&&(!["classic","wmc"].includes(mode)||!root.startsWith("/")||
       (config.article?.includes("[*]")&&!root.startsWith(config.article.split("[*]")[0]+"[*]/"))))||
     (!bos&&(!root.startsWith("[")||!root.endsWith("]")||root.includes("[*]")))||
     paths.some(v=>!v||v.includes("#"))||new Set(paths).size!==keys.length){
    errors.push("Controleer bewerkingspad, variant en unieke velden.");return result;
  }
  const [before,after]=root.replace("[*]","["+index+"]").split("#");
  const groups=new Map();
  for(const {path,value} of rows){
    if(!path.startsWith(before))continue;
    const match=path.slice(before.length).match(/^(\d+)(.*)$/);
    if(!match||!match[2].startsWith(after+"/"))continue;
    const n=Number(match[1]);
    if(!groups.has(n))groups.set(n,new Map());
    const key=match[2].slice(after.length+1),fields=groups.get(n);
    if(fields.has(key))errors.push("Dubbel bewerkingsveld "+n+" · "+key);
    fields.set(key,value);
  }
  const source=bos?part.setup?.steps?.filter(s=>s.kind==="pilot"&&s.face==="V−").map(s=>s.wmc):
    part.nexus?.groups?.map(g=>({face:g.face,phase:g.phase??config.noPhase,count:g.indices.length}));
  if(!source||groups.size!==source.length)errors.push("Afwijkend aantal "+(bos?"zijboringen":"vlakgroepen")+".");
  for(const [i,[nr,fields]] of [...groups].entries()){
    const expected=source?.[i];
    const actual=Object.fromEntries(keys.map((k,j)=>[k,fields.get(paths[j])]));
    if(nr!==i+1)errors.push("Afwijkende volgorde bij bewerking "+nr);
    for(const k of keys){
      const target=expected?.[k],v=actual[k];
      const same=typeof target==="number"?/^-?\d+(?:[.,]\d+)?$/.test(v)&&Number(v.replace(",","."))===target:
        !!target&&v===target;
      if(!same)errors.push("Bewerking "+nr+" · "+k+" ontbreekt of wijkt af.");
    }
    records.push({nr,expected,actual});
  }
  return result;
}
