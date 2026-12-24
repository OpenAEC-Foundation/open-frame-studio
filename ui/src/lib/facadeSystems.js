/** The curtain wall systems, the same list as in ofs-core/src/vliesgevel/system.rs. */
import systems from "../../../profiles/facade-systems.json" with { type: "json" };

export { systems };
export const systemOf = (vg) => systems.find((s) => s.id === vg?.system?.id) ?? null;
