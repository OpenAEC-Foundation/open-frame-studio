# Open Frame Studio · profielproeven en ordercontrole

16 december 2026 · Werkvoorbereiding · geen fabricagevrijgave

## Basisprofielen

De 39 STEP-bestanden zijn proefstukken van 1000 mm uit de bestaande CAD-bibliotheek voor Holonite en BUVA. X loopt over de lengte, Y omhoog en Z naar binnen. De DXF-oorsprong blijft behouden, inclusief een eventuele negatieve buitenmaat. Open Profielen.csv voor artikel, brontekening, SHA-256, kamers en netto doorsnede. De controlesom betreft de bron, niet het STEP-bestand.

De oorspronkelijke oppervlaktes zijn berekend met afgevlakte bogen. De nieuwe berekening telt per segment de oppervlakte tussen koorde en cirkelboog mee. OpenCascade extrudeert het buitenprofiel met echte bogen en trekt de kamers af. Het volume gedeeld door de lengte moet binnen 0,001 mm² van de analytische doorsnede liggen. Dit is een rekentolerantie. Alle 39 opgeslagen proeven zijn opnieuw ingelezen en gecontroleerd op volume en geldige geometrie. De 39 bronverwijzingen kwamen overeen met lokale CAD-bestanden. Dat bewijst geen actuele orderrevisie.

Kies voor een eigen lengte bij de onderaansluiting **Basisprofiel · STEP**. Het gaat om één doorgaande doorsnede. Onderdelen zoals neuten, losse rails, wisselingen tussen vast en schuivend, eindbewerkingen, boorgaten en afwatering ontbreken in dit bestand. Controleer de Premax-voetmaat en de BUVA-neutschroef per order. Bij DTS zonder broncontour blijft de STEP-optie buiten beeld.

[Holonite documentatie](https://www.holonite.nl/downloads/) · [BUVA IsoStone](https://www.buva.nl/wp-content/uploads/2022/11/Technische-documentatie-IsoStone-onderdorpel-houten-kozijnen.pdf)

## Ordercontrole

Open Kozijnstaat → Werkvoorbereiding → Onderdeelbladen → Ordercontrole. Kies bij een gekoppelde mal het oorspronkelijke bestand opnieuw. Automatische laagkeuze kan afwijken van handmatig gekozen lagen, eenheden of assen. Controleer die in de beslagstudie. De vergelijking gebruikt de volgorde uit de import en de bewerkingen in het model. Nieuwe importen slaan de volledige SHA-256 bij de wagenmal op. Een verkorte hash uit een ouder project blijft als zodanig gemarkeerd. Een bestandshash bevestigt geen leveranciersstatus. Sla per detail het JSON-rapport op vóór het wisselen. De handmatige invoer wordt niet als projectinstelling bewaard.

| Systeem | Nog te verkrijgen of te bevestigen |
| --- | --- |
| [GU-934](https://www.g-u.de/de-de/shop/bohrlehre-6-39690-01-0-0~p154968) | Bemate 6-39690-01-0-0 met aanslag en afstandstuk, 0-48511-FJ, 0-48512-FJ en 0-48567-FJ voor hout. |
| [SIEGENIA HS300](https://www.siegenia.com/api/service/file/194876_de?locale=de) | H48.HS_HZS103DE voor 92/30, PABB0170-52101 en PALB0070-30001. Los FH min 115 versus FH min 120 op. |
| [Roto Patio Lift](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf#page=80) | Vraag het bemate boorbeeld en profiel met versterking op voor 840245 met adapter, s20a1287-900. Gebruik geen 899520/899522. |

Vraag per order ook aanzicht, nulpunt, draairichting, profielcode, oplegvlak, montagehoogten, vrije freesvormen, gereedschapsradius, boordiepten en revisie op. De huidige schuifdelen blijven proefdoorsneden.

## Deeltoetsen

- [KVT 12.2](https://kvt-online.nl/?p=165) voor hout. De glasdikte komt uit de gekozen ruit. Vul de overige maten per detail in. De nominale speling wordt getoetst zonder incidentele afwijking. Achterhout wordt enkel getoetst bij 17 en 20 mm. Controleer de overige hoogten en gelijkmatige speling afzonderlijk.
- Naden bij afhangen volgens [KVT 20.4.1](https://kvt-online.nl/?p=335) en [KVT 28.5.1](https://kvt-online.nl/uitvoeringen-en-bewerkingen/28-deurkozijnen/28-5-hang-en-sluitnaden/28-5-1-uitgangspunten). Draaival- en hefschuifbeslag vragen systeemspecifieke beoordeling.
- Alleen na selectie van reguliere nieuwbouw woonfunctie. [U-waarden](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/energiezuinigheid/), [ventilatie](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/ventilatie/) en [daglicht](https://iplo.nl/regelgeving/regels-voor-activiteiten/technische-bouwactiviteit/nieuwbouw/rijksregels/daglichttoetreding/) worden vergeleken met grenswaarden. Gebruik de projectberekeningen volgens NTA 8800, NEN 1087 en NEN 2057. Controleer ieder gebied en iedere ruimte. De tool berekent geen belemmeringsfactoren of gebouwgemiddelde. Toets toepasselijkheid, uitzonderingen, peildatum en overige voorschriften apart.

## Boorproef

[LinuxCNC](https://linuxcnc.org/docs/stable/html/gcode/g-code.html#gcode:g81) gebruikt G81 met terugkeer naar de beginhoogte. [Grbl 1.1](https://github.com/gnea/grbl) gebruikt losse G0- en G1-bewegingen. Kies één boordiameter per simulatie en let op de uitgesloten bewerkingen. De controle gebruikt de opgegeven slag, boordiepte en het lokale werkstukvlak. Er is geen uitvoer naar de machine. Machineconfiguratie, spil, compensaties, klemmen, botsingen, gereedschapswissels, freesbanen en proefstukmeting zijn niet gevalideerd. Voor een concrete postprocessor zijn machinetype, firmware, goedgekeurd voorbeeldprogramma, gereedschapstabel en opspanplan nodig.
