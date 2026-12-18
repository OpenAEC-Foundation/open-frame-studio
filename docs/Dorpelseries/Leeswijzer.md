# Dorpelseries voor houten kozijnen

**15 december 2026 · Werkvoorbereiding en visuele controle · Geen CNC-vrijgave**

Pak de map uit en open Overzicht.html. Zoek op artikelnummer of filter op leverancier. D1 t/m D29 horen bij de gelijknamige kozijnen in Dorpelseries.ofs. Voor elk merk is er een A3-werkplaatstekening, een controle-DXF in mm en een montagebeeld uit de 3D-weergave. Controle.csv geeft de gebruikte combinaties en blokkades.

In Open Frame Studio kies je **Kozijnstaat → Werkvoorbereiding → Praktijkcontrole → Onderzijde**. Kies een profiel voor een recht houten kozijn van 67 × 114 met tussenstijlen van 67 of 90. Bij afwijkende draairichting toont de software een melding. Bekijk onder **3D → Montage uit elkaar** de montageassen, bevestigingen en afvoer. De gekleurde montagedelen zijn uit elkaar geschoven om de opbouw te kunnen beoordelen.

X loopt vanaf links. Z begint bij de buitenzijde van het stijlhout en loopt naar binnen. H begint aan de onderzijde van de dorpel. Het profiel in DXF staat in Z,H. De neutplannen liggen in X,Z met Z0 op Y−150. Rood geeft controlepunten aan. De DXF bevat geen machine-instructies.

## D1 t/m D19 · Holonite

De [CAD-service](https://www.holonite.nl/ons-product/cad-en-bestekservice/) leverde de DXF R19-doorsneden en de aanzichten van de eindneuten. Het overzicht verwijst per product naar de generator. De rekenbasis is 114 mm stijldiepte en een aanslag van 17 mm.

- Premax omvat BI51 en BI57, MBI51 en MBI57, DBI57, FOCUS BI51, BI57 en BU67, BI51 en BU67 met hoge neut, BU69 en BU72 en LBI51, LBI52 en LBI57.
- Trimax omvat LBI52, LBI57, DBI57 en BU72 met drie kamers. Bij LBI52 is een onderbreking van circa 0,006 mm in een kamer met een lijn gesloten. De sluiting is gemarkeerd voor controle.
- De Premax-voet loopt in de doorsneden van Z−2 tot Z114. Controleer de buitenste 2 mm. Bij de hoge neuten is H152 met een nominale gecomprimeerde manchet van 2 mm gebruikt. Controleer de bevestigingslengte en werkelijke compressie.
- De montageassen en tussenneuten gebruiken de standaardpatronen uit [Premax](https://www.holonite.nl/wp-content/uploads/2014/10/Boorpatronen-Premax.pdf) en [Trimax](https://www.holonite.nl/wp-content/uploads/2020/06/Boorpatroon-Trimax.pdf). LBI geeft een open sponninglijn die langs de stijl is gesloten. Tussenneuten en specials zoals DBI vereisen controle van de exacte tegenvorm en eventuele inzetstukken. MaxFix, lamellenplug en Plug 140 zijn controlekeuzes. Beschikbaarheid per artikel, boormal en inschroefdiepte vragen bevestiging.
- De pijl toont de lokale richting van het afschot aan de buitenzijde. Controleer afzonderlijk de goot, doorvoer, uitloop en afdichting. Er zijn geen drainagegaten bijgetekend zonder boorpatroon.

## D20 t/m D23 · BUVA IsoStone

Bron is het [tekeningen- en verwerkingspakket voor hout](https://www.buva.nl/product/onderdorpels-voor-houten-kozijnen), met de [technische documentatie](https://www.buva.nl/wp-content/uploads/2022/11/Technische-documentatie-IsoStone-onderdorpel-houten-kozijnen.pdf). De openbare DXF-set uit 2018 moet tegen de orderrevisie worden gehouden.

| Merk | Artikel | Doorsnede | Neutblad | Extra as | PE35-set |
|---|---|---|---|---|---|
| D20 | PS0200 | 1341 B01 | 1364 G01 | Z50 | 50.04.201 |
| D21 | PS0300 | 1342 B01 | 1365 H01 | Z56 | 50.04.202 |
| D22 | PS0400 | 1342 B01 | 1366 G01 | Z56 | 50.04.203 |
| D23 | PS1100 | 1730 A01 | 1720 A01 | Z64, groepsdetail Z50 | artikel bevestigen |

Gekozen zijn gecentreerde 67 mm eindneuten, met gespiegeld rechterplan. De hoofdassen zijn Z30 en Z92. De positie van de derde schroef is een controlemarkering. Bij PS1100 blijven beide indicaties zichtbaar. De isolatievulling, pakking, bovenste uitsparing, schroefdraad en samendrukking van de eindafdichting zijn vereenvoudigd of ontbreken.

De groepsdetails SE2 en SE4 van 1353 D01 geven Ø18,5 toegang in de onderwand, Ø8,5 doorgang in de bovenwand en Ø12 in de neut. De kophoogten zijn referenties uit deze groepsdetails. Voor PS1100 is de voorste kophoogte uit de eigen kamercontour bij de koprand afgeleid. Controleer de passing in de werkelijke uitvoering. De toegang voor het gereedschap is geen afwateringsgat. Laat ruimte voor afvoer en beluchting voor en onder de dorpel. Controleer fabrieksopeningen en spouwlat per order.

## D24 t/m D29 · DTS

De openbare [BU67](https://www.onderdorpels.nl/wp-content/uploads/2021/06/DTS-BU67-neutoverzicht-20222.pdf) en [BU72](https://www.onderdorpels.nl/wp-content/uploads/2022/09/DTS-BU72-neutoverzicht-2022.pdf) zijn bemaatte tekeningen. Voor deze artikelen is geen originele openbare DXF gevonden. De software reconstrueert de maten en gebruikt de referenties uit [Innodeen 20676/24, bijlagen 2 t/m 5](https://www.innodeen.nl/wp-content/uploads/2020/09/20676-24-Innodeen-B.V.pdf).

Per serie zijn H52, H67 en H67 met loodsponning opgenomen. Neuten volgen de artikelnummers voor links, tussen en rechts. Het referentiemodel toont de boortrappen en de schuine maatwerkafvoer Ø10 onder 20 graden met maximaal 300 mm h.o.h. De H52-uitvoering heeft een andere goothoogte en boortrap. Controleer de randuitsparing, afrondingen, werkelijke uitloop en verzinking. De alternatieve afvoer bij balkon of galerij is niet geselecteerd.

## Afbakening en herhaling

Dit pakket betreft de nieuwe standaard deurtoepassingen voor 67 × 114. Hefschuifconstructies zoals PS0700 en PS0714, 90 of 139 mm diepe kozijnen, DTS ABC 66 × 110, hybride systemen, KAI, direct beglaasde vakken, wisselneuten en afwijkende sponningen zijn niet als complete aansluitingen opgenomen.

De geometrie is opnieuw op te bouwen met Python, ezdxf en shapely. Gebruik in de projectmap `python -B tools/sill_series.py MAP uitvoer.json`. Bewaar Holonite-tekeningen als hol gevolgd door het productnummer en .dxf. Bewaar BUVA-tekeningen als 1341.dxf, 1342.dxf, 1353.dxf, 1364.dxf, 1365.dxf, 1365b.dxf voor blad 2, 1366.dxf, 1720.dxf en 1730.dxf. Vergelijk met ofs-core/src/sill_series.json. De SHA-256 per doorsnede in de app-export identificeert de gebruikte brontekening. Geometrische controles en tests geven geen productie- of prestatieverklaring.
