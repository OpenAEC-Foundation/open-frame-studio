# Verbeterlijst Open Frame Studio

Bijgewerkt op 24 december 2026, bij de release van 2026.52.10. Eén plek voor wat nog open staat, wat in de
eerstvolgende release zit en wat buiten de code moet gebeuren. Vink af wat
klaar is en zet erbij in welke versie.

## Na 2026.52.10 (volgende release)

- **De onderdorpel met aluminium profielen**, naar de profielcombinaties van Toelevering Online en de DPS-profielen van BUVA.
  - Nieuwe houten kozijnen krijgen een dorpel die buiten 10 graden afloopt, 17 mm opspringt en binnen vlak is. Vast glas staat op
    een aluminium beglazingsprofiel, een naar binnen draaiend raam tegen een aanslagprofiel met goot. Buitenbeglazing krijgt een
    glaslat met dorpelafdekking in één profiel; een dorpelafdekker kan erbij.
  - Het glas en de vleugel worden daar 17 en 19 mm korter. Bestaande bestanden houden hun sponning en hun maten; de keuze staat bij
    Randen onder "Onderdorpel".
  - Getekend in de doorsnede, op het PDF-blad en in 3D, met de stijlen passend op de schuinte. De profielen staan met lengte in de
    materiaallijst.
  - Een motief op de onderdorpel past nu op het rechte voorvlak.
- Hersteld: een losse lijn in het renovatiedetail, de raamdorpelsteen onder een bestaand kozijn, en de speling en kierdichting van
  het schuifraam.
- **Tussendorpels in dezelfde vorm**: boven schuin aflopend met het aluminium profiel van het vak dat erop staat, onder een sponning
  met waterhol voor het vak eronder. Ook een paneel staat nu op een beglazingsprofiel.
  - Elke tussendorpel en tussenstijl heeft een eigen doorsnede: bij Randen, in Werkvoorbereiding en op het PDF-blad. Gelijke
    doorsneden staan er één keer; is een dorpel niet overal gelijk, dan staat erbij tussen welke vakken gesneden is.
  - Uitzetramen en panelen worden nu ook in de doorsnede getekend.
- **De schuine dorpel in IFC, IFCX en glTF**, ook van rechthoekige kozijnen, met tussendorpels en profielen als eigen onderdelen
  (stuknummer DP). Het glas, het raam en het paneel staan op hun echte plaats.
- De 2D-editor tekent de profielen op de dorpels; daar bleef een witte strook open.
- Nog niet: een onderste rij met een deur of schuifdeel houdt de houten sponning; bij verstekhoeken is de dorpel in IFC een blok;
  het waterhol staat alleen in de doorsnede; stijlen en raamhout zijn in IFC blokken zonder sponning. De tussendorpel is standaard
  67 mm hoog, waar de profielcombinaties van Toelevering Online van 90 mm uitgaan.

## In release 2026.52.10

- **Aansluitdetails opnieuw opgebouwd** naar de principedetails van de KVT en de randdetaillering TimberPlus.
  - Het kozijn staat met negge achter het buitenblad; het buitenblad valt voor het kozijn langs en de spouwlat staat tegen het
    binnenblad. Een lat die volgens de opgave in het buitenblad zou staan, wordt tegen het binnenblad getekend.
  - Onder: raamdorpelsteen op mortel (of de waterslag, als die gekozen is), vensterbank en stucwerk. Boven: stalen latei en de
    waterkering vanaf het binnenblad over het kozijn naar buiten. Bij een deur: kantplank, bestrating, vloer en dekvloer, met de
    bovenkant 20 mm onder de dorpel.
  - Kierdichting, weldorpel, beglazingskit, afstandhouder en het middelste blad van drievoudig glas; vast glas in het kozijn zelf.
  - De nummers staan los van elkaar, met een lijn naar het onderdeel als ze er niet in passen.
- **Onderdorpels lopen schuin af.** De dorpels in de bibliotheek hadden buiten een vlak blok. Nu lopen ze 10 graden af tot de neus,
  met waterhol eronder: in het detail en in 3D. Wat naar buiten draait of van buiten beglaasd is, krijgt in het detail de
  sponning aan de buitenzijde.
- Nog niet: een glaslat aan de buitenzijde van het raam zelf.

## In release 2026.52.9

- **Snijwerk in 3D: het hout tussen de strengen blijft staan.** Bij het touw keek je dwars door stijl en dorpel heen; bij de
  ruit en de bladrank viel een deel van het voorvlak weg. IFC, IFCX en glTF hadden dit niet.
- **Deurpanelen in 3D.** De verdeling, de omlijsting en het ornament van het paneel staan nu ook op de deur, als lijnen op
  het vlak, zoals bij een vast paneel.
- **Aansluitdetail bij een vrije indeling.** Raam, deur en de gekozen deurdorpel staan nu in de doorsnede en op de
  werkplaats-PDF.
- **Licht in 3D gaat mee met de camera.** De kant die je bekijkt ligt niet meer in de schaduw, dus de kleuren kloppen
  van buiten en van binnen.
- **Nieuwe offerte met bedrag.** De knop maakte altijd een offerte van € 0,00 zonder kozijnen. Nu staan de kozijnen erin, met
  hetzelfde totaal als op de offerte-PDF: tarieven, korting, transport, montage en btw tellen mee.

## In release 2026.52.8

- **Uw met de eigen Uf van elk profiel.** De berekening kende alleen eigen profielen van het project; een profiel uit de
  bibliotheek rekende daardoor met de standaardwaarde 1,8. Nu telt de Uf uit de bibliotheek, en een vleugel, tussenstijl of
  tussendorpel met een eigen profiel telt met zijn eigen Uf. **De Uw van bestaande projecten verandert hierdoor**: lager bij
  de meeste kunststof en geïsoleerde aluminium profielen, hoger bij een profiel met een Uf boven 1,8.
  - Een profiel zonder Uf (0) rekende met 0 en krijgt nu de standaardwaarde, met een melding. Een vleugel of tussenstijl
    zonder Uf telt met die van het kozijn, ook met een melding.
  - Roeden: de vaste toeslag van EN 14351-1 bijlage J op Uw. Opgelegd 0, één kruis tussen het glas 0,1, meer kruisen 0,2,
    glasdelend 0,4 W/m²K. De hoogste toeslag geldt voor het hele kozijn.
  - De Ψg van de leverancier is in te vullen bij de beglazing. Zonder opgave blijven het gebruikelijke waarden per
    afstandhouder.
  - Nog niet: een Uf per kozijnzijde, en een Uf per tussenstijl in de vrije indeling.
- **Snijwerk in stijl, dorpel en boog in 3D.** Het motief is echt in het hout gefreesd, met de freesbreedte en de diepte;
  uitgezaagd werk gaat erdoorheen.
- **Hetzelfde snijwerk in IFC, IFCX en glTF.** Het hout met snijwerk bestaat daar uit platte lagen, zoals de sierdelen al:
  de bovenste laag heeft het motief als uitsparing, de laag eronder is heel. Dat geldt voor stijl, dorpel en boog, in het
  model van het geheel, in het model met losse onderdelen en in het retourbestand naar het bouwkundige model.
- **De voeg met de wand in 3D.** Kit, compriband, schuim of tape staat per vlak in de voeg, ook om een boog of vrije vorm;
  de wandopening is daar nu zo groot als kozijn en voeg samen.

## In release 2026.52.5

- **IFCX uit Open BIM Studio.** Een deur of raam in een gebogen wand komt op de plek en in de maat van de sparing die Studio
  schrijft. De borstwering telt vanaf de bouwlaag, ook als de voet van de wand hoger of lager staat.
  Nog niet: scheve wanden, en gebogen wanden in oudere bestanden, zonder sparing.

## In release 2026.52.4

- **IFCX schrijven.** Lint IFC > IFCX bewaart het project op het gedeelde OpenAEC-schema 2026.52.1:
  kozijnen, vakken, glas, zaaglijst, Uw en de opgegeven prestaties, met vormen per onderdeel en
  dezelfde ID's als in de onderdelen-IFC, ook die van project, bouwlocatie, gebouw en bouwlaag. Het bestand legt de schemaversie vast in de import.
  `scripts/check-ifc-geometry.py` vergelijkt elk lichaam met de IFC van dezelfde naam.
  Nog niet in
  de webversie, net als de andere bestandsexports.
- **IFCX inlezen: sparingen, ramen en deuren.** In de IFC-selectie, knop "IFCX openen". Meer bestanden van
  één model gaan samen. Leest de boomvorm (buildingSMART, Open BIM Suite), `openaec::opening` met wand en
  vulling (IFCX Explorer) en de afstand langs de wand (Open BIM Studio). Een sparing krijgt een kozijn met
  ruimte rondom (standaard 5 mm) en een afstand achter de buitenkant van de wand (standaard 0). Het venster
  toont de schemaversie en zegt wat het heeft overgeslagen.
  - **Afspraken van het gedeelde schema** (ifcx-schema issue 4, 22 december 2026). OFS leest de maat van een lege
    sparing uit `bsi::ifc::prop::Width`, `Height` en `Depth`, en de buitenkant uit `exteriorDirection`; ligt buiten aan
    de andere kant, dan draait OFS het aanzicht en de scharnierzijde mee. OFS schrijft `bsi::ifc::prop::OperationType`
    als er één draaiend of schuivend deel is met niets ernaast. De schemaversie staat alleen nog in `imports`, vóór `data`.
    In IFC draait een deur of raam naar de Y-as van zijn plaatsing. Bij OFS wijst die naar binnen; draait het deel naar
    buiten, dan laat OFS `OperationType` weg. Bij het lezen volgt naar binnen of naar buiten uit die Y-as.
  - Een sparing zonder maat of plaats in het bestand kan niet worden overgenomen. In de proefexport van een
    school uit IFCX Explorer zijn dat er 296 van de 296 lege sparingen.
  - Zegt het bestand niet wat buiten is, dan staat dat bij de sparing; controleer dan de draairichting.
  - **Vakken en draairichting.** Uit een OFS-bestand komen vakken, soort, draairichting, scharnierzijde en
    borstwering terug zoals ze waren (rechthoekige kozijnen binnen 0,5 mm). Uit andere bestanden herkent OFS
    ruiten, vleugels en deurbladen aan hun vorm, ook als kozijn en blad één vorm zijn. Een blad draait naar de
    kant waar het tegenaan ligt; dat staat erbij als afgeleid. De scharnierzijde komt alleen uit het bestand of de naam.
  - OFS schrijft nu ook scharnierzijde (`hingeSide`) en dubbele deur (`isDouble`) per vak.
  - **Kozijnvorm.** Uit een OFS-bestand komen vorm en indeling exact terug, ook hoefijzer, vorktracering, zweepslag
    en getekende stijlen. In andere bestanden herkent OFS een getoogde kop, cirkel, ellips en contour met rechte
    zijden aan de omtrek; een sparing met zo'n vorm krijgt een kozijn dat rondom evenveel ruimte houdt.
    Niet herkend, met melding: spitsboog, getoogd trapezium en contouren met een inspringende hoek.
  - **Profielen en materiaal.** Uit een OFS-bestand komen materiaal (ook aluminium, kunststof en hout-aluminium),
    de profielen van stijlen, dorpels, tussenstijlen en vleugels, afwijkend materiaal per zijde, de profielset en
    kozijnmaten in tienden van millimeters terug. Eigen profielen die een kozijn gebruikt reizen mee. Heeft het
    project al een ander profiel met hetzelfde nummer, dan geldt dat van het project en staat dat bij het kozijn.
    Een eigen profielset reist mee bij het kozijn; hij komt niet in de lijst met sets van het project.
  - **Kleuren, glas en beslag.** Uit een OFS-bestand komen terug: kleuren van kozijn, onderdelen en vakken, glasopbouw,
    glaslat, roeden, beslag, vluchtraam en houtsoort. Kan OFS een onderdeel niet lezen, dan staat dat bij het kozijn.
  - **Paneelvulling, sierwerk, verbindingen en aansluiting.** Uit een OFS-bestand komen ook terug: paneelvulling, sierdelen,
    snijwerk en motieven, houtverbindingen en de aansluiting op de wand.
  - Nog niet: gebogen of scheve wanden van Open BIM Studio; uit een OFS-bestand de scharnierfreesplaatsen en
    voorraadmaten; en de webversie.

## In release 2026.52.5

- **Vliesgevels en kozijncombinaties naar IFCX.** OFS weigert ze niet meer.
  - Een vliesgevel gaat als `IfcCurtainWall` met een vorm per stijl, regel en paneel, zaaglijst, glasopbouw, ankers en
    stijl- en regelprofiel. Een project met alleen vliesgevels kan nu ook naar IFCX.
  - Een kozijncombinatie gaat als `IfcElementAssembly` met de kozijnen op hun plaats en de koppelingen als gegevens. Heeft een
    kozijn al een plaats in het model, dan houdt het die en volgen de andere. Staat hetzelfde kozijn er vaker in, dan is
    elk volgend exemplaar een verwijzing met een eigen plaats.
  - De nieuwe begrippen (`openaec::frame::curtainWall`, `curtainPanel` en `combination`) reizen mee in het bestand.
  - **Terug uit een OFS-bestand.** In de IFC-selectie staat een vliesgevel als regel in de lijst; hij komt terug met indeling,
    panelen, glas, ankers, profielen en plaats. Kies je alle kozijnen van een combinatie, dan komt ook de combinatie met haar
    koppelingen mee. Een merk dat al bestaat krijgt een volgnummer. Een vliesgevel uit een ander programma leest OFS nog niet.
  - Nog niet: een koppelprofiel en een hoek van 90 graden hebben geen vorm: het model kent alleen een breedte en een soort.
    De dikte van een dicht paneel (24 mm) en de plaats van het glas (midden in de stijl) zijn aannames.
- **Vliesgevel: randstijlen binnen de buitenmaat.** De randstijlen en de onder- en bovenregel telden wel mee in de zaaglijst,
  maar glas en regels liepen door tot de buitenmaat. Randvakken zijn nu een stijl- of regelbreedte kleiner, **ook in
  bestaande projecten**. De tekening toont de randen en staat niet meer op zijn kop. De zaaglijst noemt het
  gekozen materiaal in plaats van altijd aluminium.
- **Project opslaan als `.ifcx`** ([#33](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/33)). In Opslaan als kies je tussen
  `.ofs` en `.ifcx`; daarna houdt een project zijn formaat. `.ofs` verandert niet.
  - Het `.ifcx`-bestand bevat het hele bewerkbare project en de vormen, en houdt vast wat andere software erin zette.
  - Kan een kozijn niet naar IFC, dan wordt het bewaard met al zijn gegevens maar zonder vorm, met een melding.
  - Sloeg iemand anders het bestand intussen op, dan gaan de wijzigingen samen. Wijzigden beiden hetzelfde kozijn, dan
    slaat OFS niet op en noemt het dat kozijn. Voor `.ofs` geldt dit niet: daar blijft de laatste opslag over.
  - Versie 2026.52.4 en ouder openen een `.ifcx`-project niet als project.

## In de release na 2026.52.0

Sierkozijnen ([#17](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/17)):

- [x] De prijs telt sierdelen, roeden en snijwerk mee.
- [x] Roeden in de vrije indeling.
- [x] Glasdelende roeden delen het glas op: raster, waaier, eigen lijnen, ook
      in een boogvak. Elke ruit met zijn omtrek in de glaslijst.
- [x] Snijwerk op een boogstuk, en een motief uit een DXF-bestand.
- [x] Binnenboog: de bovenste tussendorpel loopt mee met de boog (getoogd
      kozijn), met pen-en-gat in de stijlen en uitvoer naar IFC, DXF en glTF.
- [x] Hoefijzer: de binnenboog komt als twee stijlen naar de onderdorpel, ook
      onder een halfronde boog, met één U-vormige ruit eromheen.

Overig:

- [x] Scherm voor de tarieven van de prijstabel, per computer en per project.
- [x] Exploded view in de 3D-viewer, met een schuif.
- [x] PDF met een ingesloten lettertype: accenten, umlauts en Turkse letters
      staan weer goed op het blad.
- [x] De controle "Headless API" bouwt weer (het glaslatmodel ging niet mee
      in de Docker-build).

## In release 2026.52.3

- [x] Vrije vormen (veelhoek, trapezium, driehoek, kielboog en zelf getekend):
      tussenstijlen en -dorpels korten af tegen de schuine of gebogen
      contour, met pen-en-gat in het kozijnhout; ruiten en vakken volgen de
      vorm.
- [x] Vrije vormen: elke hoek krijgt de passende verbinding (pen-en-gat,
      verstek met losse tong of vingerlas), per hoek aan te passen.
- [x] DXF van de gebogen en gevormde stukken, 1:1 op de plank, met echte
      bogen, pennen, gaten en sleuven op lagen per diepte.
- [x] Controle van gebogen stukken in de productielijst en op de PDF: uit de
      draad, plankbreedte, binnenradius en lengte (richtwaarden).
- [x] De vrije indeling gaat naar IFC, ook in de gewone uitvoer: elk vak met
      zijn eigen soort, draairichting en maat. Ook DXF en glTF tekenden bij
      een vrije indeling nog het oude raster; dat is hersteld.
- [x] IFC-onderdelen van een gebogen of vrij gevormd kozijn: elk stuk van de
      zaaglijst als eigen element met zijn stuknummer en materiaal.
- [x] Vaste controle in CI: IfcOpenShell leest elke kozijnvorm terug (schema,
      gesloten lichamen en buitenmaat).
- [x] Vrije kromme tussenstijl: punten slepen in de tekening of maten invullen,
      ook in een recht kozijn. De lijn wordt uit vloeiende bogen opgebouwd.
- [x] Zweepslag en getekende stijlen samen met tussendorpels: de stijl loopt
      door, de dorpels worden tegen de bocht afgekort met pen-en-gat.
- [x] Draaiende delen naast een gebogen stijl, onder een boogje van de
      vorktracering, in de band boven een binnenboog en binnen een hoefijzer.
      Scharnieren op een kromme zijde geven een melding.
- [x] Kit, compriband, stelkozijn en ankers volgen de werkelijke omtrek van een
      gebogen of vrije vorm, in de tekening en in de stuklijst.
- [x] Sierdelen met een eigen omtrek (gebogen kop, punt, accolade, console,
      rond, geschulpt of uit een SVG/DXF) en met het snijwerk er echt in
      gefreesd of doorheen gezaagd: in de tekening, 3D, IFC, glTF en PDF.
- [x] Sierornamenten als gesloten vormen in IFC in plaats van honderden latjes.
- [x] DXF met freesbanen voor snijwerk: hartlijnen 1:1, per diepte een laag, met
      de freesdiameter erbij. G-code blijft geblokkeerd.
- [x] Uw uit de werkelijke tekening: de oppervlakte onder een boog of schuine
      kant, elke ruit met zijn eigen Ug, randlengte en afstandhouder, en het
      hout van de vleugel als kozijnhout. Ook in de vrije indeling. Wat niet
      meetelt (roeden, een standaard-Uf) staat erbij.
- [x] Prestatieverklaring zonder geraden klassen: alleen wat de fabrikant uit
      een testrapport invult, tot de geteste maat; de rest is NPD. Met een
      lijst van wat er nog moet gebeuren voor ondertekening.
- [x] Werkplaatstekening: bladen met elke verbinding van een gebogen of
      gevormd kozijn op schaal, met pen, gat, breedte en plaats in de diepte.
- [x] Draaiproef met beslag dat uitsteekt, de draaias op het vlak van de
      vleugel, en alle vleugels bij elkaar in de buurt tegelijk in beweging.
      Stolpstellen doen ook mee.
- [x] Projectschermen: openingen in onderdelen werden sinds de sierdelen niet
      meer getekend.

Software en uitvoer:

- [x] Een bedrijfsbibliotheek: profielsets, afwerkingen, randsets,
      sierelementen, artikelnummers en tarieven via één bestand op een gedeelde
      map (Instellingen, Bedrijfsbibliotheek). Het programma synchroniseert bij
      de start. Wat op twee plaatsen is gewijzigd of hier is verwijderd, legt
      het voor. In de browser: samenvoegen via een bestand.
- [x] Aantallen: een merk dat vaker in het gebouw staat telt nu overal voor al
      zijn posities mee, in calculatie, offerte, inkoop, planning, zaaglijst,
      labels, energie, circulariteit en dashboard. Eerder telde het één keer.
- [x] Offerte-PDF met omschrijving, aantal, prijs per stuk, datum en Nederlandse
      bedragen. Lange offertes en kozijnstaten gaan door op een volgend blad;
      kozijnen na de eerste bladzijde vielen weg.
- [x] De kozijnstaat toont de echte vakken van een vrije indeling, en namen
      worden niet meer afgekapt.
- [x] Updater: het programma meldt een tweede installatie met een andere
      versie. `scripts/check-update-feed.mjs` controleert na elke release of
      versie, bestand en handtekening van beide Windows-kanalen kloppen.
- [x] Eigen sierelementen en tarieven blijven in de SuperCloud bij de werkplek
      bewaard, tot 64 kB.
- [x] De desktopversie is als echte app geautomatiseerd doorlopen: alle
      uitvoer voor 18 kozijnvormen, opslaan, heropenen en IFC inlezen. In alle
      PDF's zijn het lettertype en de doorzoekbare tekst nagekeken.

## In release 2026.52.2

- [x] Glasdelende ruiten met gebogen zijden hebben echte bogen in hun
      omtrek, in plaats van korte rechte stukjes.
- [x] PDF-tabellen: tekst die niet in een kolom past, wordt afgekort; de
      stuklijst heeft bredere kolommen ("Aansluiting: Waterkering" past) en
      Nederlandse koppen.
- [x] De rijmaten die bij een binnenboog of hoefijzer niet meedoen, staan
      uitgeschakeld in het paneel.
- [x] Binnenboog en hoefijzer in 3D: het kozijn is per onderdeel opgebouwd,
      zodat de exploded view ook daar de delen uit elkaar schuift.
- [x] Hoefijzer: de stijlen staan met pen-en-gat in de gebogen kop en in de
      onderdorpel. Op de zaaglijst heten ze TS1.1 en TS1.2, de kop TD1.
- [x] Binnenboog en hoefijzer in 3D met glassponningen: de sponning van elk
      vast vak is uit de onderdelen eromheen gesneden.
- [x] Hoefijzer met meer tussendorpels: de dorpels binnen het hoefijzer
      lopen recht van stijl tot stijl, met pen-en-gat in de stijlen.
- [x] Hoefijzer met tussenstijlen erbinnen: de stijl loopt als stomp door de
      U, en de U is één ruit per kolom. De stijlen van het hoefijzer heten
      dan TS met het eerstvolgende nummer na de tussenstijlen.
- [x] In 3D bij binnenboog en hoefijzer: ook de sponning waar een draaiend
      deel in sluit, en de pennen en gaten zelf.
- [x] Zaaglijst voor vrije vormen (zweepslag, kielboog, korfboog, veelhoek):
      de omtrek wordt in delen geknipt op de hoeken. Een rechte zijde is een
      recht deel met verstek op de halve hoek; een gebogen zijde is een
      vormstuk met de plank waar het uit gezaagd wordt (lengte × breedte),
      in gelijke delen van ten hoogste een kwartslag.
- [x] Vorktracering als vaste vorm: de bovenste tussendorpel wordt een
      rondboogje boven elke kolom. De tussenstijlen lopen door tot de boog,
      onder elk boogje ligt een rondboogvak en erboven een zwikvak. De
      boogjes zijn gebogen delen (TD1.1, TD1.2, ...) met pen-en-gat in de
      stijlen.
- [x] Zweepslag als vaste vorm: de tussenstijlen van een getoogd kozijn
      zonder tussendorpel lopen als een S van de onderdorpel naar de boog,
      met de uitslag als maat. De S is twee cirkelbogen; de stijl houdt
      overal zijn breedte, de vakken volgen hem, en hij staat met pen-en-gat
      in de onderdorpel en in de boog. Op de zaaglijst staat de straal en
      de lengte langs de hartlijn.

## Open: te bouwen

Verticaal schuifraam (eerste versie gebouwd: twee ramen in één vak, hoogte
van de wisseldorpel, bovenraam vast of schuivend, glas en raamhout per raam):

- [x] De wisseldorpel smaller dan het overige raamhout (standaard 40 mm,
      instelbaar), als eigen regel op de zaaglijst, met de afdichting tussen
      de twee ramen op de lijst.
- [x] De kozijnstijl in de doorsnede: buitenaanslag aan het hout, bovenraam,
      scheidingslat, onderraam en binnenaanslaglat. De raamdikte past zich
      aan de kozijndiepte aan.
- [x] De wisseldorpels in 3D op hun eigen breedte.
- [x] De onderdorpel in de doorsnede met het onderraam erop, achter de
      binnenaanslaglat.
- [ ] Het profiel van de wisseldorpel met de schuine sluitnaad (nu
      rechthoekig), en een doorsnede over de wisseldorpel op het detailblad.
- [x] Veerbalansen op de beslaglijst: twee per schuivend raam (vier, of twee
      bij een vast bovenraam), naast de greep en de sluiting.
- [x] De veerbalans per raam op de beslaglijst, met het geschatte
      raamgewicht en de last per balans.
- [ ] Een eigen schuifraamsluiting op de wisseldorpel in plaats van de
      schuifsluiting.
- [x] Het verticale schuifraam in de vrije indeling: als raamsoort te
      kiezen, met twee ramen, pijlen in het aanzicht en beide op de lijsten.
- [ ] In de vrije indeling: de hoogte van de wisseldorpel instellen en de
      raamdikte op de kozijndiepte afstemmen (nu halverwege en standaard
      raamhout). Het schuifraam in kunststof of aluminium.
- [ ] Het historische schuifraam met gewichten en koof.

Sierkozijnen:

- [ ] Binnenboog en hoefijzer in de vrije indeling en in kunststof of
      aluminium.
- [ ] Een draaiend deel in de U-ruit om een hoefijzer.
- [ ] Vorktracering verder: één zwikvak over de hele breedte (zonder
      doorlopende stijl), en spitsboogjes.
- [x] Snijwerk in het kozijnhout zelf (dorpel, stijl, boog) in 3D uitdiepen.
- [x] Hetzelfde snijwerk ook in IFC, IFCX en glTF uitdiepen.
- [x] De kitvoeg in 3D tekenen.
- [x] Een ellips als echt houtwerk: vier gelaste delen, glas en productiecontour. De rand wordt benaderd
      met 96 korte stukken.
- [x] De gekozen scharnierkant telt overal mee: naast een getekende stijl, in 3D, beslag en DXF. Zonder keuze
      is het links; het tekenvlak toonde dan rechts.
- [x] Een vouwdeur heeft losse bladen (naar de breedte, of een gekozen aantal van 2 tot 8) in tekening, 3D,
      glaslijst en zaaglijst.
- [ ] Beslag en looprail van een vouwdeur, en de vergaarnaad tussen de bladen. Uit IFCX komt hij terug als
      gewone deur: het gedeelde schema kent alleen enkel en dubbel.

Calculatie en uitvoer:

- [ ] De tarieven voor sierwerk laten bevestigen door een calculator; de
      standaardwaarden zijn schattingen.
- [ ] Het PDF-lettertype bevat Latijn, Grieks en tekentekens. Andere schriften
      komen als vraagteken.
- [ ] IFC van een kozijn met binnenboog of hoefijzer in een IFC-viewer
      nakijken (Revit, Solibri of BIMcollab).

Uit de roadmap (`alles-in-een-gap-analyse.md`, Must):

- [ ] `ofs-cloud` verbinden tot één datamodel.
- [ ] IFC extern valideren met de hand: de proef in Revit, Tekla, SketchUp en hsbcad. Alleen Revit is als visuele link
      bevestigd.
- [x] Uw: de toeslag voor roeden (EN 14351-1 bijlage J), de Ψ-waarde van de
      leverancier, en een eigen Uf voor vleugel en tussenstijl.
- [ ] Uw: de standaard-Ψ per afstandhouder toetsen aan EN ISO 10077-1
      bijlage G; die onderscheidt ook het kozijnmateriaal.
- [ ] Een gevalideerde machinepostprocessor. G-code is bewust geblokkeerd tot
      een producent- en machineconfiguratie bekend is.

## Open: controleren door een mens

- [ ] Met de hand de nieuwe schermen in de desktop-app doorlopen (tarieven,
      exploded view, binnenboog, hoefijzer). Alles is tot nu toe in de
      webversie en met tests gecontroleerd.
- [ ] Spaanse en Finse vertalingen laten nalezen door een moedertaalspreker;
      ook de nieuwe teksten in het Duits en Turks.
- [ ] Een DXF-motief uit een echt CAD-pakket inlezen.
- [ ] PDF's openen in Acrobat en in een browser: zoeken en kopiëren van tekst.

## Open: buiten de code

- [ ] Image publiek maken of de SuperCloud leestoegang geven
      ([#8](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/8)).
      Anoniem ophalen wordt geweigerd.
- [ ] Acceptatie op de echte SuperCloud, met de bundel in de catalogus en een
      Docs-testmap
      ([#9](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/9)).
- [ ] AWS-proef in de bedoelde VPC, macOS-notarisatie en de proef met Claude
      Desktop
      ([#6](https://github.com/OpenAEC-Foundation/open-frame-studio/issues/6)).
- [ ] Review van de Suite-PR's
      [474](https://github.com/OpenAEC-Foundation/open-bim-suite/pull/474) en
      [475](https://github.com/OpenAEC-Foundation/open-bim-suite/pull/475).

## Afgehandeld

- [x] PR 5 gesloten (alleen tijdelijke bestanden op een basis van april).
- [x] Ondertekening van 2026.52.0 nagekeken: installer en hoofd-EXE geldig
      ondertekend; `uninstall.exe` niet.
