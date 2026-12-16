# Open Frame Studio • 20 bijzondere onderdorpels

15 december 2026 • werkvoorbereiding en visuele controle • geen CNC-vrijgave

Pak de map uit en open **Overzicht.html**. Per merk staan er een doorsnede, een 3D-beeld uit Open Frame Studio, een DXF in mm en een PDF van drie bladen en bij hefschuifpuien vier bladen. Open **Specials.ofs** in de bijgewerkte versie van Open Frame Studio om zelf te variëren. Ga naar Kozijnstaat → Werkvoorbereiding → Praktijkcontrole → onderzijde. Bij een afwijkende diepte vervangt de knop het bestaande houtprofiel. Controleer daarna glaslijn, sponning en aansluitingen. De 3D-weergave heeft een knop voor de losse montageonderdelen.

X loopt vanaf links in buitenaanzicht, Z vanaf de buitenzijde van de stijl naar binnen en H vanaf de onderzijde omhoog. Op het tweede PDF-blad staan het profiel en de montageposities, op het derde de linkerstijl. Print op A3 op 100% en controleer de maatlijn. De neuten hebben een eigen schaal. In DXF ligt het nulpunt van de bovenaanzichten op Y = −150. De vaste tweede doorsnede bij S5 en S6 is 185 mm verschoven.

| Merk | Uitvoering en bron | Wat de werkplaats moet controleren |
|---|---|---|
| S1–2 | Holonite Premax KAI51 en KAI57, R19, product 9 en 10 | De voet meet 116 in 2D en 114 in 3D. De tabel op p. 17 noemt bij KAI57 een andere sponningmaat dan de DXF. PBI-patroon indicatief. Vraag de mal voor de fabrieksafvoer op. Controleer B3 bij Aquasafe. |
| S3–4 | Trimax Hybride BU72 en LBI52, product 123 en 124 | Composiet met twee of drie kamers en apart achterhout. Eén montageas per neut. Laat de aansluiting, kitvoeg, manchet en eventuele tussenneut bevestigen. Het hout is een maatmodel. |
| S5–6 | Premax HS114 en HS139, product 25 en 27 | Vast links H56 en schuif rechts H52. De overgang ligt op X939 in het bronvoorbeeld van 1800 mm. Voor andere lengten is halve lengte plus 39 een voorlopige aanname. |
| S7–8 | BUVA PS0714 en PS0700, profiel 1561 en 1340, neuten 1464 en 1369, montage 1399 D01 | Neutschroef Z56 of Z73,5 als controlepunt. Bevestig schroefzitting, houtdichtheid, vulstrip en afwatering. De kamers en neutplannen komen uit afzonderlijke CAD-bladen. |
| S9–11 | DTS HS 464454, 4644601 en 464460, D122, D139 en D144 | Maatmodel uit het HS-neutoverzicht. Controleer de referentieassen, bevestigingsmiddelen en rail bij de order. |
| S12–16 | Premax MBI51 D90, D102, D139, MBI57 D139 en BI51 D139, product 3, 4 en 1 | Zonder passende boormal blijven assen en aantallen open. De buitencontour en eindneuten komen uit de gekozen dieptevariant. |
| S17–20 | DTS BU67 en BU72 met BI57, in beide volgordes | Twee ondervakken met één tussenstijl van 67 of 90 mm. Alleen het BU-vak krijgt de BU-afvoerreferentie. Controleer inzetprofiel en afwatering van het BI-vak afzonderlijk. |

De software ondersteunt beide schuifrichtingen. Blad 4 toont de rail, de montagezijde en het afschot. De HS114-rail is afgeleid van HS139. De DTS-rail en de loopwagens zijn schematisch. De hefschuifvoorbeelden gebruiken één doorgaand hefschuifvak, vast links en schuivend rechts. De rail, het beslag, ondersteuningen, verborgen boringen en afvoeropeningen blijven orderafhankelijk. Een getekende as geeft geen toestemming om te boren. De STOP-regels in Controle.csv en op de werkbladen horen bij de gekozen uitvoering.

## Leveranciersdocumenten

- [Holonite CAD- en bestekservice](https://www.holonite.nl/ons-product/cad-en-bestekservice/), [assortiment 2025, p. 17 en 37](https://www.holonite.nl/wp-content/uploads/2025/10/Productassortiment-kozijnindustrie-2025.pdf) en [Trimax Hybride](https://www.holonite.nl/kozijnindustrie/trimax-hybride-dorpels/).
- [BUVA productbestanden](https://www.buva.nl/product/onderdorpels-voor-houten-kozijnen) en [technische documentatie p. 28 en 32](https://www.buva.nl/wp-content/uploads/2022/11/Technische-documentatie-IsoStone-onderdorpel-houten-kozijnen.pdf).
- DTS heeft voor deze varianten openbare maattekeningen. [HS-blad 1 en 2](https://www.onderdorpels.nl/wp-content/uploads/2021/04/DTS-HS-neutoverzicht-2021.pdf), [BU67 blad 2](https://www.onderdorpels.nl/wp-content/uploads/2021/06/DTS-BU67-neutoverzicht-20222.pdf), [BU72 blad 2](https://www.onderdorpels.nl/wp-content/uploads/2022/09/DTS-BU72-neutoverzicht-2022.pdf) en [Innodeen 20676/24](https://www.innodeen.nl/wp-content/uploads/2020/09/20676-24-Innodeen-B.V.pdf). Voor deze zeven modellen is geen originele leverancier-DXF gebruikt.

## Herkomst van CAD-geometrie

Het importscript tools/sill_special.py leest lokale kopieën van de DXF-bestanden. Holonite gebruikt sp gevolgd door het productnummer, een onderstrepingsteken en de diepte of 1 voor het eerste bestand. Product 25 heet hol25. BUVA gebruikt het tekeningnummer. De profielen komen uit SE4 en de neuten uit SE12/10 voor 1464 en SE13/12 voor 1369 bij schuif rechts. Bij schuif links zijn dat SE11/13 en SE11/14. Bij LBI52 sluit een afzonderlijke lijn een kamer. De import controleert de eindpunten en sluit die lus voor de uitvoer. De controlesom op de tekening verwijst naar de profielbron. De DXF bewaart de boogparameters, de 3D-weergave benadert bogen met lijnsegmenten.
