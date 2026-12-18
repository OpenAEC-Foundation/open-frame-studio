# Draaideel en dorpel in Open Frame Studio

Open [het proefproject](detailproef/draaideel-en-dorpel-proef.ofs) met deze versie van de software. Kies **Kozijnstaat → Werkvoorbereiding → Praktijkcontrole**. Selecteer een merk en ga naar de vier doorsneden. Via **Principedetail** bewerk je de instellingen voor die zijde. Dit kan ook bij de randdetails van het kozijn in de editor.

## Proeven met het voorbeeldproject

| Merk | Ontwerp | Wat kun je controleren? |
| --- | --- | --- |
| A | Dubbele deur onder een getoogd bovenlicht | Wissel tussen vakken aan dezelfde stijl. Bij het deurstel volgt de rechterstijl de rechtervleugel. |
| B | Melkmeisje | De deur loopt door tot de onderdorpel. Het glas naast de deur eindigt boven de borstwering. |
| C | [Paneeldeur met composietdorpel](detailproef/detailproef-C.svg) | Controleer de paneeldikte, paneellat, het buitenpeil en de geprojecteerde goot. Wijzig de basismaat. Een te hoge basis geeft een waarschuwing. |
| D | Vast glas | Vergelijk de glassponning van de onderdorpel met die van de stijl. Een afwijkend profiel kan een andere glaspassing vragen. |
| E | [Binnendraaiend raam](detailproef/detailproef-E.svg) | Test onderaan een gemeten naad van 5 mm of een afschot van 6°. Bekijk de afzonderlijke meldingen. Vergelijk een sleuf met een ronde opening voor glasbeluchting. |
| F | [Buitendraaiend raam](detailproef/detailproef-F.svg) | Vergelijk de aanslag met E. De vleugel draait naar buiten, terwijl het glas van binnenuit wordt geplaatst. |

Het proefproject gebruikt fictieve gegevens. Instellingen gelden per kozijnzijde. Een gemeten naad hoort bij het gekozen vak aan die zijde. Kopiëren van randinstellingen neemt de metingen van een andere zijde niet over. Sla het project op als .ofs om wijzigingen te bewaren. SVG-uitvoer is op schaal 1 op 5 bij afdruk op 100 procent.

## Hoe de doorsnede wordt opgebouwd

De software gebruikt de vakgeometrie, draairichting, glaszijde, profielmaten en paneelgegevens van het project. De bewegende vleugel en de glasopsluiting worden apart berekend. De doorsnede toont de gesloten toestand. Bij een passend houten opdekprofiel kan de cataloguscontour rechtstreeks worden gebruikt. In andere gevallen is het een parametrische schets. De standaardinstellingen zijn ontwerpkeuzes en hebben geen status als gecertificeerd systeem.

Het model onderscheidt de omtrekspeling van het glas, de geometrische ruimte bij de vleugel, de vrije ruimte bij de eerste aanslag en de werkelijk gemeten afhangnaad. Alleen een ingevoerde meting wordt met de afhangrichtlijn vergeleken. Bij ontbrekende hangzijde of beslagafhankelijke naden blijft een numeriek oordeel achterwege.

De berekening van de glasbeluchting gebruikt per ruit de breedte van de onderste sponning. Ze controleert de totale doorsnede en de onderlinge verdeling van de voorgestelde gaten of sleuven. De blauwe onderbroken lijnen geven de richting aan. De werkelijke uitmonding, steldelen, doorlopende dichtingen, vrije afvoer en plaatselijke obstakels moeten nog op een productspecifieke tekening worden gecontroleerd.

## Bronnen en toepassingsgrenzen

| KVT-bron | Verwerking |
| --- | --- |
| [12.2 Sponningmaten](https://kvt-online.nl/het-eindproduct/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/12-2-benamingen-en-afmetingen-van-sponningen-zie-tekening-12-01) en [12.05 Binnenbeglazing](https://kvt-online.nl/wp-content/uploads/2024/09/12.05.pdf) | Glasinval, omtrekspeling, glaslat, hieldichting en indicatieve glasbeluchting. Controleer het systeem van glasleverancier en dichtingen apart. |
| [13 Buitensponningen](https://kvt-online.nl/het-eindproduct/13-kozijnen-met-buitensponningen/) en [13.02 Luchtdichting](https://kvt-online.nl/wp-content/uploads/2024/09/13.02.pdf) | Aanslag, omtrekdichting, afschot en bescherming van de bovendorpel. |
| [14 Binnensponningen](https://kvt-online.nl/het-eindproduct/14-kozijnen-met-binnensponningen/) en [14.02 Afvoer](https://kvt-online.nl/wp-content/uploads/2024/09/14.02.pdf) | Eerste en tweede aanslag, afstand, vrije ruimte en twee doorsneden voor de afvoergoot. |
| [20 Ramen](https://kvt-online.nl/het-eindproduct/20-draaiende-delen-ramen-om-verticale-en-of-horizontale-as/) en [20.01 Raamstellen](https://kvt-online.nl/wp-content/uploads/2024/09/20.01.pdf) | Draairichting, opdek en vergelijking van gemeten naden met de tabel in 20.4.1. |
| [28 Deurkozijnen](https://kvt-online.nl/het-eindproduct/28-deurkozijnen/) | Afhangnaden van enkele deuren en deurstellen, en aanduiding van de schaafhoek aan de sluitzijde. |
| [11.3 Situering van het hout](https://kvt-online.nl/11-kozijnaansluitingen/11-3-situering-onderzijde-stijlen-en-laaggelegen-onderdorpels) en [BRL 0813](https://kvt-online.nl/wp-content/uploads/2025/05/BRL-0813_01-03-2024_Laagreliefdorpels.pdf) | Signalen voor de hoogte ten opzichte van het watergedragen vlak, duurzaamheid en leverancierstoets. De basismaat is de dikte van de getekende dorpelvoet, niet de opstaphoogte van de afgewerkte vloer. |

De regeling is gericht op draaiende delen in hout. Voor schuif-, taats- en kunststof- of aluminiumsystemen is een passend systeemdetail nodig. De laagreliëfvariant schetst de doorsnede van de voet en de opstand. Neuten, verankering, ondersteuning, thermische prestaties, beslagruimte en toegankelijkheid moeten per product en aansluiting worden getoetst. De nieuwe instellingen veranderen de detailweergave, controle en SVG. Ze wijzigen geen zaaglijsten, 3D-profielen, werkplaats-PDF's of CNC-uitvoer.
