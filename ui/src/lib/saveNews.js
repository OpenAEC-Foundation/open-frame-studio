const short = (list) => (list.length > 3 ? [...list.slice(0, 3), `+${list.length - 3}`] : list).join(", ");

/** The messages after saving: what has no shape in the file, and what others changed in it. */
export function saveNews(others, shapeless = []) {
  const news = [];
  if (shapeless.length) news.push({ key: "alert.savedShapeless", values: { list: short(shapeless.map((s) => `${s.what} (${s.reason})`)) } });
  if (others?.changed?.length) news.push({ key: "alert.savedOthers", values: { list: short(others.changed) } });
  if (others?.doubleMarks?.length) news.push({ key: "alert.savedDouble", values: { list: short(others.doubleMarks) } });
  return news;
}
