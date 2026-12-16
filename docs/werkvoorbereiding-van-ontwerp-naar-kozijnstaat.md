# Van ontwerp naar kozijnstaat

Onderzoek en implementatie voor Open Frame Studio, 15 december 2026

## Praktijkproef voor een werkvoorbereider

Open een project met een deur met zijlicht boven een gemetselde borstwering, een gesloten paneel en een vast glasvak. Kies **Kozijnstaat**.

1. Zoek op profielnaam, merk, kozijnnaam, glastype of melding. Kies eventueel een materiaal. De totalen onderaan volgen de zichtbare merken. Glasoppervlak komt uit de productielijst en wordt pas na het optellen afgerond.
2. Zet **Met aandachtspunten** aan. Een dubbel merk blijft zichtbaar als de tweede regel door het materiaalfilter buiten beeld valt. Vergelijk ook de kozijnnamen.
3. Klik op een merk. Vergelijk de stuknummers van de zaagstukken, ruiten en panelen. Controleer bij gevormd glas ook de contour in de glaslijst. Breedte en hoogte begrenzen de vorm en zijn op zichzelf onvoldoende om te snijden.
4. Open **2D Editor** bij de regel om het kozijn te bewerken. Ga terug naar de kozijnstaat voor een nieuwe berekening.
5. Gebruik **Selectie als CSV** voor een overzicht van de gefilterde merken met meldingen. Het bestand bevat één regel per kozijn. De bestaande projectexports via het lint houden hun eigen bereik.

Een getrapte indeling met één deur, één zijlicht en een stuk buitenmuur telt twee vakken. Een dicht paneel met een oude glasinstelling telt nul ruiten. Een ontbrekende productielijst geeft een melding en een streep bij de betreffende aantallen. De lijst onderscheidt zo ontbrekende gegevens van werkelijke nulwaarden.

## Wat de pakketten leren over de overdracht

| Product en bronnen | Waarneming | Consequentie voor Open Frame Studio |
| --- | --- | --- |
| [MatrixKozijn Hout](https://www.matrix-software.com/nl/windowframe/wood/matrix-windows-wood), [handleiding](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40), [resultaatfilters](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/activating-filters) | De fabrikant richt bibliotheken in voor zijn leveringsprogramma. Projectinstellingen en resultaatfilters beïnvloeden welke artikelen en activiteiten meegaan in een uitvoer. | Toon de gevolgen van een selectie in aantallen en uitvoer. Hier beperken filters uitsluitend het zichtbare overzicht en de nieuwe CSV. Een wijziging van calculatieregels vraagt een eigen, vastgelegde projectinstelling. |
| [DeltaPi Kozijnmodule](https://deltapi.nl/kozijnmodule/), [BIM](https://deltapi.nl/de-voordelen-van-bim-voor-de-bouw/), [Bos](https://deltapi.nl/hoe-haalt-u-meer-uit-uw-bos-machine/) | De productinformatie verbindt Revit-modellering en werkvoorbereiding. Het machinevoorbeeld legt aparte controles bij de machineprogrammatuur. | Houd de herkomst van de invoer zichtbaar. Bij een uit IFC gereconstrueerd kozijn toont de lijst de bestaande blokkade voor machine-uitvoer. De overdracht van vorm alleen bewijst geen gevalideerde profielen, verbindingen of bewerkingen. |
| [GA Kozijn](https://www.gakozijn.nl/), [documentatie](https://gakozijn.nl/Documentatie.php), [deelleveringen](https://gakozijn.nl/bouwnummer%2Bdeellevering%20opgeven.pdf), [machinebestand](https://gakozijn.nl/Machinefileaanmakenencontroleren.pdf) | De documentatie behandelt het voorbereiden en controleren van een machinebestand afzonderlijk van orderboek, bouwnummers en deelleveringen. | Een merk dient als herkenningspunt voor de werkplaats. Laat dubbele merken zien, behoud afzonderlijke regels en gebruik intern de kozijnidentiteit. Een herhaald merk kan bij seriewerk bewust zijn. |
| [Quadro](https://www.quadroframeworks.com/), [configurator](https://www.quadroframeworks.com/configurator/), [ERP](https://www.quadroframeworks.com/erp/) | De configurator levert onder meer materiaal- en productielijsten. Het ERP verdeelt merken over deelorders en onderscheidt gegenereerde en handmatige werkorderregels. | Gebruik dezelfde rekenresultaten voor de tekeningcontrole en onderdelen. Een volgende stap is het expliciet bijhouden van geplande en geleverde exemplaren per deelorder. |

Dit is een vergelijking van openbare leveranciersinformatie. Er is geen onafhankelijke meting gedaan van tekensnelheid, kostenbesparing of machinecompatibiliteit.

## Technische afbakening

- De vakindeling volgt de vrije boom zodra die aanwezig is. Buitenruimte valt af. Bij een klassiek raster blijft de celindeling leidend. Aantal vakken, ruiten en panelen zijn verschillende grootheden.
- De opdracht `get_production_data_project` levert op desktop en web de productieregels in projectvolgorde. De koppeling controleert aantal, merk en naam. Een nieuwe aanvraag maakt oude antwoorden ongeldig. Een expliciete kozijn-ID in de productie-uitvoer zou de koppeling verder versterken.
- De controle signaleert onder meer ontbrekende of dubbele merken, ongeldige buitenmaten, afwijkende rasteraantallen, onvolledige glasgegevens, glaspassingsmeldingen en ontbrekende brutolengtes. Getekende ornamenten zijn annotaties. Snijwerk en losse sierdelen hebben hun eigen productielijsten.
- De aandachtspunten zijn een eerste controle. Er is geen nieuwe productievrijgave, bestelkoppeling of CNC-postprocessor toegevoegd. Voor een vrijgave blijven de productspecifieke controles en werkplaatstekeningen nodig.

## Eerstvolgende ontwikkelstappen

1. **Projectrevisies.** Geef productieregels een blijvende koppeling naar kozijn en onderdeel. Vergelijk twee revisies op aantallen, profiel, maat, contour en glasopbouw. Een hernoeming mag geen nieuw onderdeel opleveren.
2. **Deelorders.** Splits een merk met twaalf exemplaren over twee bouwnummers met vijf en zeven stuks. Bewaar spiegeling en leverstatus per exemplaar. Voorkom dubbel meetellen en toets na iedere ontwerpwijziging de gevolgen voor al bestelde onderdelen.
3. **Fabrieksinstellingen.** Leg versies van profiel-, beslag- en bewerkingsregels per leverancier vast. Laat een gewijzigde bibliotheek pas na controle doorwerken in eerder vastgelegde projecten. Beproef hout, kunststof en aluminium met eigen grensgevallen.
4. **Praktijkvalidatie.** Vergelijk voor een getoogd bovenlicht, een melkmeisje en een paneeldeur de aanzichten, glascontouren, zaagstukken en verbindingen met een door een timmerfabriek gecontroleerde set werkplaatstekeningen.

## Bronnenregister

De zes ingangen staan in de vergelijking. Hieronder staan 100 aanvullende adressen uit de productnavigatie, documentatie en het projectmenu. Van 83 adressen was tekst of een deel daarvan beschikbaar. Bij 17 adressen ontbrak voldoende leesbare inhoud, bijvoorbeeld door een verificatiescherm. Een beschikbare pagina kan alleen een index bevatten. Afbeeldingen, externe videospelers, inlogomgevingen en verdere vertakkingen zijn niet integraal onderzocht.

### Matrix

- [Startscherm](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40/Home-screen)
- [Beeld en Werkbalken](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40/screen-and-toolbars)
- [Werkbalk Algemeen en Verversen](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40/general-and-refresh-toolbar)
- [Importeren](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/import)
- [Werkbalk Invoer](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40/Toolbar-Input)
- [Menu Bibliotheek/ Project](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-library-project)
- [Menu Project](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project)
- [Menu Bibliotheek](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-library)
- [Menu Extra](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-extra)
- [MatrixKozijn Hout 4.0 - Werkvoorbereiding beheer](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKWood40-WVB)
- [MatrixKozijn Hout CNC 4.0](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/cnc-wood)
- [MatrixKozijn Kunststof 4.0](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/MxKPVC40)
- [MatrixKozijn Project PT 4.0](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/product-table)
- [MatrixKozijn Leveranciersimport 4.0](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/supplier-import)
- [WebKozijn](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/webkozijn)
- [MatrixKozijn Hout CNC FrameMaster](https://knowledge-base.matrix-software.com/nl/node/1607)
- [REKENVOORBEELDEN](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/calculation-examples)
- [HOE KAN IK ....](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/how-to)
- [Wat is nieuw in MatrixKozijn Hout 4.0](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/whats-new-mxkwood40)
- [RELEASE NOTES](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/whats-new)
- [INSTALLEREN & INSTELLEN](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/install-and-configuration)
- [HANDLEIDING & GEBRUIK](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use)
- [Project Eigenschappen](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/mxw-wood-input/project-properties)
- [Verdiepingen](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/bim/floors)
- [Merk Artikelen en Activiteiten](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/mxw-wood-input/project/brand-articles-and-activities)
- [Project Artikelen](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/mxw-wood-input/project/project-articles)
- [Project Activiteiten](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/project-activity)
- [Prijs Correcties (Project)](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/price-corrections)
- [Tijd Correcties (Project)](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/time-corrections)
- [Kostenplaatsen](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/cost-centers)
- [Resultaten Filters Activeren](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/activating-filters)
- [Houtprijzen en Afval](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/wood-prices-and-waste)
- [Project Onderhoud](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/project-maintenance)
- [Doorsnedes - Project](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/cross-section-shapes)
- [Contramallen - Project](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/countershapes)
- [Werkvoorbereiding Instellingen (Project)](https://knowledge-base.matrix-software.com/nl/help/matrix-windows/manual-and-use/mxkwood40/menu-project/work-preparation-settings)

### DeltaPi

- [deltapi.nl](https://deltapi.nl/) — niet inhoudelijk bevestigd
- [bespaar tijd en kosten met de kozijnmodule van deltapi](https://deltapi.nl/bespaar-tijd-en-kosten-met-de-kozijnmodule-van-deltapi/)
- [faalkosten reduceren in 2020](https://deltapi.nl/faalkosten-reduceren-in-2020/)
- [hoe haalt u meer uit uw bos machine](https://deltapi.nl/hoe-haalt-u-meer-uit-uw-bos-machine/)
- [de kozijnmodule als bouwsteen voor uw concurrentiepositie en duurzame relatie](https://deltapi.nl/de-kozijnmodule-als-bouwsteen-voor-uw-concurrentiepositie-en-duurzame-relatie/)
- [de voordelen van bim voor de bouw](https://deltapi.nl/de-voordelen-van-bim-voor-de-bouw/)
- [blog](https://deltapi.nl/blog/)
- [download](https://deltapi.nl/download/)

### GA Kozijn

- [los raam deur luik hekwerk](https://gakozijn.nl/los_raam_deur_luik_hekwerk%20.pdf)
- [RAL kleur zichtbaar op tekening](https://gakozijn.nl/RAL%20kleur%20zichtbaar%20op%20tekening.pdf)
- [aanmaken en mailen van offertes](https://gakozijn.nl/aanmaken%20en%20mailen%20van%20offertes.pdf)
- [snelkeuze profiel aanmaken](https://gakozijn.nl/snelkeuze%20profiel%20aanmaken.pdf)
- [Machinefileaanmakenencontroleren](https://gakozijn.nl/Machinefileaanmakenencontroleren.pdf)
- [artikelvakken](https://gakozijn.nl/artikelvakken.pdf) — niet inhoudelijk bevestigd
- [Bestel](https://gakozijn.nl/Bestel.pdf)
- [bouwnummer+deellevering opgeven](https://gakozijn.nl/bouwnummer%2Bdeellevering%20opgeven.pdf)
- [onlineurenregistratie](https://gakozijn.nl/onlineurenregistratie.pdf) — niet inhoudelijk bevestigd
- [Opsluiten](https://gakozijn.nl/Opsluiten.pdf)
- [Rooster opgeven](https://gakozijn.nl/Rooster%20opgeven%20.pdf)
- [Genereerprofielen beg](https://gakozijn.nl/Genereerprofielen_beg.pdf)
- [profiel aanmaken en tekenen](https://gakozijn.nl/profiel%20aanmaken%20en%20tekenen.pdf)
- [Boorgegevens & boorbeelden](https://gakozijn.nl/Boorgegevens%20%26%20boorbeelden.pdf) — niet inhoudelijk bevestigd
- [Inval werk voor sierrand en of waterhol](https://gakozijn.nl/Inval%20werk%20voor%20sierrand%20en%20of%20waterhol.pdf) — niet inhoudelijk bevestigd
- [Nieuwe machine code aanmaken](https://gakozijn.nl/Nieuwe%20machine%20code%20aanmaken%20.pdf) — niet inhoudelijk bevestigd
- [Pennen en slissen aanmaken](https://gakozijn.nl/Pennen%20en%20slissen%20aanmaken.pdf)
- [hoge profielen opdelen](https://gakozijn.nl/hoge%20profielen%20opdelen.pdf)
- [plugtec boven onder andere lengte](https://gakozijn.nl/plugtec%20boven%20onder%20andere%20lengte.pdf)
- [houten beglazingslat](https://gakozijn.nl/houten%20beglazingslat.pdf)
- [Bewcentrum](https://gakozijn.nl/Bewcentrum.pdf) — niet inhoudelijk bevestigd
- [Voorkeursponning inkroosbeeld opgeven](https://gakozijn.nl/Voorkeursponning_inkroosbeeld%20opgeven.pdf) — niet inhoudelijk bevestigd
- [stapeldorpels in glasvak](https://gakozijn.nl/stapeldorpels%20in%20glasvak.pdf)
- [hoeklijsten opgeven](https://gakozijn.nl/hoeklijsten%20opgeven.pdf)
- [aanmaken machine file](https://gakozijn.nl/aanmaken%20machine%20file.pdf)
- [sloten aanmaken](https://gakozijn.nl/sloten%20aanmaken.pdf) — niet inhoudelijk bevestigd
- [hoekpaal met kops inkroosbeeld tbv muuraansluiting](https://gakozijn.nl/hoekpaal%20met%20kops%20inkroosbeeld%20tbv%20muuraansluiting.pdf)
- [Machine code contra terugliggend toesteek](https://gakozijn.nl/Machine%20code%20contra%20terugliggend%20toesteek%20.pdf) — niet inhoudelijk bevestigd
- [Sleufrooster bovendorpel](https://gakozijn.nl/Sleufrooster%20bovendorpel%20.pdf)
- [Sluitlat aanmaken met machine aansturing](https://gakozijn.nl/Sluitlat%20aanmaken%20met%20machine%20aansturing.pdf)
- [Verstek verbinding](https://gakozijn.nl/Verstek%20verbinding.pdf)
- [inkroosbeeld](https://gakozijn.nl/inkroosbeeld.pdf) — niet inhoudelijk bevestigd
- [Hybride dorpel aanmaken](https://gakozijn.nl/Hybride%20dorpel%20aanmaken.pdf) — niet inhoudelijk bevestigd
- [Afronden van de contra](https://gakozijn.nl/Afronden%20van%20de%20contra.pdf) — niet inhoudelijk bevestigd
- [Aanmaken van een vingerlas verbinding incl. machine code](https://gakozijn.nl/Aanmaken%20van%20een%20vingerlas%20verbinding%20incl.%20machine%20code.pdf)
- [blinde pen gat verbinding opgeven](https://gakozijn.nl/blinde%20pen%20gat%20verbinding%20opgeven.pdf)
- [voorplaat frezen met langs frees.docx](https://gakozijn.nl/voorplaat%20frezen%20met%20langs%20frees.docx) — niet inhoudelijk bevestigd
- [raamboompjes opgeven (incl. aansturing)](https://gakozijn.nl/raamboompjes%20opgeven%20%28incl.%20aansturing%29%20.pdf)
- [prijzen wijzigen](https://gakozijn.nl/prijzen%20wijzigen.pdf) — niet inhoudelijk bevestigd
- [Afstand houder + gasvulling opgeven](https://gakozijn.nl/Afstand%20houder%20%2B%20gasvulling%20opgeven%20.pdf) — niet inhoudelijk bevestigd
- [Verkoopplanning](https://gakozijn.nl/Verkoopplanning.pdf)
- [onderdelen planning](https://gakozijn.nl/onderdelen%20planning.pdf)
- [klachtenregistratie](https://gakozijn.nl/klachtenregistratie.pdf)
- [Orderboek](https://gakozijn.nl/Orderboek.pdf)
- [registrerenuitteleverenkozijnen](https://gakozijn.nl/registrerenuitteleverenkozijnen.pdf) — niet inhoudelijk bevestigd
- [prijzen leverancier inlezen](https://gakozijn.nl/prijzen%20leverancier%20inlezen.pdf)
- [INLEZEN PRIJSBESTANDEN LEVERANCIER](https://gakozijn.nl/INLEZEN%20PRIJSBESTANDEN%20LEVERANCIER.PDF)
- [BIM Construsoft](https://gakozijn.nl/BIM%20Construsoft.pdf)

### Quadro

- [configurator](https://www.quadroframeworks.com/configurator/)
- [erp](https://www.quadroframeworks.com/erp/)
- [web shop](https://www.quadroframeworks.com/web-shop/)
- [cnc](https://www.quadroframeworks.com/cnc/)
- [bim 2 0](https://www.quadroframeworks.com/bim-2-0/)
- [ai 2 0](https://www.quadroframeworks.com/ai-2-0/)
- [support.html](https://www.quadroframeworks.com/support.html)
- [nieuws.html](https://www.quadroframeworks.com/nieuws.html)
