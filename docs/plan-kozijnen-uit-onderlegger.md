# Plan: kozijnen overnemen uit een onderlegger

10 december 2026. Eigen onderzoek in de code van Open BIM Suite (werkmap 95524ac8 van 30 november, vergeleken
met main 957c376c), Open Frame Studio (v2026.50.0), de formaatbibliotheken in de cargo-cache (revit-dll,
sketchup-dll, acadrust e.a.) en Open Stair/Precast. **Er is niets gebouwd of gedraaid.** Dit plan vervangt
op een aantal punten het plan van 9 december; de verschillen staan onderaan.

## De vraag

Een 3D-model als onderlegger openen, daarin kiezen welke objecten kozijnen zijn (raam, deur, vliesgevel of
wat dan ook), ze overnemen en een type en merk geven, altijd met een 3D-beeld waarin het kozijn dat je
bewerkt oplicht. Daarna exporteren naar IFC, SKP, RVT en andere formaten, en gevelaanzichten met
maatvoering, merken en peilmaten, een schedule, plattegronden en kozijnstaten afdrukken.

## Conclusie

Het kan, en het hoort in Open BIM Suite, met de kozijnkern van Frame Studio (`ofs-core`) als motor. De Suite
heeft de lezers, het 3D-venster met selecteren en isoleren, en de tekenbladen. Maar vier dingen die het plan
van 9 december als aanwezig beschouwde, zijn er niet of maar half:

1. **Een kozijn herkennen kan nu alleen goed uit Revit.** Voor elk ander formaat ontbreekt maat en plaats in
   het vlak van de wand, en uit IFC komt veel minder binnen dan gedacht.
2. **Frame Studio kent geen type met meerdere exemplaren.** Elk kozijn is één stuk met één plaats.
3. **De kozijnstaat bestaat nog niet** in de vorm die gevraagd wordt.
4. **RVT en SKP schrijven bestaat niet** en is voor RVT niet haalbaar; de IFC-export van Frame Studio weigert
   bovendien bijna alles wat geen rechthoekig kozijn met vast glas is.

## Wat er is en wat ontbreekt

### 1. Inlezen
De Suite heeft lezers voor ruim vijftig extensies. Elk element is een stuk mesh met eigenschappen als tekst.
Wat een kozijn daarvan meekrijgt verschilt sterk:

| Bron | Wat binnenkomt voor een kozijn | Vaste ID |
|---|---|---|
| Revit (alleen desktop) | Per rechte wand de openingen met plaats, borstwering, breedte, hoogte; level, type, familie. Overlappende openingen worden samengevoegd en verliezen hun ElementId; gebogen wanden en vliesgevels vallen af | ElementId (geen UniqueId) |
| IFC | Alleen klasse, naam, GlobalId, materiaal en mesh. Geen property sets, geen breedte/hoogte, geen verdieping, geen koppeling raam-sparing-wand | GlobalId |
| Archicad (bèta) | Sparingsblok met breedte, hoogte, borstwering en wandnaam, als tekst. Geen kozijngeometrie, geen vliesgevels | GUID |
| DWG | Op main: AutoCAD Architecture-ramen, -deuren en -vliesgevels met maat, zonder wand of plaats | handle |
| SketchUp, Rhino, STEP, glTF, OBJ e.a. | Alleen geometrie met naam, tag of laag | SketchUp: geen |
| Vliesgevel | In geen enkel formaat als raster; in Revit losse panelen en stijlen | - |

Peilen zijn er voor IFC, Revit, Archicad, Vectorworks en Tekla, niet voor SketchUp, DWG, Rhino en kale meshes.

**Kernstuk dat ontbreekt:** een formaatonafhankelijke "kozijnkandidaat" met een kader in het wandvlak
(breedte, hoogte, onderkant ten opzichte van peil, richting). De Suite heeft alleen een as-gerichte doos per
element; een schuin geplaatst kozijn krijgt daarmee een verkeerde maat. Met een georiënteerde doos uit de
mesh, bij voorkeur gericht op de dichtstbijzijnde wand, werkt het voor elk object uit elk formaat. Dat
maakt "het maakt niet uit wat het is" waar.

### 2. Filteren, oplichten, lijst en 3D
Dit bestaat grotendeels: selecteren per element, laag, eigenschap en kader; verbergen, isoleren, de rest
doorschijnend; een tabelrij selecteert het element in 3D en andersom (het FM-paneel is het beste voorbeeld).
Opgeslagen selectiesets en regels bestaan op klasse, laag, naam en één eigenschap met jokertekens.

Ontbreekt: EN/OF-combinaties, filteren op afmeting of gevelrichting, filteren bij het overnemen, en kleur per
status buiten de Validator (kleur per eigenschap zit achter die feature en werkt niet in de browser).

### 3. Kozijn in de Suite
Een raam of deur is in de Suite-kern een doos die een sparing snijdt, zonder typeverwijzing en zonder vrij
veld. Een kozijn uit `ofs-core` past daar niet in zonder kernwijziging, en die loopt via de eigenaar van de
kern (Quint). **Voorgestelde route:** de kozijnen als eigen model naast het gebouw (mesh plus eigenschappen),
zodat selecteren, isoleren en kleuren vanzelf werken. Dit is niet beproefd en is de eerste proef.

`ofs-core` zelf mist: type en exemplaar gescheiden (merk met aantal en plaatsen), plaatsing voor vliesgevels,
bron-ID, peil en gevel per exemplaar, en elke 3D-mesh (zie `raming-3d-opbouw-en-profielloader-rust.md`:
23-39 dagen voor een lichaam met verstek en glas).

### 4. Export

| Formaat | Vandaag | Route |
|---|---|---|
| IFC 4 | Frame Studio schrijft parametrisch (IfcWindow/IfcDoor, type, onderdelen), maar weigert vrije indeling, draaiende delen op detailniveau, bijzondere vormen, vliesgevels en combinaties | De weigeringen wegwerken: dit is het grootste exportwerk |
| IFC 4.3, IFCX | Alleen de Suite, als driehoeken | Uit `ofs-core` bijmaken; klein na IFC 4 |
| IFC 2x3 | Niemand | Schemavariant in `ofs-core`; klein (10 i.p.v. 13 attributen, WindowStyle i.p.v. WindowType) |
| SKP | Niemand; alleen een gedeeltelijke lezer | Eerst via IFC of een eenvoudig te schrijven DAE-bestand, die SketchUp importeert. Een echte SKP-schrijver vraagt eigen uitzoekwerk aan een gesloten formaat |
| RVT / RFA | Niemand; ook geen schrijver voor de container | **Niet haalbaar.** Revit bedienen via IFC (koppelen of openen). Geen parametrische family |
| DWG / DXF 3D | Bouwstenen aanwezig (acadrust), geen modelexport | Zelf maken, voorbeeld bestaat |
| glTF | Frame Studio: één mesh uit blokken | Uitbreiden met een onderdeel per knoop |
| OBJ, DAE, USD | Deels of niet | Klein |
| STEP, 3DM, DGN, FBX | Niet voor kozijnen | Via IFC, DWG of glTF |

### 5. Tekeningen en staten

| Gevraagd | Bestaat | Ontbreekt |
|---|---|---|
| Gevelaanzicht | Aanzicht per kijkrichting, vier gevels automatisch, maatketens en peilmaten als annotatie, bladen A4-A0 met titelblok, export PDF/DWG/DXF/SVG/PNG | Merk bij het kozijn (aanzichten hebben geen labels), automatische maatketens, maten die het model volgen in aanzicht, draairichtingsymbool |
| Plattegrond | Deur met draaicirkel, raam als lijn, maten die het element volgen | Merk bij het kozijn; een opening heeft geen merk |
| Kozijnstaat | Frame Studio: A4-tabel met één rij per kozijn, twee lege kolommen, rijen die niet passen vallen weg; losse A3-werkplaatstekening met maatvoering | Staat per merk met aanzicht, maten, aantal en plekken; paginering; vastleggen of het aanzicht van binnen of buiten is |
| Schedule | Hoeveelhedenstaat met vaste kolommen; alleen de paalstaat en Revit-tabellen kunnen op een blad | Vrije kolommen (merk, afmeting, type, glas, eisen), op een blad plaatsen |
| Afdrukken | Via PDF | Geen printerdialoog; PDF volstaat |

## Aanpak

Volgorde zo dat elke stap iets oplevert dat te tonen is. Omvang: K = dagen, M = weken, G = één tot twee
maanden, voor één ontwikkelaar; grof, niet gemeten.

| # | Stap | Resultaat | Omvang |
|---|---|---|---|
| 0 | Besluiten en proef | Licentie van Frame Studio; akkoord van de Suite-eigenaren; proef "kozijnen als eigen model in de Suite"; testmodellen (IFC uit Revit en Archicad, RVT, SKP, model met vliesgevel) | K |
| 1 | Kozijnkandidaat | Georiënteerd kader in het wandvlak voor elk gekozen object; IFC verrijken met property sets, maten, verdieping en raam-sparing-wand; Revit-openingen hun ElementId laten houden | M |
| 2 | Filteren en overnemen | Filter op klasse, laag, type, verdieping, eigenschap, afmeting, plus aanklikken en kader; opslaan; teller en oplichten; overnemen als exemplaar | M |
| 3 | Type en exemplaar in `ofs-core` | Merk met aantal en plaatsen, bron-ID, peil, gevel; groeperen op gelijke maat met voorgesteld merk; vliesgevel met plaatsing | M |
| 4 | 3D-kozijn in de Suite | Mesh uit `ofs-core` (lichaam met verstek en glas), kozijnlijst gekoppeld aan 3D, oplichten, kleur per status | G |
| 5 | Kozijnstaat en schedule | Staat per merk met aanzicht, maten, aantal en plekken; schedule met vrije kolommen; beide op een blad | M |
| 6 | Merken en maten op tekening | Merk in plattegrond en aanzicht, voorgestelde maatketens langs de gevel, peilmaten per kozijn, draairichting | M |
| 7 | IFC verbreden | Alle kozijnsoorten, vormen, vrije indeling en vliesgevels in IFC 4; daarna 2x3, 4.3 en IFCX | G |
| 8 | Overige export | DAE, OBJ, glTF per onderdeel, DWG 3D; SketchUp en Revit via IFC en DAE | M |
| 9 | Nieuwe versie van de onderlegger | Nieuw, gewijzigd, vervallen; op ID waar die er is, anders op plaats en maat | M |
| 10 | Kozijneditor in de Suite | Het kozijn bewerken in de Suite zelf | G |

Tot stap 10 er is, wordt het type bewerkt in Frame Studio en uitgewisseld als `.ofs`. Dat is minder mooi dan
"alles in één venster", maar het houdt de eerste versies klein.

**Vliesgevels:** omdat geen lezer het raster levert, komt een vliesgevel binnen als buitencontour (uit de
panelen en stijlen samen, of uit één aangeklikt object) en deelt de gebruiker zelf in. Ontleden van
Revit-panelen en -stijlen tot een raster is een latere verbetering.

## Wat ik zou schrappen of uitstellen

- **RVT schrijven.** Er is geen begin van, het formaat is gesloten en verschilt per jaargang. Een IFC die Revit
  koppelt is de route; dat is voor het onderdelen-IFC al eens bevestigd in Revit 2026.5.
- **Een echte SKP-schrijver**, tot blijkt dat IFC of DAE in SketchUp niet volstaat.
- **Automatisch herkennen van de indeling** van een bestaand kozijn uit de onderlegger. Overnemen levert maat,
  plaats en soort; de indeling komt uit het gekozen type.

## Risico's

- **Licentie.** De Suite is LGPL-3.0-or-later; Frame Studio noemt AGPL-3.0 in Cargo en CC BY-SA 4.0 in
  `LICENSE`. `ofs-core` opnemen maakt het geheel AGPL. Dit moet eerst beslist zijn.
- **Eigenaarschap.** Kernwijzigingen en de modeller lopen via Quint, nieuwe types via Octaaf. De route buiten
  de kern beperkt dat, maar verrijking van de lezers raakt gedeelde code.
- **Kwaliteit van de onderlegger.** Kozijnen staan in modellen als deel van een wand, dubbel of als los blok.
  Handmatig aanklikken en de georiënteerde doos vangen dat op; volledig automatisch wordt het niet.
- **Bèta-lezers** (Archicad, Tekla, Allplan, Vectorworks) leveren onvolledige gegevens.
- **Browser.** Revit opent alleen op de desktop; kleur per eigenschap werkt nu niet in de browser.
- **De Suite beweegt.** Main is sinds 30 november herschikt (`crates/suite-domain`, `src/app/<product>/`);
  regelnummers in dit plan komen uit de oudere werkmap.

## Verschillen met het plan van 9 december

| Onderwerp | Plan 9 december | Bevinding |
|---|---|---|
| IFC als bron | "De betrouwbare route" | De Suite leest van een IFC-raam geen maten, eigenschappen, verdieping of wand |
| Maat en plaats | "Moet algemeen worden" | Bestaat alleen voor Revit; een georiënteerde doos ontbreekt geheel |
| Kozijnstaat | Bestaat, met NEN 3576-maatvoering | Is een tabel zonder tekening, aantal of paginering |
| Opgeslagen filter | Ontbreekt | Bestaat deels (selectiesets en regels), zonder EN/OF en afmeting |
| Frame-object in de Suite | Aanknopingspunt | Is houtskeletbouw; raam en deur zijn een doos zonder type |
| Open Precast | Niet gevonden | Bestaat: `open-precast-concrete-studio` |
| 3D-kozijn tonen | Stap 2, klein | `ofs-core` heeft geen mesh; 23-39 dagen voor het eenvoudigste niveau |
| IFC 2x3 | Nieuwe schrijver | Klein vanuit `ofs-core`, dat dichter bij 2x3 ligt dan de Suite |

## Open vragen

1. Welke licentie krijgt Frame Studio, en gaat `ofs-core` de Suite in?
2. Volstaat voor Revit een IFC-koppeling, en voor SketchUp een IFC- of DAE-import?
3. Tekenafspraken: merkcodering, kozijnstaat van buiten of van binnen gezien, titelblok.
4. Welke vijf onderleggers uit de praktijk zijn de proefmodellen?
5. Mag de kozijneditor voorlopig in Frame Studio blijven?
