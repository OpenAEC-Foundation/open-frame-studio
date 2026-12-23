// Ornament libraries are standalone assets. Project snapshots use the Rust writer.
export function ornamentLayer(text) {
  const value = JSON.parse(text);
  const key = "openaec::frame::ornaments";
  const path = value.id || crypto.randomUUID();
  return JSON.stringify({
    header: {id:"urn:uuid:"+path, ifcxVersion:"ifcx_alpha", dataVersion:"1.0.0",author:"Open Frame Studio"},
    imports: [{uri:"https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.1/openaec.ifcx"}],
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
