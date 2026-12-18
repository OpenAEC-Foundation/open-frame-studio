const sources={
  gu:{
    series:"GU-934 hout",
    url:"https://www.g-u.de/de-de/shop/bohrlehre-6-39690-01-0-0~p154968",
    items:["6-39690-01-0-0 · voor- en achterwagen, aanslag en afstandstuk","0-48511-FJ, 0-48512-FJ en 0-48567-FJ · houtdetails","Bevestig nulpunt greep en sluitpennen."],
    limit:"K-16488 is een isometrisch aanzicht. De VEKA GU-937 uitvoering is niet uitwisselbaar."
  },
  si:{
    series:"SIEGENIA PORTAL HS 300 ECO PASS 92/30",
    url:"https://www.siegenia.com/api/service/file/194876_de?locale=de#page=34",
    items:["H48.HS_HZS103DE blad 4.1 en bemate loopwagenmontage schema A","PABB0170-52101 · aandrijving 45,5 mm, Ø12 en Ø20","PALB0070-30001 · stelstang met onderaanslag","155066 · sluitpen Ø10","141373 · greepkom en middensluiting, frees Ø20 en kopieerring Ø27","Bevestig afkorting FH min 115 of FH min 120."],
    limit:"PABB0170 en PALB0070 bepalen geen wagenboringen. PABB0090 hoort bij schema C."
  },
  ro:{
    series:"Roto Patio Lift PVC · 840245",
    url:"https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf#page=80",
    items:["s20a1287-900 · geboorde adapter en loopwagen, standaardset","Profielbeoordeling met versterking, freesdiepte en aanslag","Bevestig greepkom, slotkast en afkorting voor deze uitvoering."],
    limit:"IMO 324 DE v1 blad 80. Geen maten afleiden uit geschaalde wielassen. Sluit sets 899520/899522 uit."
  }
};
export function requestFor(h,mark,revision,profile){
  const source=sources[h?.input?.system];
  if(!source)return null;
  const {fb,fh}=h.input,part=h.installed;
  const text=["Onderwerp · Verzoek om ordermallen voor "+source.series,"","Beste technische dienst,","",
    "Kunt u de actuele ordertekeningen en montagegegevens leveren voor onderstaande configuratie?",
    "Merk "+mark+" · revisie "+(revision||"nog te bepalen")+" · profiel "+(profile||"onbekend"),
    "Vleugel "+fb+" × "+fh+" mm"+(part?" · stijl "+part.stile+" × "+part.depth+" mm · schuivend "+(part.left?"links":"rechts")+" in buitenaanzicht":" · richting nog te bevestigen"),
    "Controleer ook de opgegeven profielkeuze en compatibiliteit.","",...source.items.map(v=>"• "+v),"",
    "Graag de originele DWG, DXF of STEP en een bemate PDF met artikelnummer, revisie, eenheden, aanslag, assen, boordiameters, diepten, freesradius en toleranties.",
    "Vermeld het referentievlak en eventuele verschillen tussen links en rechts.","",source.url,"","Met vriendelijke groet","OpenAEC"].join("\r\n");
  return {...source,text};
}
