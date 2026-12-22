// Recovery copies and ornament libraries do not require a live editor.
export function snapshotLayer(text, kind = "project") {
  const value = JSON.parse(text);
  if (kind === "project" && value?.header?.ifcxVersion && Array.isArray(value.data)) return text;
  const key = "openaec::frame::" + kind;
  const path = value.id || crypto.randomUUID();
  return JSON.stringify({
    header: {id:"urn:uuid:"+path, ifcxVersion:"ifcx_alpha", dataVersion:"1.0.0",author:"Open Frame Studio"},
    imports: [{uri:"https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.0/openaec.ifcx"}],
    schemas: {[key]:{value:{dataType:"Object"}}},
    data: [{path, attributes:{[key]:value}}],
  });
}

export function libraryContent(text) {
  const value = JSON.parse(text);
  if (!value?.header) return text;
  const records = value.data.filter(n => n.attributes?.["openaec::frame::ornaments"]);
  if (records.length !== 1) throw new Error("Invalid IFCX library");
  return JSON.stringify(records[0].attributes["openaec::frame::ornaments"]);
}
