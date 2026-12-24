# Open Frame Studio v2026.52.8

**Open-source kozijnontwerp voor de Nederlandse bouwketen.** De desktopapp combineert tekenen, projectgegevens en een beperkte IFC4-uitwisseling. Deze bètaversie is een ontwikkelstand, geen gevalideerd pakket voor producentencalculatie, normverklaringen of machineaansturing.

**Nieuw in 2026.52.8** · De [Uw-berekening](docs/verbeterlijst.md) rekent nu met de eigen Uf van elk profiel, met een toeslag voor roeden en desgewenst de Ψg van de glasleverancier. Snijwerk in stijl, dorpel en boog is echt uitgefreesd in 3D, IFC, IFCX en glTF, en de voeg met de wand staat in 3D. Het verticale schuifraam werkt ook in de vrije indeling, met een veerbalans op raamgewicht. **Let op:** de Uw van bestaande projecten kan veranderen, omdat profielen uit de bibliotheek eerst altijd met een Uf van 1,8 rekenden. Controleer waarden die je al hebt opgegeven.

**Nieuw in 2026.52.7** · Het [verticale schuifraam](docs/verbeterlijst.md) krijgt veerbalansen op de beslaglijst: twee per schuivend raam.

**Nieuw in 2026.52.6** · Het [verticale schuifraam](docs/verbeterlijst.md): een boven- en een onderraam die langs elkaar schuiven, met een smalle wisseldorpel en de kozijnstijl met scheidingslat in de doorsnede. Doorsneden arceren elk materiaal zoals het detailmodel (naaldhout enkel, loofhout gekruist, metselwerk, isolatie). De IFC-export geeft een ingelezen deur de draairichting van de deur zoals hij nu is.

**Nieuw in 2026.52.5** · Een project bewaar je nu als `.ofs` of als [`.ifcx`](docs/verbeterlijst.md); bij Opslaan als kies je het formaat. Een `.ifcx`-project bevat het hele bewerkbare project en de 3D-vormen, houdt vast wat andere software erin zette en voegt wijzigingen van een collega samen. Vliesgevels en kozijncombinaties gaan nu ook naar IFCX en komen uit een eigen bestand terug. **Let op:** de randstijlen van een vliesgevel liggen nu binnen de buitenmaat, ook in bestaande projecten; glas en regels in de randvakken worden daardoor korter. Versie 2026.52.4 en ouder kunnen een `.ifcx`-project niet als project openen.

**Nieuw in 2026.52.4** · OFS leest en schrijft nu [IFCX](docs/verbeterlijst.md), de opvolger van IFC: sparingen, ramen en deuren uit andere bestanden met vakken, kozijnvorm en draairichting, en een eigen project komt terug met profielen, kleuren, glas, beslag, paneelvulling, houtverbindingen, sierwerk en wandaansluiting. Vliesgevels en kozijncombinaties gaan nog niet naar IFCX. Verder is een ellips nu echt houtwerk en heeft een vouwdeur losse bladen; beslag en looprail van de vouwdeur ontbreken nog. **Let op:** zonder gekozen scharnierkant tekent OFS nu links, zoals het beslag al rekende; het tekenvlak toonde rechts.

**Nieuw in 2026.52.3** · Vrije en gebogen vormen zijn nu maakbaar ([overzicht](docs/verbeterlijst.md)): een passende verbinding per hoek, tussenstijlen die tegen de contour afkorten, zelf getekende stijlen, draaiende ramen in boogvakken, werkplaatsbladen per verbinding en DXF op ware grootte. De vrije indeling gaat naar IFC. Verder een gedeelde bedrijfsbibliotheek, de Uw uit de werkelijke tekening, een prestatieverklaring zonder geraden klassen en een offerte met aantallen. **Let op:** een merk dat vaker in het gebouw staat telt nu voor al zijn posities mee; calculaties en offertes van zulke projecten vallen daardoor hoger uit.

**Nieuw in 2026.52.2** · Sierkozijnen verder: het [hoefijzer](docs/verbeterlijst.md) met pen-en-gat, tussenstijlen en tussendorpels erbinnen, de vorktracering (een rondboogje boven elke kolom) en de zweepslag (tussenstijlen als een S). Verder glasruiten met echte bogen, sponningen en pennen in 3D bij een binnenboog, een zaaglijst voor vrije vormen en PDF-tabellen die binnen hun kolom blijven.

**Nieuw in 2026.52.1** · Sierkozijnen: de [binnenboog en het hoefijzer](docs/verbeterlijst.md), roeden in de vrije indeling, glasdelende roeden die het glas opdelen, snijwerk op de boog en uit DXF, en sierwerk in de prijs. Verder een scherm voor de tarieven, een exploded view in 3D en PDF-tekst in een ingesloten lettertype.

**Nieuw in 2026.52.0** · Spaans en Fins als volledige talen, de vingerlas voor kozijn- en vleugelhoeken, profielsets (instelling, standaard uit), een profiel 90° draaien in de profieleditor, en PDF-teksten met é, ü of × die niet meer verminkt op het blad komen.

**Nieuw in 2026.51.27** · [IFC-sparingen en draaiproeven voor het hele project](docs/draaiproeven.md), met maatvoorstellen per merk, vrije vakindelingen en BCF met obstakels.

**Nieuw in 2026.51.26** · [Projectaanpak en de 50 verbeterpunten](docs/projectaanpak.md) met gekoppelde maten, projectdetails, revisies, montagestudies en werkbonnen per positie.

**Nieuw in 2026.51.25** · [PDF-regels per IFC-positie koppelen](docs/orderverloop.md), beide draairichtingen in één IFC-proef vergelijken en transportafwijkingen per kozijn exporteren.

**Nieuw in 2026.51.24** · [Van kozijnstaat tot oplevering](docs/orderverloop.md) met lokale OCR, PDF- en IFC-vergelijking, bewerkbare vakken, randdetails, interne vrijgave, QR-werkbonnen en ordercontrole.

**Nieuw in 2026.51.23** · [Uitsneden rechtzetten](docs/onderlegger.md) met vier hoekpunten, eigen maat per aanzicht, optionele ruisfilter, deurvoorstellen en controle van onduidelijke vakmarkeringen.

**Nieuw in 2026.51.22** · [Kozijnen uit PDF en scans](docs/onderlegger.md) met controle van tussenstijlen, tussendorpels, vakken en draairichtingen vóór het aanmaken van merken.

**Nieuw in 2026.51.21** · [Orderregie en overzicht van de 40 ontwikkelpunten](docs/orderregie.md) met IFC-revisies, 3D-bewegingsproef en koppeling met Open BIM Suite.

**Nieuw in 2026.51.20** · [Wandlagen en draaiproeven](docs/projectregie.md) met voegmaten over de kozijndiepte, CSV per wandlaag, vleugelkeuze en meerdere obstakels.

**Nieuw in 2026.51.19** · [Projectregie](docs/projectregie.md) met sparingcontrole, maatvarianten, montage, revisievergelijking en overdracht naar Open BIM Suite.

**Nieuw in 2026.51.18** · [Contourcontrole, CAD-invoer en IFC-revisies](docs/contourcontrole.md) onder Project en in de profieleditor.

Built by the [OpenAEC Foundation](https://github.com/OpenAEC-Foundation) — accessible, professional-grade tools for Architecture, Engineering & Construction.

![Platform: Windows](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-blue)
![Built with Tauri 2](https://img.shields.io/badge/Built%20with-Tauri%202-FFC131)

> **Releasekanaal** — Open Frame Studio publiceert de actuele installers via GitHub Latest. De software is bedoeld voor ontwerp- en BIM-uitwisselproeven. [Releasecontroles](docs/release-readiness.md) · [GitHub Releases](https://github.com/OpenAEC-Foundation/open-frame-studio/releases)

> **Installeren en bijwerken** — Download de installer voor je besturingssysteem via de [laatste GitHub-release](https://github.com/OpenAEC-Foundation/open-frame-studio/releases/latest) en voer die uit. De OpenAEC Installer heeft Open Frame Studio op 19 november 2026 uit zijn catalogus verwijderd. [Wijziging in de Installer-catalogus](https://github.com/OpenAEC-Foundation/openaec-installer/commit/b6da4a008b1df85488a06b87daf039c7bbef864f)

> **Versie bumpen:** draai `node scripts/bump-version.mjs --next` voor het volgende `JJJJ.W.N`-nummer
> volgens de ISO-week in Nederland, of geef expliciet een nummer op (bijvoorbeeld `2026.46.0`).
> Het script werkt Cargo, Tauri, UI, beide lockfiles, losse webpagina's en de README-titel bij.
> Controleer daarna met `node scripts/check-version.mjs vJJJJ.W.N` en voeg releasenotities toe.

---

## What is Open Frame Studio?

Open Frame Studio is een desktopapp voor het tekenen, documenteren en uitwisselen van kozijnen. De Rust-kern wordt gedeeld met een beperkte browservariant. De cloud-API en losse werkvloerpagina's zijn nog niet aangesloten op dezelfde projectworkflow.

### Key Features

- **2D Kozijn Editor** — Interactive SVG editor with grid subdivision, drag handles, dimension lines, and cell-type assignment
- **Interactive Profile Editor** — Visual point-by-point cross-section editing with drag handles, edge splitting, mirroring, snap-to-grid, and undo/redo
- **AI Configurator Assistant** — Natural language kozijn design via OpenAI-compatible API (works with OpenAI, Ollama, or any compatible endpoint). Type "Maak een draaikiep 900x1400" and it creates the kozijn.
- **Template Library** — Pre-built templates: draaikiepraam, dubbel draaikiepraam, schuifpui, voordeur, melkmeisje, melkmeisje met bovenlicht
- **Profielbibliotheek** — Voorbeeldprofielen voor hout, aluminium, PVC en hout-aluminium; systeem- en leveranciersdetails vragen controle door een producent
- **3D Viewer** — Three.js-based 3D preview with frame extrusion and transparent glass panels
- **IFC4-uitwisseling (bèta)** — Los kozijn, project, beperkte typebibliotheek, afzonderlijke onderdelen en een indicatief IFC/JSON/CSV-overdrachtspakket. De gedetailleerde export accepteert momenteel rechthoekige kozijnen met vaste beglazing; de `OFS_`-eigenschappen zijn niet als NBVT ILS v2.0 gevalideerd.
- **DXF Export** — Tekeningen met maatlijnen; controleer maatvoering en bewerkingen vóór productie
- **PDF Kozijnstaat** — Professional kozijnstaat reports (PDF + Excel)
- **Werkplaatstekening** — A3 workshop drawings with title block and OpenAEC branding
- **Blender/Bonsai Integration** — Send kozijnen directly to Blender via TCP socket for IFC modeling
- **Undo/Redo** — Full snapshot-based undo/redo with Ctrl+Z / Ctrl+Y
- **OpenAEC Blueprint layout** — Frame Studio’s ribbon, workspace tabs, project explorer and properties panel follow the [Frame shell profile](https://github.com/OpenAEC-Foundation/OpenAEC-Blueprint/blob/2eb8a958bbfe864dea81237e8890cf2405620b7d/design/frame-layout-review.html). New installations start in light mode. Existing theme and panel preferences are retained.

### Materialen

| Categorie | Typen |
|---|---|
| **Hout** | KVT standaard profielen (54/67/78/90mm series), meranti, accoya, vuren, eiken, hardhout FSC, naaldhout |
| **Aluminium** | Standaard aluminium profielen |
| **Kunststof (PVC)** | Standaard PVC profielen |
| **Hout-Aluminium** | Combinatieprofielen |

---

## Changelog v2026.51.17 (2026-12-18)

- IFC-selectie koppelt losse glasvlakken, ramen, deuren en draairichtingssymbolen aan passende rechthoekige kozijnopeningen. Tussenstijlbreedtes en vakmaten volgen de geometrie. De lijst toont draairichtingen en de IFC-export vermeldt de bekende scharnierzijde.

## Changelog v2026.51.16 (2026-12-18)

- Eén IFC-selectieregel per kozijn met bijbehorende ramen en deuren. Zoek ook op de nummers van de onderdelen. De import herkent gekoppelde plaatsingen en unieke symbolische deurverwijzingen zonder eigen geometrie.

## Changelog v2026.51.15 (2026-12-18)

- In de IFC-selectie vormen kozijn, raam en glas één klikbare eenheid. Profielranden en diepte blijven zichtbaar. De import volgt ook geneste IFC-onderdelen.

## Changelog v2026.51.14 (2026-12-18)

- Windows kan één lokaal project en de gekozen Codex-rechten onthouden. De MCP-koppeling gebruikt automatisch de nieuwe sessiesleutel na een herstart. Zie [API en MCP](docs/API-MCP.md).

## Changelog v2026.51.13 (2026-12-18)

Met [Bestand → API / MCP](docs/API-MCP.md) verbind je een lokale assistent of script met het geopende project. De koppeling gebruikt een tijdelijke sleutel. Schakel naar keuze 2D/3D-bediening, aanmaken en wijzigen van merken of IFC-onderdelenexport in. Standaard is alleen lezen toegestaan na het starten.

## Changelog v2026.51.12 (2026-12-18)

- **IFC / Export → IFC-selectie** meet het kozijn in hele millimeters, herkent samengestelde vliesgevels en toont een klikbaar gebouwmodel. Controleer de indeling en draairichting waar de bron onvoldoende informatie bevat.
- **Merken** groepeert gelijke exemplaren bij overname. Een exemplaar kun je loskoppelen. Via **Kozijnmodel** lever je de gekozen merken met losse onderdelen op hun oorspronkelijke plaatsen. Het brongebouw blijft buiten de levering.
- **Grafische kozijnstaat** biedt buitenaanzichten, aantallen, A3/A4, bladstand, één tot twaalf merken per blad en een instelbare onderhoek. Een vraagteken wijst op een ontbrekende scharnierzijde.
- Bij **Nieuw project** kun je wijzigingen opslaan, verwerpen of annuleren. De app voorkomt dat twee nieuw-opdrachten tegelijk starten.

## Changelog v2026.51.11 (2026-12-17)

- De 3D-sectionbox heeft zes sleepgrepen, een middengreep en maatvelden. Shift met een greep verplaatst de box langs één as. Raam- en deurhout kun je tijdelijk uitlichten.
- In de profieleditor stel je de afstanden tot beide spouwbladen en de isolatie per zijde in. De isolatie volgt de dragers. Voeg aftimmerlatten, dagkantbekleding en vensterbanken toe in [Wand en voegen en Aftimmering](docs/Profielset-wandaansluiting.md).
- Afzonderlijke deurhoutmaten en [raamhoutstudies voor draaikiep en buitendraaiend](docs/Raamhout-en-sectionbox.md). Bij een bovenlicht kiest de doorsnede eerst het bewegende vak.

## Changelog v2026.51.10 (2026-12-17)

- Via **IFC-selectie → Naar export → Terugplaatsen in gebouwkopie** kun je gewijzigde kozijnen in een kopie van het hele IFC-model bewaren. Unieke Revit-typen met ondersteunde Brep-geometrie behouden hun IFC-koppeling. Zie de [retourproef en beperkingen](docs/IFC-retourproef-3032.md).
- IFC4X3_ADD2, verbeterde import van binnenkozijnen en export van bijzondere kozijnvormen.
- Uitgebreide raamhout- en glaslatvarianten en bediening voor spouwlatten en folies in de profieleditor.

## Changelog v2026.51.9 (2026-12-17)

- De werkruimten zijn gegroepeerd. De 2D-editor en 3D-viewer blijven direct bereikbaar. Het contrast van de bediening in de donkere modus is verbeterd en het programma heeft een nieuw icoon.
- Onder Productie kun je barcode-etiketten voor A4 en rollen indelen, vooraf bekijken en als sjabloon bewaren.
- Kies binnen- en buitenkleuren per onderdeel en pas een opgeslagen kleurcombinatie toe op meerdere kozijnen. Het aanzicht toont standaard de buitenzijde.
- Klik in de 2D-editor op een vak voor vrije indeling, vulling, glas en draairichting, op het hout voor profielkeuze en op een hoek voor de verbinding. Gebruik Ctrl+klik voor meerdere vakken en Ctrl+C en Ctrl+V om eigenschappen ook tussen compatibele kozijnen in hetzelfde project over te nemen.
- Voor een rechthoekig binnenkozijn met één deur zijn stomp en opdek beschikbaar, met onder meer een stofdorpel of een open onderzijde met tijdelijke stellat voor productie.
- De profieleditor toont buiten onderaan. Kies een sponningvorm en controleer de combinatie van kozijn, raam of deur, beglazing, latten en afdichting in de doorsnede. Stel de wandlagen, negge, spouwlatten en folies in en bewaar de samenstelling als profielset.
- Sjablonen en sets blijven lokaal op het apparaat. Toegepaste kozijninstellingen worden in het project opgeslagen. Sponningvoorbeelden en schematisch beslag zijn ontwerphulpen. Controleer leveranciersmaten en boormallen vóór productie.

## Changelog v2026.51.8 (2026-12-17)

- Basis, Randen en voor hout ook Dorpel, Sierdelen en Verbinding. Nieuwe rechthoekige houtkozijnen gebruiken standaard contramal met deuvels. Controleer de boormal apart.
- Binnen- en buitenkeuze bij nieuw kozijn. Randsets in de profieleditor, dragerdiepte, folies, gekoppelde DTS-neutsets. KVT 12.2 controle van oplegging en achterhout in de aansluitdetails. Geen productievrijgave.
- Inkoop toont glasmaten, een lokale productbibliotheek en filters. Barcodes staan bij Nieuw kozijn en de Kozijnstaat.
- 3D met zichtfilters en sectionbox. Detailboek met tijdelijke sneden per viewersessie, één per liggend A4. Print op 100%. De box begrenst de weergave, de snede gebruikt het volledige zichtbare model.
- Desktop IFC-selectie leest IFC4-ramen en deuren met maat en rechtopstaande lokale plaatsing. Controleer buitenblad, negge, beglazing en vakken voor verdere uitwerking. Export van alle projectkozijnen of een selectie behoudt projectposities, zonder de oorspronkelijke gebouwonderlegger.

## Changelog v2026.51.7 (2026-12-16)

- Bewerkbare merken, binnenkozijnen, aanzicht vanaf buiten, 3D-doorsneden en barcodeafdrukken.
- Leveranciersprofielen, gekoppelde scharnier- en slotbewerkingen en werkplaatstekeningen met maatcontrole.
- [Nemef 4119/17 en 4139/17](docs/Nemef-maatproef.md) met montagebladkeuze, EAN-, partij- en revisiecontrole en CAD-metingen. Alleen voor proef en maatcontrole. Geen CNC-vrijgave.

## Changelog v2026.51.6 (2026-12-16)

- Windows x64 controleert na het starten automatisch op een nieuwe versie. Via **Updates** in de titelbalk kun je ook handmatig controleren. Sla eerst je werk op. De app installeert na bevestiging een ondertekende update voor je eigen installatievariant.
- Gebruik voor de eerste overstap vanaf 2026.51.5 of ouder de [Windows-installer](https://github.com/OpenAEC-Foundation/open-frame-studio/releases/latest) voor dezelfde gebruiker of het hele systeem.
- Nieuwe werkplaatsdetails, historische contouren, dorpelprofielen, CAD-import en controles op verbindingen en brandveiligheid. De [orderproeven](docs/Orderproeven/Leeswijzer.md) vereisen aanvullende project- en machinevalidatie.

## Changelog v2026.51.5 (2026-12-16)

- **Manchet bij de stijlvoet.** Bij een deur op de Premax BU kun je onder Dorpel van de deur "Manchet bij de stijlvoet" aanvinken. De doorsnede tekent dan de manchet van sheet C-310: een dunne huls die uit de neus van de dorpel langs de buitenkant en de binnenkant van het kozijn omhoog loopt, met een lip over de stijl. Hij staat in de legenda met levering door derden.

Beperkingen: gemeten op sheet C-310 en als lijnen getekend (geen eigen deel); niet in de lijsten of de IFC-uitvoer; niet bij de Premax BI, Holonite en DTS.

## Changelog v2026.51.4 (2026-12-16)

- **Dorpels Holonite en DTS.** Naast de Premax BU en BI kun je bij Dorpel van de deur nu de Holonite (binnendraaiende deur, sheet C-324) en de DTS (buitendraaiende deur, sheet C-336) kiezen. Ze komen zoals de tekening ze heeft, als vaste samenstelling van dorpel en onderkant van het deurblad, zonder instelbare speling. De Holonite en DTS staan in de legenda als één dorpel en worden voor het grootste deel als lijnen getekend.

Beperkingen: de lijnen hebben geen nummer, levering of eigen deel; geen manchet; de dorpels staan niet in de lijsten of de IFC-uitvoer.

## Changelog v2026.51.3 (2026-12-16)

De deur in de doorsnede van de aansluiting, naar de sheets C-310 en C-313 van een afkijktekening:

- **Deurblad.** Een deur die aan een zijde van het kozijn grenst, wordt getekend als deurblad van 54 mm met de rand uit de tekening, in een buitensponning (24 mm achter de buitenkant) of in een binnensponning (de binnenkant 7 mm achter de binnenkant van het kozijn, de rand omgekeerd). Het blad staat niet in het hout van het kozijn.
- **Dorpel van de deur.** Per kozijn te kiezen onder Wand en levering: de kunststof dorpel Premax BU (buitendraaiend) of Premax BI (binnendraaiend), met afschot, trap en holle kamer, in de plaats van de onderdorpel van het kozijn. De speling tussen blad en dorpel is instelbaar.
- **Raam volgt het afschot.** Het raam in een sponning met afschot (een onderdorpel) volgt het afschot, zodat aan het lage einde geen spleet blijft.

Beperkingen: alleen de Premax-dorpels (de Holonite en DTS uit de tekening nog niet), geen manchet, geen glas of paneel in het deurblad, en de dorpel staat niet in de lijsten of de IFC-uitvoer.

## Changelog v2026.51.2 (2026-12-16)

Het draaiende raam in de doorsnede van de aansluiting, naar sheet C-101 van een afkijktekening:

- **Raam naast het kozijn.** Bij elke zijde waar een draairaam of draaikiepraam aan grenst tekent de doorsnede het raamhout (56 × 78), het glas en de glaslat in de sponning van het kozijn. Een buitensponning of binnensponning wordt uit het kozijnhout gelezen. De kop van het raam heeft dezelfde doorsnede als zijn stijl; de dorpel is in drie delen gezaagd.
- **Speling instelbaar.** Per kozijn onder Wand en levering: de speling buiten (3,1 mm) en binnen (4,9 mm), en hoe ver het raam achter de buiten- of binnenkant staat. Op een sponning met afschot volgt het raam het afschot.
- **Drager in de sponning.** De drager zit in de sponning van de muurzijde van het hout (een kalksponning of renovatiesponning) in plaats van tegen het vlak, en de gekozen muurzijde wordt getekend.
- **Eén doorsnede.** De doorsnede wordt op één plek gemaakt en komt in het paneel, als SVG en op het PDF-blad hetzelfde uit.

Beperkingen: het raamhout is nu vast 56 × 78; geen raam bij deuren of vaste ruiten; een glaslat aan de buitenzijde wordt niet getekend; de zaagsneden in de dorpel van het raam komen uit de tekening en volgen het afschot niet.

## Changelog v2026.51.1 (2026-12-15)

- **Werkplaatstekening in je taal.** Het blad Aansluiting op de wand volgt de taal van de app (Nederlands, Engels, Duits of Turks): titel, zijden, legenda met wie levert, opmerkingen en voettekst. De tekening zelf en het titelblok blijven Nederlands. In het Turks staan ş, ğ, ı en İ als s, g, i en I, omdat de ingebouwde PDF-letter die tekens niet heeft.

## Changelog v2026.51.0 (2026-12-15)

De aansluiting van een kozijn op de wand, uitgewerkt na een onderzoek naar spouwlatdetails bij houten kozijnen:

- **Eén drager per zijde.** Een spouwlat, rekje (een lat breder dan 100 mm), stelkozijn, bestaande lat of bestaand kozijn, met vrije maat, hout (standaard gegrond vuren) en verbinding met het kozijn. Daarbij een waterkering, afdichting per vlak (buiten, midden, binnen), folie binnen en buiten en onderdelen zoals waterslag, lood en kopschot. Projecten met een lijst latten of een enkele spouwlat openen met de spouwlat als drager.
- **Wand en levering.** Per kozijn de wand (buitenblad, spouw, isolatie, binnenblad, negge) en per onderdeelsoort wie levert: af fabriek, los, door derden of n.v.t. De regels van KVT katern 11 en BRL 0801 komen als opmerking, niets wordt geweigerd.
- **Lijsten.** Een lijst Aansluiting met drager, folie, afdichting, ankers en lood met zaaglengtes en overmaten, in de stuklijst, de XLSX en `aansluiting.csv`. Alleen wat je zelf levert wordt geteld.
- **Doorsnede.** Per zijde een doorsnede uit het model, met genummerde legenda, in het paneel, als SVG (1:5) en als tweede blad op de werkplaatstekening.
- **Profieleditor.** Een doorsnede opgebouwd uit een figuur aan de dagzijde, een figuur aan de muurzijde en de houtmaat, met sjablonen voor sponningen, waterhol, afschot, kalksponning en renovatiesponning. Afgeronde hoeken gaan niet meer verloren bij opslaan.
- **IFC.** De aansluiting als eigen objecten met `CPset_31.Onderdeel` volgens de NBvT-ILS Houten Kozijnen.

Beperkingen: de doorsnede staat alleen op de werkplaatstekening, niet op de kozijnstaat, en de teksten op dat blad zijn nog niet vertaald; alleen houten profielen worden getekend zoals ze zijn; er zijn nog geen eigen doorsneden voor renovatie, houtskeletbouw en stelkozijnen; waterslag, lood en kopschot staan in de lijsten maar nog niet in de tekening; de IFC-klassen zijn een keuze waar de ILS ruimte voor laat en zijn niet door een ILS-controle gehaald.

## Changelog v2026.50.4 (2026-12-11)

Sierkozijnen voor restauratie en monumentenzorg (#17), een eerste versie:

- **Sierdelen.** Kap, kroonlijst, console, rozet, sierlijst en onderstuk als eigen onderdelen van het kozijn, met maat, hout, plaats en aantal. Ze komen in de tekening, de lijst Sierdelen, de stuklijst en de IFC-uitvoer.
- **Roeden per vak.** Een raster, een waaier of eigen lijnen op het glas van een vak; elke roede stopt op de rand, ook in een boog of een rond raam. Met een roedenlijst.
- **Snijwerk.** Een motief op een dorpel, een stijl of een sierdeel, als reliëf of uitgezaagd, uit vijf ingebouwde motieven of een SVG-bestand. Met een lijst Snijwerk.
- **Bibliotheek.** Een startset van sierelementen en je eigen elementen en motieven, bewaard bij de app en als bestand te delen.
- **Ornamenten, paneelopbouw en vrije contour.** Ornamenten op het aanzicht, panelen met reliëf en verdelingen, en een vrije kozijnvorm (zweepslag, historische vormen of eigen punten).
- **Taatsraam.** Het type dat Pivot heette, heet nu Taatsraam; het tuimelraam heeft in het Engels, Duits en Turks de juiste naam gekregen.

Beperkingen van deze eerste versie: een sierdeel is een rechthoekig blok ter grootte van zijn blank en snijwerk een lijnentekening; roeden werken bij de rasterindeling; de prijscalculatie telt sierdelen, roeden en snijwerk nog niet mee.
## Changelog v2026.50.3 (2026-12-11)

- **Starttaal volgt het systeem (#20).** De app startte bij iedereen in het Nederlands. Hij start nu in de taal van het systeem (Nederlands, Engels, Duits of Turks) en anders in het Engels. Een taal die je in Instellingen kiest, blijft staan. Wie nooit zelf een taal koos en een Engelstalig systeem heeft, krijgt na deze update Engels; kies één keer Nederlands in Instellingen om dat blijvend te maken.
## Changelog v2026.50.2 (2026-12-11)

- **Elk nieuw kozijn een eigen merk (#15).** Elk nieuw kozijn kreeg merk K01 en elk sjabloon een vast merk. Een nieuw kozijn krijgt nu het eerstvolgende vrije merk met dezelfde letters (K01, K02; deuren D01, D02). Een kopie krijgt het volgende vrije merk na het origineel. Kozijnen uit een bestand of via de API houden hun eigen merk.
## Changelog v2026.50.1 (2026-12-11)

- **Deur met paneel als deurblad (#14).** Een deur was altijd een glasdeur. Bij een geselecteerde deur staat nu "Deurvulling" met de keuze glas of paneel (dichte deur), met type, materiaal, dikte, U-waarde en kleur.
- **Productie en prijs.** Een deur met paneel levert een regel in de paneellijst op de maat van de sponning en geen glas meer; de prijs volgt dat.
- **U-waarde, kozijnstaat en IFC.** De U-waarde rekent met het paneel in plaats van het glas, de kozijnstaat toont het paneel (de kolommen Types en Glass in de PDF waren leeg en zijn nu gevuld), en de IFC-export vermeldt vulling, materiaal, dikte en U-waarde van de deur.
## Changelog v2026.50.0 (2026-12-09)

- **Rekenfuncties via de eigen API.** `ofs-cloud --service` (de HTTP-dienst op de Rust-kern) biedt de berekeningen van de app nu ook als bewerkingen aan, beschikbaar via `/api/v1/operations` met een sleutel in `OFS_API_TOKEN`; zie `docs/supercloud-route-a.md`. (Bijdrage van Maarten Vroegindeweij.)
- **Documentatie.** Raming voor het porten van de 3D-opbouw en de profielloader naar Rust (`docs/raming-3d-opbouw-en-profielloader-rust.md`) en een prompt om de feedbackknop zonder GitHub-account in andere OpenAEC-apps in te bouwen (`docs/prompt-feedbackknop-andere-apps.md`).
- De desktopapp zelf is functioneel ongewijzigd ten opzichte van v2026.48.6.

## Changelog v2026.48.6 (2026-11-27)

- **Feedbackdialoog gelijkgetrokken met Open BIM Suite.** Optionele naam, "Hoe bevalt het?" (gefrustreerd, neutraal of blij) en de toelichting dat alleen je invoer en de appversie worden verstuurd, niets van je model. E-mail blijft optioneel omdat de melding een openbaar GitHub-issue wordt.

## Changelog v2026.48.5 (2026-11-27)

- **Feedback zonder GitHub-account.** De feedbackknop (titelbalk en Bestand-menu) opent een eigen dialoog en verstuurt de melding via Open Feedback Studio, net als de andere OpenAEC-apps. De service maakt zelf het issue in `open-frame-studio` en geeft de link terug. Je kiest het soort melding (fout, idee, vraag), schrijft je tekst en vult optioneel een e-mailadres in voor een reactie. Het dialoog meldt vooraf dat het issue openbaar wordt en welke context meegaat (versie, platform, taal); je e-mailadres komt niet in het issue. Vertaald in Nederlands, Engels, Duits en Turks.
- De CSP van de desktopapp staat het feedbackdomein toe.

## Changelog v2026.48.4 (2026-11-24)

- In het vooraanzicht volgt de gestippelde buitenlijn van de spouwlat de dikte aan elke ingeschakelde kozijnzijde. Bij een profiel van 121 × 33 mm is de uitsteek dus 33 mm. Aangrenzende latten sluiten aan op de buitenhoek.
- De A3-werkplaatstekening toont de vrije vakmaten en de hartpositie van tussenstijlen vanaf links en tussenregels vanaf onder. Bij ronde en getoogde kozijnen volgen de vakmaten de dagcontour.
- De release bevat de bijgewerkte 4K-demofilm *Open Frame Studio* met Nederlandse vrouwenstem. [Download de demofilm](https://github.com/OpenAEC-Foundation/open-frame-studio/releases/download/v2026.48.4/Open.Frame.Studio_Demofilm_4K_NL.mp4)

## Changelog v2026.48.3 (2026-11-24)

- De liggende A3-werkplaatstekening neemt tussenstijlen en tussendorpels uit het 2D-aanzicht over. Bij rechthoekige kozijnen staan vaknummer en vulling op de overeenkomstige plaats, ook bij een plaatselijke vakverdeling.

## Changelog v2026.48.2 (2026-11-24)

- Een spouwlat is per zijde in te stellen en te verwijderen. De 2D-tekening toont bij rechthoekige kozijnen de spouwlat aan de gekozen zijde. Na opslaan en heropenen blijven de overige zijden leeg als daar geen spouwlat is gekozen.

## Changelog v2026.48.1 (2026-11-24)

- De twintig werkruimten gebruiken de Frame-specifieke OpenAEC Blueprint. Het lint groepeert opdrachten bij een smal venster en onthoudt welke groepen en tabbladen de gebruiker zichtbaar houdt.
- De 2D-editor en de 3D-viewer delen de projectverkenner en het eigenschappenpaneel. Bij wisselen van thema volgen de achtergrond en het raster van de 3D-viewer de nieuwe kleuren. De camerastand blijft behouden.
- Nieuwe installaties starten in het lichte thema. Een bestaande themakeuze en opgeslagen paneelbreedtes blijven beschikbaar. De zelfstandige configurator, werkvloer en AR-preview gebruiken dezelfde vormgeving.

## Changelog v2026.47.2 (2026-11-20)

- De onderdelen-IFC schrijft de zichtbreedte en zichthoogte van ruiten in de juiste standaardvelden. Beglazing is selecteerbaar als `IfcWindow` met `CPset_31.Onderdeel = Ruit`. De noordrichting heeft twee componenten.
- Na een materiaalwissel gebruikt de IFC-export de tussenstijlbreedte van het gekozen profiel. De zaagoptimalisatie verdeelt verschillende profielartikelen over aparte handelsstaven.
- Afgekeurde beglazing is herkenbaar in de glaslijst. Inkoop sluit die regels uit en de producentenoverdracht meldt welke ruit eerst gecorrigeerd moet worden.

## Changelog v2026.47.1 (2026-11-19)

- Kunststof en aluminium kozijnen gebruiken de maten en dichtingsniveaus van het gekozen profielsysteem. Een los aanslagprofiel tegen de dagkant krijgt eigen stukken, booglengtes en zaaghoeken in de kortlijst.
- Het beslag volgt de draaiwijze, de scharnierzijde en de beschikbare montageruimte van elke vleugel. Bij het spiegelen blijven handmatige krukhoogte en aantallen behouden.
- De 3D-doorsnede toont de aansluiting van vleugel, aanslag en rubbers. De beslag- en rubberlijsten en de PDF-, Excel- en CSV-uitvoer vermelden de bijbehorende stukreferenties.

## Changelog v2026.47.0 (2026-11-19)

- Bij ronde en getoogde kozijnen volgen de glassponningen, glaslatten en draaiende vleugels de boog. De glaslijst vermeldt de bijbehorende glasmaat.
- De houtkortlijst geeft stralen, booglengtes, kopse rondingen en zaaghoeken voor kozijnhout, raamhout, tussenstijlen en tussendorpels.
- Pen-en-gatverbindingen worden per houtdeel berekend. Bij de boogvoeten en de twee naden van een rond kozijn kun je per verbinding de penzijde en penlengte kiezen. De houtkortlijst en de PDF-, Excel- en CSV-uitvoer koppelen de penlengte, gatdiepte en zaaghoek aan het juiste uiteinde.
- Met **Pen-en-gat bekijken** in de 3D-viewer schuif je de houtdelen uit elkaar om de schouders, pennen en blinde gaten te bekijken.

## Changelog v2026.46.2 (installer-prerelease, 2026-11-13)

- **IFC-export blijft werken na een maatwijziging.** Vakmaten werden bij maat-, profiel- en vakmaatwijzigingen herschaald zonder de tussenstijlen mee te rekenen, waardoor de maatketen niet meer sloot en elke IFC-export en producentenoverdracht werd geweigerd (1200 → 1210 mm was al genoeg). De keten sluit nu altijd; een getypte vakmaat blijft exact staan en de overige vakken vangen het verschil op. De browserversie herschaalt nu ook kozijnen met meerdere vakken.
- **IFC-weigeringen worden vooraf uitgelegd.** Vrije indeling, aanbouw en niet-rechthoekige kozijnen worden gemeld vóór het opslaan-dialoog, met de naam van het kozijn. LOD 300 met draaiende delen of deuren valt automatisch terug op LOD 200, met melding. Nieuwe knop **Terug naar raster** in de eigenschappen als herstelpad voor de vrije indeling.
- **Glasmaat in de sponning.** Kozijnen zonder gekozen profiel gaven dagmaat − 8 mm (een ruit kleiner dan de opening). Glas en glaslatten rekenen nu met de sponning uit het profiel of de materiaalnorm (hout 17, PVC 20, alu 25 mm): hout geeft dagmaat + 24 mm, gelijk aan een expliciet gekozen profiel. Het producentenpakket krijgt zo een bestelmaat die niet kleiner is dan de zichtmaat.

## Changelog v2026.46.1 (installer-prerelease, 2026-11-09)

- SuperCloud Route A in ontwikkeling: een browserbundel met relatieve WASM-bestanden, een Docs-adapter voor `.ofs` openen/opslaan met versiecontrole en alleen-lezen, plus drie alleen-lezen `frame_*`-assistenttools. Echte werkplekintegratie en desktop-MCP-pariteit vragen nog acceptatie.
- Docker-imageworkflow uit de Blueprint-template toegevoegd. Deze bouwt de grafische Linux-app uit de `.deb` van dezelfde release, test stream/gezondheid en publiceert na slagen een ondertekende GHCR-image. De GitHub-containerproef moet nog slagen voordat de image als beschikbaar geldt.
- De releaseworkflow herstelt de GitHub-rechten voor conceptrelease-assets en koppelt conceptreleases expliciet aan de juiste tag.

## Changelog v2026.46.0 (installer-prerelease, 2026-11-09)

- Een project opslaan als `.ofs` of als `.ifcx`. Het `.ifcx`-bestand bevat het hele bewerkbare project én de 3D-vormen, en bewaart wat andere software erin zette. De IFCX-export blijft los daarvan en bevat geen bewerkbaar project of offertes.
- IFCX-export (IFC5 in ontwikkeling, alfa) van het project op het gedeelde [OpenAEC-schema](https://github.com/OpenAEC-Foundation/ifcx-schema): kozijnen, kozijncombinaties, vliesgevels, vakken, glas en zaaglijst met vormen per onderdeel.
- IFCX-import van sparingen, ramen en deuren in de IFC-selectie, ook uit een model dat over meer bestanden is verdeeld. Een sparing wordt een kozijn met instelbare ruimte rondom en afstand tot de buitenkant van de wand. Kozijnvorm, vakken en draairichting komen mee voor zover het bestand ze bevat of de vorm ze laat zien; wat ontbreekt staat bij het kozijn. Uit een eigen IFCX-bestand komen ook kleuren, glas, roeden, beslag, materiaal en profielen terug, met de eigen profielen die het kozijn gebruikt.
- IFC4-export voor één kozijn, projectkozijnen, een beperkte `IfcWindowType`-bibliotheek en een onderdelenproject met stabiele `GlobalId`'s. Ongeschikte vormen en indelingen worden vóór bestandsschrijven afgewezen; LOD400 is uitgeschakeld totdat profiel- en verbindingsdetails zijn uitgewerkt.
- Indicatieve producentenoverdracht met onderdelen-IFC, `overdracht.json` en `onderdelen.csv`. De kruisverwijzing koppelt IFC-onderdelen aan zaag- en glaslijstregels; zij is geen importadapter of CNC-vrijgave.
- Normcontroles zijn een indicatieve voorcontrole. De CNC-weergave toont zaagsneden als preview; generieke G-code-export is geblokkeerd totdat producentprofielen en machinebewerkingen zijn gevalideerd.
- IFC-inspectie en wijzigingsvergelijking op identiteit; een eigen onderdelen-IFC kan beperkt worden hersteld als bewerkbaar basisproject. Ontbrekende productiegegevens worden daarbij niet ingevuld.
- Een visuele linkimport van het onderdelenmodel is in Revit 2026.5 uitgevoerd. Tekla, SketchUp, hsbDesign, native bewerkbaarheid en producentencalculatie vragen nog acceptatieproeven. Zie het [acceptatieprotocol](docs/ifc-acceptatie-revit-tekla-sketchup-hsbcad.md).
- De desktop- en webfunctionaliteit lopen nog uiteen. Zie [release-readiness](docs/release-readiness.md) voor de vereiste bouw-, test- en uitwisselcontroles.

---

## Changelog v0.6.0 (2026-07-14)

### Vrije 2D-editor = bron van waarheid, 3D en zaaglijst volgen 1-op-1
- **Hoofd-editor is nu de vrije tekeneditor** — elk kozijn met één knop om te zetten ("Vrije indeling activeren"); vak klikken → vullingpaneel (glas/raam/deur/paneel/borstwering, scharnierzijde, draairichting, glaslat, beslag); Ctrl+klik plaatst een tussenstijl op de klikpositie (Ctrl+Alt = tussendorpel); deellijnen slepen; undo/redo over de hele indeling
- **Proto → toepassen is 1-op-1** — de proto-tab tekent op de echte kozijnmaten en profielbreedte; toepassen ververst direct geometrie, maatvoering en 3D
- **3D volgt het model exact** — getrapte omtrek (melkmeisje) met dorpel onder het zijlicht en metselwerk i.p.v. een gat; verstek-hoeken (alu/PVC) echt op 45° afgekort; glas ín de sponning; vleugels als echte raamhout-/deurhout-extrusies; stolp = twee vleugels + stolpnaald
- **Zaaglijst = tekening** — layout-kozijnen krijgen een eigen ledenresolutie: doorlopende tussenstijlen, borstweringdorpel, per vak glas/vleugel/paneel/glaslatten; verstek besteld over de lange punt (ook bij default-verbindingen)
- **Verbindingen volgens verbindingsleer** — hout: dorpels doorlopend, stijlen ertussen gepend (KVT katern 15), haakse naden; PVC/alu: 45°-lasnaad, T-stijlen recht gecontramald; beslistabel + bronnen in `docs/verbindingsleer.md`; bewuste keuze in het verbindingenpaneel wint nu altijd van het materiaal-default
- **NL-tekenconventies (VKG 1.8)** — buitenaanzicht met draaisymbolen: brede zijde = scharnierzijde, doorgetrokken = naar buiten, streeplijn = naar binnen, pijl = schuivend
- **Vulling-instellingen blijven bewaard** — glaslat/draairichting/beslag overleven nu opslaan, kozijnwissel en undo (backend-model uitgebreid)
- **Maatketting sluitend** — kolom/rij toevoegen reserveert de dividerbreedte; browser kan nu ook dorpel- en lidprofielen instellen
- **CI draait `cargo test`** — 104 tests, waaronder regressietests op al het bovenstaande

---

## Changelog v0.5.2 (2026-07-09)

### Veldtest — 11 punten
- **Dubbelklik op vakvulling** — voegt geen ongewilde deellijn meer toe; bewerkingen resetten de zoom/pan niet langer (auto-fit alleen bij een nieuw kozijn)
- **Kleuren mee naar selectie** — gekozen RAL-kleur wordt nu optimistisch opgeslagen én in 2D en 3D getekend (backend gaf het kozijn ongewijzigd terug)
- **Vakken uitwisselen** — nieuwe ⇄-knop wisselt de inhoud van twee vakken in de vrije indeling
- **Vakvulling-diepte** — nieuw inzet/diepte-veld (`setbackMm`) per paneel, verwerkt in de 3D-plaatsing
- **Sjablonen kunststof + aluminium** — VEKA, Kömmerling, Reynaers CS 77, Schüco AWS 75.SI+ (verstek-hoeken)
- **Houtprofielen opgeschoond** — merk-clones verwijderd (goemaat/weekamp/webo/hebo/raamwerk), alle hout generiek
- **Hout aangevuld** — bovendorpel (waterhol), tussendorpel/kalf, glasroede 32×12 (gebronde KVT-maten)
- **Raamhout gecorrigeerd** — niet-bestaande `54×67` overal vervangen door KVT-`69×90`, sash-default 69mm, opdek-variant
- **Hoekverbindingen** — één gedeelde hoek-helper voedt zaaglijst én tekening; verstek-polygonen (alu/PVC), stijl-doorloop (hout)
- **Melkmeisje** — correct als deur + zijlicht met borstwering (metselwerk) eronder, getrapte omtrek; niet langer een raam met een leeg gat

### Versiebeheer
- **Eén bron van waarheid** — UI leest de versie uit `package.json`, `ofs-cloud` uit `CARGO_PKG_VERSION`
- **`scripts/bump-version.mjs`** — bumpt de versie in één commando overal (Cargo/package.json/tauri/ofs-web/README)

---

## Changelog v0.4.0 (2026-04-08)

### Rendering Overhaul
- **Arc/boog rendering herschreven** — correcte wiskundige berekening (center_y, acos hoeken, SVG sweep-flag), boog gaat nu naar boven
- **Rond kozijn** — 360° gesplitst in twee semicirkels, gevulde donut-rendering met outer + inner cirkel
- **Stijlen clippen** — bij getoogde kozijnen starten stijlen op de boogaanzet (arch_height), niet meer op y=0
- **Sponninglijnen** op alle frame members — 17mm offset lijn toont de sponning/glasgroef
- **Raamhout realistisch** — 3-laags rendering: buitenkant, sponninglijn, glaslatlijn (stippel) per EN standaard
- **Deurhout realistisch** — dikke onderdorpel (150mm), drempellijn, zelfde 3-laags detail
- **EN 12519 opening symbolen** — draai (driehoek basis=scharnier, punt=kruk), kiep, draai-kiep, schuif
- **Scharnier- en kruk-indicatoren** — kleine cirkels aan scharnierkant, T-lijn aan krukkant

### Maatvoering (NEN 3576)
- **3-niveau systeem** — Niveau 1: houtdiktes + vakmaten (complete maatketen), Niveau 2: dagmaat, Niveau 3: buitenwerkse maat
- **Rechts-labels 90° geroteerd** — geen overlap meer bij verticale dimensies
- **Invoerveld vergroot** — 100/zoom breed, font schaalt mee met zoom

### Nieuwe Features
- **Hoekoplossingen UI** — JointPanel met 4 hoeken (pen/slis, verstek, contramal, stomp), quick-apply knoppen, kleurgecodeerde canvas-indicatoren
- **Eigen sjablonen** — "Opslaan als sjabloon" knop in ribbon, dynamische lijst met ingebouwd + custom
- **Profielbibliotheek browser** — "Laden uit bibliotheek" in ShapeManager, laadt profiel parameters
- **Vrij tekenen profielen** — freeform drawing mode: sleep punten, dubbelklik = punt toevoegen, verwijder punten, undo, 5mm snap-grid
- **Houtsoort per onderdeel** — per-member materiaal velden (top/bottom/left/right_material) in datamodel
- **Sash profiel selector gewired** — raam/deur profielen nu wijzigbaar via dropdown (was TODO)

### Data Verbeteringen
- **21 profiel JSONs verrijkt** — alle ~65 profielen (hout, aluminium, PVC, hout-alu) hebben nu L-vormige sponning cross-sections
- **Profiel doorsnede** — hatch pattern en sponning annotatie in ProfileCrossSection component
- **Edge/spouwlat indicatoren** — paarse stippellijnen op canvas per frame-zijde
- **Default 4 hoekverbindingen** — elk nieuw kozijn start met 4 pen/slis joints

### Bugfixes
- **Calculatie tabel** — 5 verkeerde i18n keys gecorrigeerd, colgroup herbalanceerd naar 100%
- **3D Viewer** — `$state()` reactivity fix, WebGL detectie, deep change tracking via JSON serialisatie
- **AI Assistent** — default Ollama endpoint, gedetailleerde foutmelding met oplossingsrichtingen
- **ArchedTrapezoid** — toegevoegd aan is_arched check (geen dubbel bovendorpel meer)

---

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop framework | [Tauri 2.0](https://v2.tauri.app/) |
| Frontend | [Svelte 5](https://svelte.dev/) + [Vite 6](https://vitejs.dev/) |
| Core logic | Rust (`ofs-core` crate) |
| 2D Editor | SVG (reactive Svelte bindings) |
| 3D Viewer | [Three.js](https://threejs.org/) |
| Export / Import | Native Rust in `ofs-core` (IFC, DXF, PDF, glTF, XLSX, CSV) |
| Styling | OpenAEC Design System (CSS custom properties) |

---

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Tauri CLI 2](https://v2.tauri.app/start/prerequisites/) voor `cargo tauri` en de systeembibliotheken die Tauri op het gekozen platform vereist

### Build from Source

```bash
# Clone the repository
git clone https://github.com/OpenAEC-Foundation/Open-Frame-Studio.git
cd Open-Frame-Studio

# Install frontend dependencies
cd ui && npm ci && cd ..

# Run in development mode
cargo tauri dev

# Build for production
cargo tauri build
```

### Browser Preview (no Tauri required)

```bash
cd ui && npm run dev
```

`npm run dev` laat de interface zien zonder desktopbackend en gebruikt alleen een WASM-bundel als diens versie overeenkomt met de UI; anders toont de app een herkenbare demo-preview. Een actuele browserbuild met `ofs-wasm` wordt gemaakt met `npm run build:web`; daarvoor zijn `wasm-pack` en de Rust-target `wasm32-unknown-unknown` nodig.

**Webbeperking:** de browser heeft geen volledige desktoppariteit. Bestandsimport/-export en meerdere project-, vliesgevel-, calculatie- en productiecommando's hebben daar nog geen echte implementatie. Gebruik de browserweergave niet als bewijs van een werkende producentenworkflow.

### Een Linux-download verifiëren

Voor releases met Sigstore-bijlagen download je het Linux-pakket en het gelijknamige bestand met `.sigstore.json` erachter. De releaseworkflow ondertekent de DEB, AppImage en RPM afzonderlijk. De GitHub-build vermeldt bij **Verify downloaded Linux packages** de workflow-identiteit en de broncommit. Vul de releasetag en bestandsnaam in en controleer met Cosign 3 en GitHub CLI.

```bash
read -rp 'Releasetag: ' tag
read -rp 'Naam van het gedownloade pakket: ' package
repo=OpenAEC-Foundation/open-frame-studio
ref=refs/heads/main  # Gebruik refs/tags/$tag als de build door een tagpush is gestart.
commit=$(gh api "repos/$repo/commits/$tag" --jq .sha)
cosign verify-blob --bundle "$package.sigstore.json" \
  --certificate-identity "https://github.com/$repo/.github/workflows/release.yml@$ref" \
  --certificate-github-workflow-sha "$commit" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$package"
```

De bundel bevat het certificaat en het transparantielogbewijs. [Sigstore-documentatie voor bestandsverificatie](https://docs.sigstore.dev/cosign/verifying/verify/)

### Docker voor OpenAEC SuperCloud

De [Docker-image-workflow](.github/workflows/docker-image.yml) bouwt na een geslaagde installerrelease een container **uit de `.deb` en containertemplate van diezelfde releasecommit**. De gewone Linux-desktopapp draait daarin als niet-rootgebruiker op een virtueel scherm en is via één HTTP-poort te bekijken. De workflow controleert het app-proces, `GET /gezond`, een screenshot van de stream en het geheugengebruik voordat hij de image naar GHCR pusht. De [v2026.46.1-containerproef](https://github.com/OpenAEC-Foundation/open-frame-studio/actions/runs/42686749360) is geslaagd; de [schermafdruk](docs/release-evidence/v2026.46.1-docker-stream.png) toont de gestreamde app. Een release met deze containertemplate kan ook handmatig via de workflow en zijn `tag`-invoer worden verwerkt.

De [containerrun voor v2026.50.0](https://github.com/OpenAEC-Foundation/open-frame-studio/actions/runs/48339262555) publiceerde de linux/amd64-image met Cosign-handtekening, bouwattest en SPDX-SBOM, en testte zonder netwerk de ingestelde taal en het thema, openen en opslaan van een gemount project en een geauthenticeerde MCP-aanroep. Het gemeten rustgeheugen was 383,8 MiB. Elke release krijgt een image met zijn eigen versietag; `latest` schuift alleen mee met een stabiele release en kan dus achterlopen op een pre-release. Op 11 december 2026 vereiste GHCR nog aanmelding voor een pull-token: gebruik een account met leestoegang en `docker login ghcr.io`. De zichtbaarheid van het pakket en de proef op de echte SuperCloud staan nog open in [issue #8](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/8).

```bash
docker run --rm -p 127.0.0.1:3000:3000 -v "$PWD":/openaec -v ofs-config:/config ghcr.io/openaec-foundation/open-frame-studio:latest
```

Open `http://localhost:3000`. De tag `latest` volgt de laatste volledige containerrelease. Voor reproduceerbare installaties kun je de versie of digest uit de releasenotities gebruiken. De desktop draait als UID 1000. Geef deze gebruiker schrijftoegang tot de gemounte werkmap. Plaats de stream bij servergebruik achter de authenticatieproxy van de SuperCloud.

| Instelling in deze bronversie | Gebruik |
| --- | --- |
| `/openaec`, `/config` | Openen, opslaan en exporteren beginnen in de werkmap. Het configuratievolume bewaart de voorkeuren. |
| `OPENAEC_OPEN` | Opent een leesbaar `.ofs`- of `.ifcx`-bestand onder `/openaec`, bijvoorbeeld `-e OPENAEC_OPEN='Projecten/Voordeur.ofs'`. Opslaan werkt hetzelfde bestand bij. |
| `OPENAEC_LANG`, `OPENAEC_THEME` | Starttaal `nl`, `en`, `de` of `tr` (ook regiocodes zoals `en-GB`). Kies `default`, `light`, `dark`, `blue`, `amber-navy`, `warm-ember` of `highContrast` als thema. Een ingestelde waarde geldt bij iedere start. Bij weglaten gelden de opgeslagen voorkeuren. |
| `OPENAEC_SCREEN`, `OPENAEC_RESTART` | Schermmaat (standaard `1920x1080`) en automatisch herstarten van de app (`1` aan, `0` uit). |
| `OPENAEC_MCP_TOKEN_FILE` | Activeert de alleen-lezen MCP-service. Mount een alleen-lezen secret, bijvoorbeeld in `/run/secrets/ofs-mcp`, en geef dit pad door. Een token van `openssl rand -hex 32` is geschikt. |

Verbind de SuperCloud-assistent binnen het afgeschermde containernetwerk met `http://<containernaam>:3001/mcp` en de header `Authorization: Bearer <token>`. Publiceer alleen de streampoort. De MCP-service leest per aanvraag de laatst opgeslagen versie van het startbestand en gebruikt dezelfde `frame_*`-tools als de desktopadapter. Voor een andere projectkoppeling start je een container met de gewenste `OPENAEC_OPEN`. De HTTP-route accepteert serververkeer zonder browser-Origin.

Starten, modelleren, opslaan en de MCP-berekeningen werken zonder uitgaand internetverkeer. Updates komen via de containerimage. De optionele assistent gebruikt op aanvraag het ingestelde modelendpoint (standaard `localhost:11434`), de Blender-koppeling gebruikt `127.0.0.1:9876` en de help- en feedbackknoppen openen GitHub. De [containertest voor pull requests](.github/workflows/container-smoke.yml) controleert de grafische sessie, het opslaan van het startproject en een MCP-aanroep in een container met het externe netwerk uitgeschakeld.

---

### SDK, reken-API en SuperCloud

Voor een indicatieve calculatie van een vastbeglaasd houten kozijn zijn een native SDK voor Windows en Linux en een stateloze HTTP-service beschikbaar in de bron. Dezelfde rekenkern wordt gebruikt door de desktopapp. [SDK en extern voorbeeld](ofs-sdk/README.md) · [HTTP-contract en AWS-configuratie](packaging/aws/README.md)

Een SuperCloud-werkplek kan projecten via Docs openen en opslaan. De assistent kan de kozijnen uitlezen en hun oppervlakte berekenen. Dezelfde vier tools zijn beschikbaar in Claude Code. [SuperCloud-installatie en test](docs/supercloud-route-a.md) · [Claude Code instellen](packaging/mcp/README.md) · [Platform- en releasecontroles](docs/ecosystem-capability-matrix-2026.48.4.md)

## Project Structure

```
Open-Frame-Studio/
├── Cargo.toml              # Rust workspace root
├── ofs-core/               # Pure Rust library (no Tauri dependency)
│   └── src/
│       ├── kozijn.rs       # Core data model
│       ├── geometry.rs     # 2D/3D geometry computation
│       ├── grid.rs         # Grid subdivision + templates
│       ├── profile.rs      # Profile definitions
│       ├── validation.rs   # Business rules
│       ├── export/         # Native export — IFC, DXF, PDF, glTF, XLSX, CSV
│       └── import/         # Native import — IFC, DXF profiles, supplier catalogs
├── src-tauri/              # Tauri application
│   └── src/
│       ├── main.rs         # Entry point + command registration
│       ├── state.rs        # Application state
│       └── commands/       # Tauri IPC commands
├── ofs-wasm/               # Browserbinding van ofs-core; eigen build nodig
├── ofs-cloud/              # Headless calculatie-API en lokaal projectprototype
├── ofs-sdk/                # Windows-DLL en Linux-library met C-ABI
├── ofs-web/                # Losse prototypepagina's voor configuratie/werkvloer
├── ui/                     # Svelte frontend
│   └── src/
│       ├── App.svelte      # Main app with workspace tabs
│       ├── components/     # Shell, Editor, Panels, Profile Editor, Viewer3D
│       ├── stores/         # Svelte stores (project, kozijn, profiles, AI assistant, history)
│       ├── styles/         # OpenAEC design tokens & themes
│       └── lib/            # Tauri invoke wrapper, AI tools en beperkte browseradapters
└── profiles/               # Profile library (JSON)
    ├── wood/               # Houten profielen
    ├── aluminum/           # Aluminium profielen
    ├── pvc/                # PVC profielen
    └── wood-aluminum/      # Combinatieprofielen
```

---

## Internal Units

All dimensions are stored in **millimeters** (kozijnindustrie standaard). The UI can display in mm or meters.

---

## Standards

- **IFC4** — toegepast voor de ondersteunde kozijn- en onderdelenexport; conformiteit en importgedrag worden per doelpakket getoetst
- **NBVT ILS Houten Kozijnen v2.0** — referentie voor een toekomstige veld-voor-veld toets; de huidige `OFS_`-eigenschappen claimen geen ILS-conformiteit
- **Bbl/KVT/CE** — bestaande controles zijn indicatief; zij vervangen geen projectspecifieke normbeoordeling, gevalideerde DoP of producentverklaring

---

## Contributing

Contributions are welcome! Please open an issue or pull request.

---

## License

De repository bevat momenteel tegenstrijdige licentievermeldingen: [LICENSE](LICENSE) en eerdere README-versies noemen CC BY-SA 4.0, terwijl Cargo-metadata en schermen AGPL-3.0 noemen. De projecteigenaar moet de bedoelde licentie vastleggen voordat een nieuwe binaire release wordt gepubliceerd.

© 2026 OpenAEC Foundation

---

## Related Projects

- [Open Field Studio](https://github.com/OpenAEC-Foundation/Open-Field-Studio) — Construction inspection & QA tool
- [Open PDF Studio](https://github.com/OpenAEC-Foundation/open-pdf-studio) — PDF editor & annotator
- [Open Heatloss Studio](https://github.com/OpenAEC-Foundation/open-heatloss-studio) — Heat loss calculations (ISSO 51:2023)
- [building.py](https://github.com/OpenAEC-Foundation/building.py) — Python library for BIM modeling
