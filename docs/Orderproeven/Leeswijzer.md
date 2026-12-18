# Ordercontrole · 16 december 2026

**Geen productievrijgave.** De zes puien zijn proefmodellen. Bewaar dit pakket buiten de invoermap van een machine.

## Proefrapporten en toepassingsgebied

Het [KOMO-register](https://www.komo.nl/richtlijnen/0819/) vermeldt 20942/26. Het [certificaat van Frencken](https://www.frencken1901.nl/wp-content/uploads/2026/07/20942.26-nl-_verbindingstechnieken-in-houten-gevelelementen.pdf) behandelt C20 SLS Hybrid. De tabel op blad 2 onderscheidt pennen van deuvels. Voor Vuren/Grenen valt de dubbele pen onder B, de dubbele deuvel onder C. Klasse B dekt 3.1 en 3.2. Controleer altijd de houtsoort en de productversie. De selectie in de software omvat alleen een deel van de tabel. Het attest betreft kozijnverbindingen. Voor vleugels blijft afzonderlijk bewijs nodig.

Blad 3 koppelt de procescontrole aan een maximale voeg van 0,3 mm, 10–20 bar en maximaal vijf seconden perstijd. De twee gepubliceerde klimaatsituaties geven 20 minuten bij 20 °C en 65% RV en 15 minuten bij 25 °C en 80% RV. Gebruik het gewaarmerkte voorschrift. De historische studie voor 0819 SLS verderop is apart gehouden.

Literatuurproeven.csv toont [EN 205-proeven op vuren](https://df.tuzvo.sk/sites/default/files/06-01-21.pdf#page=5) en de [splijtproef MS4](https://www.irbnet.de/daten/iconda/CIB_DC31347.pdf#page=3). Deze proefstukken hebben andere lijmen of een geboute verbinding. Geen van deze meetgemiddelden is een ontwerpwaarde voor een dubbele pen. Ook een verbindingsklasse geeft geen splijtweerstand in N of lijmrekensterkte in N/mm².

Gebruik Proefrapporten-invoer.csv voor het gekozen merk of maak de regels aan in de pencontrole. Vul eerst product, klasse, houtsoort, partij en toepassing in. Plak de regels in de rapportinvoer. De twee verklaarde weerstanden worden gekoppeld aan de detailcode, het belastingsgeval en de pen. Laat in Pencontrole-invoer.csv de kolommen voor die waarden leeg of gebruik exact dezelfde waarden. Iedere ingevulde rapportregel vereist beide rapportverwijzingen met pagina en de ontwerpverklaring. De software vergelijkt de invoer. Controleer de originele ondertekening, proefopstelling, omrekening naar ontwerpwaarden en de toepasbaarheid op de ontvanger afzonderlijk. Handmatige invoer blijft herkenbaar in de JSON.

## Machinevergelijking en oppervlakteklassen

De [Bos-instellingen](https://knowledge-base.matrix-software.com/nl/node/1444) beschrijven de verschillende dieptevelden voor klassieke zijboringen en WMC. De ordercontrole vergelijkt de V−-pilotboringen per artikel en in volgorde. Voor Nexus vergelijkt de toepassing gekoppelde groepen op vlak, fase en aantal stappen. Gebruik alleen bronvelden met overeenkomende betekenis en eenheden. Voorbeelden van veldpaden in de interface zijn synthetisch. Eén hekje staat voor het volgnummer vanaf 1. De controle produceert geen machinecommando's.

Voor reguliere woningnieuwbouw behandelt de basistoets [Bbl 4.43 en 4.44](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=100) per zijde. De uitzondering voor een beweegbaar deurblad op een aangewezen route verlaagt de eis voor het vaste kozijn niet. Controleer de toepasselijke versie, classificatierapporten, vrijgestelde oppervlakken en aanvullende hoogbouweisen afzonderlijk.

## Detailcontrole van de dubbele pen

Pencontrole-invoer.csv bevat 192 regels voor 32 hoeken met twee pennen en drie belastingsgevallen. Gebruik per merk de regels zonder kop in de pencontrole. De detailcode verwijst naar de oorspronkelijke geometrie. Maak bij gewijzigde maten nieuwe regels in de toepassing. Verkrijg krachten per pen uit de constructieberekening. De controle verdeelt geen belastingen automatisch.

- Bij afschuiving in de breedterichting geldt op de neutrale lijn τ = VQ/(I × effectieve breedte). Q en I zijn berekend voor de afgeschuinde doorsnede. De invoer in procenten verlaagt de beschikbare breedte. Vergelijk met de schuifrekensterkte voor de bevestigde houtklasse.
- Voor splijting geldt de verhouding tussen de opgegeven splijtkracht en de aangetoonde splijtweerstand van de ontvanger voor deze pen. Onderbouw randafstand, vocht, belastingrichting en groepswerking. Een materiaalwaarde voor trek dwars op de vezel is geen splijtweerstand.
- De twee brede lijmvlakken tellen samen maximaal 890 mm² per oorspronkelijke pen. Het smalle drukvlak telt maximaal 95 mm². Gebruik effectieve vlakken uit het dossier. De piekspanning is de gemiddelde spanning maal de gedocumenteerde piekfactor. Vergelijk druk dwars op de vezel met de houtrekenwaarde en lijmschuif met de opgegeven ontwerpsterkte van de voeg. Piekfactoren vereisen onderbouwing door berekening of proef.
- Ontbrekende aannames blijven open. Leg belastingsverdeling, interacties, breukgedrag en lijmduurzaamheid afzonderlijk vast. De controle bepaalt geen lokale spanningsverdeling via eindige elementen.

## Historische proefvariant volgens Frencken 0819 SLS

Het [voorschrift voor 0819 SLS](https://www.frencken1901.nl/wp-content/uploads/2020/05/frencken-nl-kozijnenlijm-0819-sls-verwerkingsvoorschrift.pdf) stelt strikte ondergrenzen aan penlengte en pendikte. De oorspronkelijke 25 × 26 × 12 mm valt daarbuiten. Penvariant-26x13.csv vergelijkt een aparte proef van 26 × 26 × 13 mm met 0,2 mm bodemruimte. Die bodemruimte is een proefkeuze waarbij de vlakpassing conservatief is toegepast. De variant verhoogt de zaaglengte van de pendelen met 2 mm. De andere werkbladen en het project behouden hun oorspronkelijke maten. De variant is geen bewijs voor een gecertificeerde verbinding.

Het voorschrift noemt bij 20 °C en 65% RV een open tijd van 20 minuten en bij 25 °C en 80% RV 12 minuten. De controle interpoleert niet. Bevestig het toepassingsgebied voor hout en type verbinding, de procesversie, de borging, persinstelling, lijmhoeveelheid, uitharding en transport met de leverancier. Zie ook [KVT 15](https://kvt-online.nl/het-eindproduct/15-verbindingen/). De controle van het buitenkozijn geldt niet automatisch voor de vleugel.

## Brandoverslag

Voor reguliere woningnieuwbouw vergelijkt de toepassing de trajectwaarde uit NEN 6068 met de basiseis van [Bbl 4.53 en 4.54](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=106). Controleer aanvullende hoogbouweisen en de geldende versie apart. De spiegelafstand geldt alleen voor evenwijdige grenzen. De controle berekent geen warmtestraling of volledige WBDBO.

## Hoeken, wissels en sterkte

Open Freesbanen.html en kies een artikel. De 16 gestopte sponningen van P1–P4 komen op twee alternatieve lijnen terug. Hoeknabewerking.csv geeft voor de 64 hoekbewerkingen het beginpunt en de bodem in lokale UVW-maten. Het theoretische restvolume per hoek is (1 − π/4) × 4² × 36 = 123,61 mm³. De [Lie-Nielsen 3/8″ hoekbeitel](https://www.lie-nielsen.com/products/corner-chisel-3-8?path=corner-chisels) heeft een nominale zijde van 9,525 mm en een blad van circa 146 mm. De berekening gebruikt een verondersteld bruikbaar bereik van 40 mm. De bladlengte bewijst het bereik niet. De beitel dient uitsluitend voor nabewerking van de voorgefreesde hoek. De bewerking volgt de rechte kanten tot aan de boog. Het doel is nul restoppervlak. Verifieer bereik, randuitbraak, opspanning, haaksheid en diepte fysiek.

Wissels.csv omvat 32 omkeringen, 64 keer omspannen en 32 overdrachten naar de werkbank. De software vergelijkt de CNC-wisselvelden met de gekoppelde velden van een referentieorder. Een verschil blokkeert de terugleesproef. De lokale parkeerpunten zijn afgeleid van de vereenvoudigde houder en klemmen. Valideer de vertaling naar machineassen, gereedschapsmagazijn en besturing met de leverancier. Er is geen uitvoerbare transportbeweging of vrijgegeven leveranciersorder.

Sterkte-invoer.csv bevat drie regels per fysieke hoek. Plak alleen de regels voor het gekozen merk zonder kop in de ordercontrole. Gebruik G voor eigen gewicht inclusief glas en G+W en G-W voor combinaties met winddruk en windzuiging. Vul positieve weerstanden, de maatgevende kracht met teken en het absolute moment uit een projectspecifiek rapport in. De lineaire som |F|/R + M/Mr is een voorcontrole. Laat de constructeur de interactie en andere bezwijkvormen toetsen. De netto doorsnede van 556,76 mm² per dubbele pen levert op zichzelf geen draagvermogen op. Volg [KVT 15](https://kvt-online.nl/het-eindproduct/15-verbindingen/) voor de verbindingstechniek en bewijsvoering. Ook de verbinding in het vaste raam vereist aparte onderbouwing.

Onder nieuwbouw woonfunctie vergelijkt de ordercontrole de opgegeven Ed en Rd per maatgevende combinatie en vraagt om rapporten voor de gekozen materiaalroute. Zie [Bbl 4.12–4.14, IPLO-werkversie](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=82). Controleer de geldende versie op de projectdatum, toepasselijkheid en volledige normberekeningen afzonderlijk.

## Hout en partijbewijs

Houtreferenties.csv vergelijkt de doorsnede voor C24 en C30 volgens [Swedish Wood, tabellen op p. 8 en 10](https://www.svenskttra.se/siteassets/5-publikationer/pdfer/sw-design-of-timber-structures-vol2-2022.pdf#page=8). Beide zijn referenties voor gesorteerd massief constructiehout. De proeforders bevatten geen partijbewijs. Gebruik deze klassen uitsluitend bij passende sortering en productnorm. Voer klimaatklasse, belastingsduur van de windcombinatie, materiaalfactor en de referentie naar het sorteerbewijs en rekenrapport in. Toets toepasbaarheid aan de Nederlandse nationale bijlage.

De extra houtcontrole veronderstelt gelijke verdeling, F evenwijdig aan de vezel (trek positief) en buiging om de gezamenlijke as evenwijdig aan de pendikte. De software trekt de acht afgeschuinde driehoeken af van het traagheidsmoment. Per dubbele pen resteert I = 25.989,317 mm⁴ en W = 1.999,178 mm³. De voorcontrole deelt |F|/A en |M|/W door de bijbehorende rekensterktes kmod × fk / γM en telt de verhoudingen op. Controleer schuif, splijten, lokale spanningen, excentriciteit, lijm en ontvangend deel afzonderlijk. Dit is geen volledige Eurocode 5-berekening.

## Machinebestanden en brand

De [Matrix-versiehistorie](https://knowledge-base.matrix-software.com/nl/CNC40ChangeLog) beschrijft onder andere uitsteek, macroberekeningen en barcodevelden. Een oorspronkelijke order met verifieerbare herkomst voor deze installaties ontbreekt. De ordercontrole kan een onafhankelijke bestandslijst vergelijken op bestandsnaam en SHA-256. Koppel Bos-uitsteek in mm en WEINIG-richting en vlakgroepen alleen wanneer de velden volgens de installatie dezelfde betekenis hebben. De tests gebruiken synthetische brongegevens.

Voor nieuwbouw woonfunctie volgen de controles voor niet-bezwijken bij brand [Bbl tabel 4.16 en artikelen 4.17–4.18](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=86). Controleer eerst de toepasselijkheid op gebouw- en compartimentsniveau. De eventuele verkorting bij maximaal 7 m vereist maximaal 500 MJ/m² volgens NEN 6090 en een rapportverwijzing. Beoordeel weerstand tegen branddoorslag en rookdoorgang apart.

## Werkwijze

Open Werkplaats.ofs en ga naar Kozijnstaat → Werkvoorbereiding → Onderdeelbladen → Ordercontrole. Kies per detail een ruit en toepassingsgebied. Bewaar de invoer in Toetsrapport JSON voordat je van kozijn wisselt. Het rapport is opnieuw in te lezen bij dezelfde kozijngegevens en revisie. De software berekent de uitkomsten opnieuw. Herlees de CAD-mal apart. De meegeleverde simulatiebestanden dienen alleen om de berekende bewerkingen te inspecteren.

## Beslag

De zes tekstbestanden zijn ongestuurde conceptaanvragen met de proefmaten en draairichting. Controleer ordernummer, werkelijke profielen en revisie voor verzending. Geen van de drie series heeft een openbaar aangetroffen, compleet bemaat en aan deze order gekoppeld CAD-boorbeeld.

- P1/P2 gebruiken Montage.dxf van Open Frame Studio voor de importproef. [GU-934](https://www.g-u.de/de-de/shop/bohrlehre-6-39690-01-0-0~p154968) bevestigt het malartikel. De tekening K-16488 is onvoldoende voor fabricage.
- P3/P4 gebruiken [SIEGENIA KH0130-01, blad 34](https://www.siegenia.com/api/service/file/194876_de?locale=de#page=34). De aandrijfmal en de stelstang hebben andere functies dan de loopwagenmal.
- P5/P6 gebruiken [Roto IMO 324 DE v1, blad 80](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf#page=80). Het afgebeelde profiel en de adapter zijn nog te bevestigen. De proefmaat 76 mm is geen geverifieerde systeemdoorsnede.

## Toetslijst

Toetslijst.csv bevat links voor 42 KVT-katernen en 13 handmatige Bbl-onderwerpen. De Bbl-nummers zijn lokale volgnummers. Leg per onderwerp een onderbouwing vast. Een ingevulde lijst bewijst geen wettelijke conformiteit.

Automatische vergelijkingen betreffen onder meer [KVT 12.4](https://kvt-online.nl/?p=169), [12.5.1](https://kvt-online.nl/?p=171) en [63](https://kvt-online.nl/uitvoeringen-en-bewerkingen/63-maximaal-toelaatbare-maatafwijkingen/). Gebruik voor de beluchting vrije ronde of rechthoekige openingen zonder belemmeringen. Beoordeel gemengde of afgeronde sleuven afzonderlijk. Hoeken en uitmonding blijven handmatige controles. De Bbl-deeltoets betreft reguliere woningnieuwbouw en voor vervanging de [U-waarde bij verbouw](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/verbouw/energiezuinigheid/). Controleer onder meer [vrije doorgang](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/vrije-doorgang/) en [drempels](https://iplo.nl/thema/toegankelijkheid-personen/toegankelijkheid-bouwwerken-mensen-handicap/) op de aangewezen route. De gebruiker levert de meetwaarden en externe normberekeningen.

### Aanvullende berekeningen

- [KVT 12.3](https://kvt-online.nl/materialen-en-halfproducten/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/12-3-latten-voor-beglazen) en [KVT 12.9.3](https://kvt-online.nl/materialen-en-halfproducten/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/12-9-beglazingsblokjes-neuslatblokjes-stelblokjes-en-steunblokjes/12-9-3-steunblokjes) geven de grondslag voor glaslatten, neuslatten en steunblokjes. Gebruik de volledige pakketdikte en de werkelijke contactdruk. Beoordeel grote ruiten vanaf 5 m² apart.
- De elementstaat berekent de gemiddelde U-waarde gewogen naar aantal en oppervlak. De daglichtregels sommeren per opening Ad × Cb × Cu. De gebruiker bepaalt de relevante delen en levert de normfactoren, meetwaarden en rapporten. De software berekent die factoren niet uit een gebouwmodel.
- Nieuwbouw woonfunctie omvat extra deelcontroles voor [spuien](https://www.wetten-overheid.nl/wet/BWBR0041297/artikel/4.131), [totale luchtvolumestroom](https://www.wetten-overheid.nl/wet/BWBR0041297/artikel/4.154), [gevelgeluid](https://www.wetten-overheid.nl/wet/BWBR0041297/artikel/4.103) en [vaste vloerafscheidingen](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/afscheiding-vloer-trap-hellingbaan/). Bij andere gebruiksfuncties, uitzonderingen, speciale gevels of afwijkende routes is beoordeling per situatie nodig.

## Machineproeven

Boorsimulaties.csv geeft 48 formaatproeven voor P1–P6, uitgesplitst per formaat en diameter. De 16 eerdere meldingen zijn herleid tot één profielcilinderpatroon op vier puien in vier formaten. [SIEGENIA figuur 25, blad 30](https://www.siegenia.com/api/service/file/194876_de?locale=de#page=30) en [Roto §9.3.3, blad 78](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf#page=78) tonen twee cirkels Ø20 op 69 en 85 mm onder de greepas. Op de nieuwe A3-bladen staat het eerste hart met ΔY −16 naar het tweede. De twee cirkels behouden hun afzonderlijke boogranden. De simulaties bevatten de beide harten en de groep met bronblad. Afwijkende patronen blijven onder de algemene overlapcontrole vallen. Beoordeel de bewerking als geheel voordat een gereedschap of freesvolgorde wordt gekozen. Uitgesloten bewerkingen omvatten andere diameters, slotkasten, groeven en contouren.

De software leest de door haarzelf geschreven boorblokken terug. Dat toetst maatbehoud in de eigen software. Er is geen test op een leverancierscontroller uitgevoerd. Xilog-boornummers, voedingen, slagen en gereedschapsmaten in de voorbeelden zijn uitsluitend testinvoer. CIX meet de Y-positie vanaf de andere rand. De overige formaten veronderstellen het lokale bovenvlak. Er is geen gevalideerde aansturing van klemmen, spindels, aanloop, wissels, transportsystemen of volledige lijnen.

- [Biesse CIX](https://cam.autodesk.com/posts/post.php?name=biesse+cix) en [HOMAG woodWOP](https://cam.autodesk.com/posts/post.php?name=woodwop) voor verticale blinde boringen.
- [SCM Xilog](https://netool.app/en/tools/xxl-to-gcode/commands) en [Maestro](https://www.scribd.com/document/625901399/Maestro-Scripting-Language) voor afzonderlijke boorproeven.
- [Machineoverzicht Nederlandse kozijnindustrie](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/cnc-wood), [Bos WindowMaster](https://knowledge-base.matrix-software.com/node/1664) en [Biesse Winline](https://knowledge-base.matrix-software.com/node/1661). De lijngegevens in de JSON zijn neutrale werkvoorbereiding. Voor Bos kunnen rechte delen met doorlopende verbinding of contramal worden doorgerekend. Bevestig bij contramal dat de opgegeven lengte de dagmaat is. WEINIG, Bos, Saomad en Biesse Winline vereisen per installatie de werkelijke interface, voorbeeldorder, toolset, klemgegevens en fysieke acceptatieproef.

## Bos en WEINIG

De twaalf CSV-bestanden voor P1–P6 gebruiken het lokale assenstelsel van Open Frame Studio. De kunststof verstekken van P5 en P6 dienen uitsluitend voor geometriecontrole. Bij een groef in verstek geven de punten het afgesneden vlak in het onderdeel aan. Het zijn geen freesbanen. Voor Bos ligt de aanslag in het voorbeeld aan het begin, voor Nexus aan het einde. U loopt vanaf de aanslag in de lengte, V over het aanzicht en W door de diepte. Een bewerking met meerdere punten houdt hetzelfde volgnummer. In de JSON staan ook de vlakgroepen per Nexus-onderdeel en de controles op aantallen en spiegeling.

Klemposities, marges en machinebereik zijn fictieve testwaarden. Een overlap van lengte-intervallen signaleert mogelijke interferentie. Een vrije zone is geen botsingsvrijverklaring voor frees, kop, klem of zuignap. Het nulpunt geldt op het afgewerkte deel. Referentie en profielmacro’s van de machine moeten apart worden afgestemd. Deze exports zijn geen native machinebestanden.

Herhaal de simulaties vanuit de repository met `node tools/order_trials.mjs` na de WASM-build.

## Machinegrenzen en referentieorders

Machinegrenzen.csv bevat vijf Bos-uitvoeringen en zes WEINIG-modellen. De [Bos-brochure voor de WindowMaster 30](https://bosmachines.nl/media/2025/01/folder_WM30_V5.pdf#page=2) beschrijft de invoercontrole. De [Conturex-brochure uit 2015](https://falkenberg.no/media/produkter/produktark/2015prospekt-conturex-powerline-gbr-grau.pdf#page=32) beschrijft Nexus en de 840D SL. De tabellen geven standaardmaten. Verifieer de geleverde generatie, PowerGrip-configuratie, opties, gereedschapsgegevens en opspanrichting. Een overpakcyclus vereist een aparte beoordeling. De hoogte- en breedterichting zijn gekozen voor de voorbeeldopstelling.

Bij de lijnproeven is de WindowMaster 30 / 3600 of de Conturex 125 Vario geselecteerd. P1 en P2 verdelen twee wagengroeven van 350 mm elk over 54 mm stijl en 296 mm onderregel. Open begin en einde slaan op de volgorde van de twee punten in de CSV. De onbewerkte referenties van de proefmal blijven behouden.

Selecteer bij Productielijn een uitvoering en kies de vergelijking met een bestaande machineorder. Laad één bekende, lokaal beschikbare XML- of sectieproef (UTF-8, UTF-16 met bytevolgordemarkering of handmatig Windows-1252) en wijs velden aan. Alleen de gekozen waarden worden vergeleken. Gebruik dezelfde maateenheden, vlakken en nulpuntdefinitie. De oorspronkelijke order wordt niet gewijzigd. De afzonderlijke vergelijking vermeldt het bestandskenmerk, de veldpaden en de resultaten. Deze vorm van gegevenscontrole bewijst geen compatibiliteit met een leveranciersprotocol. De conceptverzoeken voor beide leveranciers zijn niet verzonden.

### Vergelijken met een tweede order

1. Kies machine, uitvoering, besturing, protocolversie, ligging en aanslag. Koppel elk veld één keer. Bewaar het veldprofiel lokaal. Het bevat de bronwaarden en kan vertrouwelijke informatie bevatten.
2. Open een tweede onderdeel met dezelfde bewerkingsopbouw en een bijbehorende tweede bronorder. Laad daarna het opgeslagen profiel. Controleer bronkenmerken, gewijzigde ongekoppelde velden en alle afwijkingen. Een andere bestandsinhoud bewijst op zichzelf geen onafhankelijke herkomst.
3. De terugleesproef vereist een volledige één-op-éénkoppeling. Bij verlies van decimale precisie stopt de proef. Bekijk de proeftekst in de afzonderlijke vergelijking. Gebruik deze uitsluitend voor de beoordeling van veldwaarden. XML-opmaak en bestandsbytes kunnen veranderen.
4. De [Matrix-wijzigingshistorie](https://knowledge-base.matrix-software.com/nl/CNC40ChangeLog) bevat aanwijzingen voor specifieke machines. Die volstaan niet voor de betekenis van ieder veld, macro’s, bestandsvolgorde of de besturingsversie van een andere installatie. De browserproeven gebruikten synthetische XML en sectietekst. Voor vrijgave ontbreken nog de versiegebonden specificatie, goedgekeurde referentieorders, simulatie op de betreffende installatie en beoordeling van proefstukken.

## Rekengrenzen

De [KVT 30-tabellen](https://kvt-online.nl/het-eindproduct/30-toelaatbare-afmetingen-van-kozijnen/) zijn numeriek verwerkt voor 56 combinaties. Iedere toets gebruikt één profiel. Leg per onderdeel de stuwdruk vast volgens de nationale bijlage bij NEN-EN 1991-1-4. De gemiddelde vakmaat is de som van twee halve dagmaten en de maat van het tussenhout in aanzicht. De tabelcontrole veronderstelt minimaal C24, de toepasselijke profilering, glas tot en met 25 kg/m² en de voorwaarden van katernen 12, 15 en 18. Interpolatie gebeurt lineair per richting. De zes eindpunten van drie stijgende intervallen bij vakmaat 400 mm in tabellen 30.7.5–30.7.7 zijn gecontroleerd tegen de [losse bijlage 30.B7](https://kvt-online.nl/30-toelaatbare-afmetingen-van-kozijnen/30-b7-tussendorpels-type-g/). Alle 1.008 getallen komen overeen. Beide publicaties zijn van dezelfde bron. KVT-broncontrole.csv toont ook twee aansluitende plateaus. Per vakmaat neemt OFS voor het ontwerp het kleinste gepubliceerde maximum tot en met elke tabeldruk en interpoleert vervolgens deze grenzen. Dit begrenst vijf waarden met 10 mm. Het gaat om een eigen ontwerpkeuze. De oorspronkelijke tabel blijft zichtbaar. Een overspanning tussen beide grenzen vereist constructieve beoordeling. Controleer bij een nieuwe uitgave beide HTML-bestanden met `python tools/kvt_compare.py katern.html bijlage.html`. Afwijkende profielen en constructieve uitzonderingen vragen eigen onderbouwing.

De glascontrole omvat stelblokjes en neuslatblokjes. Voor [ventilatie in nieuwbouwwoningen](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/ventilatie/) gebruikt de centrale berekening alle aangesloten gebieden, één per invoerregel. Het maximum van de zwaarste gebiedseis en 70% van de som is de vereiste capaciteit. Gebruik de volledige voorziening van het gekozen gebied bij de standentoets. Controleer routes, uitzonderingen en meetrapporten apart.


## Aanvullende Bbl-controles voor reguliere woningnieuwbouw

- [Daglicht](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/daglichttoetreding/) · De optie voor verticale rechthoeken gebruikt vrije maten. De regel `1200;400;2100;2500;20;0,7;1` levert 1,80 m² doorlaat en 1,26 m² equivalente oppervlakte. Bij een afstand onder 2 m valt de opening af. Lever de toepasselijke hoek en factoren aan uit de projectberekening.
- [Ventilatie](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/ventilatie/) · Controleer voor elk vertrek de capaciteit van de volledige voorziening, de aanvoer en de afvoer. Beoordeel NEN 1087, uitzonderingen en de werkelijke luchtstromen afzonderlijk.
- [Bbl-werkversie IPLO](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf) · De controles betreffen ook de zone boven wegen (4.35), bereikbaarheid en weerstandsklasse (4.100), waterdichtheid (4.118 lid 1), spuien (4.131) en de draairichting naar het trappenhuis (4.216 lid 1). Gebruik voor de wettelijke beoordeling de geldende tekst op de projectpeildatum. Een documentverwijzing vraagt nog inhoudelijke beoordeling. Open onderwerpen zoals brand, constructie en uitzonderingen blijven op de toetslijst staan.


## Artikelcontrole Bos en WEINIG

Artikelmaten.csv bevat 144 combinaties van zaagartikel en machine voor P1–P6. Open Proefopstellingen.html in een browser om alle contouren en klemzones te vergelijken. De 112 aanvullingen betreffen 48 kozijndelen, 48 vaste vleugeldelen en 16 schuivende verstekdelen. Alle 144 regels hebben twee berekende zones. Voor de 96 houtregels zijn er 32 beslagstudies en 64 studies van buitensponningen en dubbele pen-gatverbindingen. De profielstudies gebruiken instelbare proefmaten. De 48 kunststofregels zijn uitgesloten van verwerking op houtlijnen. Houd de zaaglijst en de machinematen apart. De machineovermaten zijn proefinvoer. Lege velden zijn onbekend.

Open in de software Productielijn → Volledige artikellijst met bronorders vergelijken. Selecteer lokale tekstbestanden met dezelfde structuur. Koppel artikel, barcode, aantal en maten in mm aan bronpaden. Bij meerdere XML-artikelen kan de index van de herhaalde laag overal door [*] worden vervangen. Een order met afzonderlijke barcodes per kopie valt buiten deze vergelijking. Plak de onafhankelijke etikettenlijst met per regel het artikelnummer en de barcode, gescheiden door een puntkomma. Behoud voorloopnullen. Bewaar Artikelcontrole JSON voor het bestandsoverzicht, de SHA-256-kenmerken, verschillen en blokkades.

- [Bos LoadMaster WM](https://bosmachines.nl/bmhmachines/loadmaster/bmh-loadmaster-wm/) beschrijft de barcode- en maatcontrole. Voor de [WindowMaster-berekening](https://knowledge-base.matrix-software.com/nl/node/1664) wordt de machinehoogte inclusief kopovermaat afzonderlijk van de brutohoogte vergeleken.
- Volgens de [Matrix-versiehistorie](https://knowledge-base.matrix-software.com/nl/CNC40ChangeLog) geldt de zeven-cijfercontrole alleen voor de oorspronkelijke WindowMaster-versie 1. De documentatie noemt Protrusion en SuctionCups bij de combinatie met SortingMaster. De vergelijking inventariseert eventuele veldpaden. De inhoud vereist controle op de installatie. De Nexus-proef verwacht een expliciet gekozen barcodeveld in [DRUCK].
- Deze controle gebruikt synthetische testgegevens en eigen werkplaatsmodellen. Het pakket bevat geen vrijgegeven order van een machineleverancier. Voor een praktijkproef zijn onder meer de geïnstalleerde versies, geanonimiseerde bronorders inclusief etiketten, betekenis van velden, toegestane macro’s en verwachte controlleruitkomsten nodig. De conceptverzoeken zijn niet verzonden.

## Brand, vocht en vloerafscheiding

De aanvullende toets gebruikt [Bbl-tabel 4.212 en artikelen 4.217 en 4.218](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=188) voor de reguliere woonfunctie van rij 1d. Leg de toepasselijkheid van de brand- of rookscheiding en het rapport voor de complete set vast. De controle op zelfsluiting levert geen brand- of rookclassificatie op. Artikel 4.120 gebruikt de gemiddelde en hoogste gemeten wateropname en de afmetingen van de vereiste zones. Bij [vloerafscheidingen](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/afscheiding-vloer-trap-hellingbaan/) worden de doorlaten onder en boven 700 mm apart beoordeeld.

## Verstek, klemmen en machinecontrole

De lange maat van een deel met twee verstekken van 45° is de korte zaaglijstmaat plus tweemaal de aanzichtmaat. Bij P5 en P6 loopt de proefgroef over de versteknaad. De doorsnede wordt per deel begrensd door de contour. Bij een afwijkende zaaglengte of een onbekende doorsnede vervalt de opstelling. De proef gaat uit van rechte onderdelen. Bogen vallen buiten de berekening.

De proefinstellingen omvatten een klembreedte van 50 mm, een marge aan weerszijden van 15 mm en een gekozen lengtebereik van 3500 mm. De automatische berekening zoekt op het volle oplegvlak naar twee vrije posities met 1 mm extra afstand tot de bekende bewerkingsintervallen. Deze waarden zijn testinvoer. Niet gemodelleerde profileringen, onderbrekingen, overige verbindingen, draagkracht, klemkracht, doorbuiging en gereedschapsbanen moeten apart worden onderzocht.

Voor Bos kunnen onafhankelijke meetregels worden vergeleken met zowel model als order. Gebruik per regel barcode, brutolengte, breedte en hoogte in mm. Dit is een lokale vergelijking zonder toleranties. Voor Conturex-II repos-easy kunnen de verwachte sponningklemmodus en het bronpad worden ingesteld volgens de [Matrix-versiehistorie](https://knowledge-base.matrix-software.com/nl/CNC40ChangeLog). Controleer de precieze betekenis van 2 en 3 op de eigen installatie. Dit pakket bevat geen originele ICS- of Nexus-order. Sla eerder gemaakte veldprofielen opnieuw op na controle van rol, materiaal, verstek en contour.

## Geluid

Voor reguliere woningnieuwbouw zijn [artikelen 4.103b en 4.104 van de Bbl-werkversie](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=128) toegevoegd. De toets voor de aangewezen niet-geluidgevoelige gevel verhoogt het gezamenlijke geluid met 3 dB. Controleer bij bouwkundige maatregelen elke bron en opening. De grenswaarde en de geluidbelasting na maatregelen komen uit het projectonderzoek. De militaire tabel rekent vanaf 36 Ke met lineaire interpolatie. Gebruik voor burgerluchtvaart het toepasselijke gebied en het NEN 5077-rapport. De software bepaalt de zonering en de wettelijke peildatum niet zelfstandig.

## Profielproef P1–P4

Ga naar Productielijn → Hout · buitensponning en dubbele pen-gatverbinding. Schakel de proef in en kies 'Vul OFS-proefmaten in'. De profielproef staat standaard uit. De proefprojecten bevatten geen vrijgegeven profieldoorsnede of expliciet gekozen hoekverbinding. De proef gebruikt voor het buitenkozijn doorlopende dorpels en voor de vaste vleugel doorlopende stijlen, overeenkomstig de netto zaagmaten. Afwijkend ingestelde kozijnhoeken vallen buiten de proef.

Per deel bevat de studie één buitensponning en vier pen- of gatvolumes. Op de ontvangende delen stopt de langsbewerking op de dagmaat. De langsbewerking heeft een eigen opspanning nodig. De klemzones van de kop- en beslagbewerkingen staan los van de langsopspanning in Freesbanen.html. De twee hoekpunten van ieder volume zijn de minima en maxima in lokale U,V,W. De maat van de pen loopt voorbij het schoudervlak. Negatieve U is daar mogelijk. De aanduiding 'pen behouden' betekent dat dit hout moet blijven staan. Deze coördinaten zijn geen gereedschapsbaan.

De geometrische vergelijking met [KVT 15.3.1](https://kvt-online.nl/15-verbindingen/15-3-kozijnverbindingen-type-a) betreft een dubbele pen-gatverbinding type A in het buitenkozijn. Voor de vaste vleugel is dit een eigen ontwerpaanname, zonder KVT-classificatie. De proef gebruikt pennen van 25 × 26 × 12 mm, 8 mm vanaf de buitenrand, hartlijnen op 18 en 50 mm vanaf de buitenzijde, totale extra gatbreedte 0,05 mm en bodemruimte 1 mm. De buitensponning is 17 × 36 mm. Bevestig het werkelijke houtprofiel, de beglazing, de aanslagen, de railaansluiting, afwateringsdetails, freesradius, passing, lijm en sterkte afzonderlijk.

Verbindingscontrole.csv bevat 128 pen-gatparen op twee lijnen. Zaagcorrecties-proef.csv groepeert dezelfde onderdelen en geeft per artikel het grootste van beide lengtevoorstellen. Bij 16 fysieke onderdelen met pennen is de proefmaat netto + 50 mm penlengte + 10 mm overschot. De eerdere bruto maat was netto + 44 mm. De 16 gecorrigeerde onderdelen hebben in Werkplaats.ofs een minimum van netto + 60 mm. Dit is samen 256 mm extra over vier puien. Bij gewijzigde nettomaat, profielnaam, materiaal of artikelcode vervalt de koppeling. Controleer dan de zaaglijst opnieuw. De oorspronkelijke maten blijven in Zaagcorrecties-proef.csv staan. Stafindeling.csv gebruikt voor P1 en P2 de projectgegevens. Bij P3 en P4 ontbreekt de gekoppelde bibliotheek en is gerekend met 6000 mm proefvoorraad en 3,2 mm zaagsnede. De restmaat is per staf vermeld en staat op elke regel van dezelfde staf.

## Machinevelden

De [WindowMaster-instellingen](https://knowledge-base.matrix-software.com/nl/node/1444) beschrijven twee notaties voor de boordiepte. De vergelijking gebruikt voor een zijboring vanaf V− met oorsprong op de rand de diepte in Y of bij WMC de diepte in D met Y gelijk aan nul. X en Z veronderstellen een overeenkomstig nulpunt en blad. C-as, werkelijke installatievariant en native bestandsopbouw blijven open. Bij de optionele klemcontrole worden beide uitsteekmaten afgetrokken van de productielengte. Bij onderschrijding volgt een afzonderlijk verlengvoorstel.

Nexus groepeert de stappen per vlak en fase in de bestaande volgorde. Hoekpaar, fase, coördinaten en maten zijn aan bronvelden te koppelen. Dit is een lokale controle zonder door de leverancier bevestigde macro- of controllerbestanden.

## Toegankelijkheid

De extra toetsen voor reguliere woningnieuwbouw betreffen een verhard pad naar de hoofdtoegang, één hoogteovergang en een eventuele afzonderlijke doorgang op die route. Toets de toegang zelf apart. Controleer bij woongebouwen ook de gemeenschappelijke verkeersruimte en de plaatselijke keerruimte. De berekening volgt de [IPLO-hellingbaantabel](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/hellingbaan/) en de uitleg over [vrije doorgang](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/vrije-doorgang/). Beoordeel routes met meerdere hoogteovergangen, steigers, trappen en aanvullende eisen aan vluchtroutes apart.

## Controle van de tweede opspanning

Open Freesbanen.html en kies merk en machine. Freesvlakken.csv en de simulatie-JSON bevatten de lagen per freesvlak. Voor een herberekening in de software kiest u Profielproef inschakelen, Vul OFS-proefmaten in, Langsopspanning en freesbanen simuleren en Vul simulatiematen in. Vul ook de klembreedte, de marge en de ligging in. Deze opties staan standaard uit.

De digitale langsproef gebruikt afzonderlijke klemvlakken op de zijde tegenover de buitensponning. De langsposities liggen op een kwart en drie kwart van de basismaat. De proef houdt rekening met de beschikbare breedte en de ingestelde afstand tot de sponning. De kopproef verdeelt het weg te nemen materiaal rond twee pennen in vijf rechthoeken per uiteinde. De ruwbanen blijven binnen de rechthoeken. De nabewerking volgt de omtrek en benut vrije randen en eerder bewerkte wangvlakken. Freesvlakken.csv toont per rechthoek het aantal gesloten binnenhoeken en de theoretische restoppervlakte van de laatste laag in mm². Dit is geen volumemeting van het volledige onderdeel.

### Penpassing na frezen

Bij de proefdiameter van 8 mm blijft een binnenradius van 4 mm over. Voor de gestopte sponning volgt na het frezen een aparte proefbewerking op de werkbank. Bij de pengaten wordt de pen met een proefafschuining van 4,1 mm onder 45° vergeleken met de afgeronde opening. De toets controleert de hoekpunten van de achthoekige doorsnede. Verbindingscontrole.csv geeft het resterende nominale penoppervlak. Zonder afschuining past het rechthoekige proefmodel niet. De afschuining verandert het dragende oppervlak en is geen vrijgegeven constructiedetail. Controleer houtsterkte, lijmvlak, toleranties, aansluiting van de sponning en passing op echte proefstukken.

### Bewegingscontrole

Bewegingscontrole.csv vermeldt per artikel en machine het aantal axiale inlopen, terugtrekkingen, verplaatsingen op hetzelfde vlak en gecontroleerde segmenten. De bijbehorende simulatie-JSON bevat per laag de ruwbaan, omtrekbaan, plaatselijke afschuiningen en de posities voor inloop en terugtrekken. Een ontbrekend voorgaand punt geeft de start van een andere opstelling of bewerkingszijde aan. De software berekent lokaal het parkeren en de herstart. De fysieke verplaatsing tussen beide blijft buiten de simulatie.

De proef veronderstelt axiale snijmogelijkheid. Controleer dit per werkelijk gereedschap. De houder is vereenvoudigd tot een omhullend volume met een diameter van 32 mm en lengte van 45 mm. Uitsteek 55 mm, klemuitsteek 12 mm, vrij vlak 25 mm en vereiste afstand 2 mm zijn uitsluitend testwaarden. Het kleinste getal is een conservatieve afstand tussen rechthoekige omhullingen van bewegingssegment en obstakel. Negatieve getallen geven mogelijke overlap aan. De controle omvat de houder tegenover werkstuk en klemmen, de frees tegenover klemmen en de frees tegenover het werkstuk tijdens verplaatsingen op het vrije vlak. Ze omvat geen volledige machine, dynamische vervorming, spindel, transport, bewerkingswissels, extra voorraad, snijcondities of controles op ongewenste materiaalafname tijdens het snijden. Gebruik deze bestanden nooit als NC-programma.

### Machinevergelijking

Gebruik de lokale referentievergelijking met de exacte installatie-, gereedschap-, houder- en macrocodes. Het veldprofiel wordt aan deze codes gekoppeld. De vergelijking omvat de houdermaten, de uitsteekmaat, de vrije hoogte, de afschuining en bij Nexus het aantal lagen per vlakgroep. De velden zijn controlewaarden in het OFS-model. Alleen door de leverancier bevestigde veldpaden en onderling gelijke eenheden zijn bruikbaar. Oudere veldprofielen moeten na een wijziging opnieuw worden gecontroleerd. De openbare gegevens bevatten geen volledige native specificatie. Er is geen controllerorder gegenereerd.

## Orderkop en routecontrole

De orderkopcontrole vergelijkt voor Bos de opstellingsvariant 1–4 volgens [Matrix](https://knowledge-base.matrix-software.com/nl/node/1444). Voor Conturex-II vergelijkt zij het opdrachtnummer met de opgegeven database-uitgifte, inclusief voorloopnullen. De koppeling is offline. De besturing wijst het nummer toe. Er is geen verbinding met een echte machine of database beproefd.

Controleer de drempelovergangen per zijde. De hellingcontrole gebruikt de afmetingen van de hellingbaan, het bordes vanaf 30 mm hoogteverschil en de doorlopende geleideranden. Bij een gedeelde buitenruimte kan de liftvoorziening met een bewijsstuk worden voorgelegd. De inhoud vereist beoordeling. Zie [IPLO over toegangen en hoogteverschillen](https://iplo.nl/thema/toegankelijkheid-personen/toegankelijkheid-bouwwerken-mensen-handicap/).


## Brand en rook bij reguliere woningnieuwbouw

Gebruik tabel 4.56 rij 1c en [Bbl 4.60–4.62](https://iplo.nl/publish/pages/245245/besluit-bouwwerken-leefomgeving-werkversie.pdf#page=110). Selecteer alle toepasselijke richtingen voor de betreffende scheiding. De toets vergelijkt de opgegeven prestaties van de volledige scheiding met het vereiste niveau. Onderzoek zowel de branddoorslag op vlamdichtheid als de WBDBO wanneer beide trajecten voorkomen. Gebruik voor rookdoorgang de [IPLO-toelichting op subbrandcompartimenten](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/subbrandcompartiment/). Een ingevoerde rapportreferentie blijft inhoudelijk te beoordelen. Controleer de projectpeildatum, uitzonderingen en andere eisen voor brandcompartimenten afzonderlijk.
