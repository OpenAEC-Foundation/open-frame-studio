# Van kozijnstaat tot oplevering · 2026.51.24

Open **Project → Projectregie → Orderregie**. Kies bovenaan het merk en de positie. Klik na het boeken ook op **Project opslaan**. De gegevens horen bij het OFS-project. Wijzigingen gelden voor alle posities van het merk, behalve waar de interface een positie of onderdeel noemt.

## Eerste tien stappen

| Nr. | Werkruimte | Uitvoering en controle |
|---|---|---|
| 1 | Onderlegger | Open een PDF, PNG of JPG en kies Bladen doorzoeken. De software gebruikt de tekstlaag of leest een afbeelding lokaal met Nederlandstalige Tesseract OCR. Klik op een gevonden merk om leesfouten te corrigeren. Controleer cijfers, letters en de maateenheid. |
| 2 | Onderlegger | Koppel regels met één gelijknamig merk, gelijke aantallen, buitenaanzicht en buitenmaten binnen 2 mm aan de IFC-identiteiten. Gelijke maten alleen leveren een voorstel. De koppeling bewaart blad en bestandsnaam. |
| 3 | Onderlegger | Kies na kalibratie en herkenning een kader. Open Vakverdeling tekenen. Klik met Stijl of Dorpel in een vak, versleep een lijn of voeg twee aangrenzende eindvakken samen. Ongedaan maken bewaart de laatste zestien grafische stappen. |
| 4 | Onderlegger | Geef bij Vier hoeken de omsluitende rechthoek van één aanzicht op. De software bemonstert de boven- en onderrand in 41 kolommen en stelt een cirkel, segmentboog of veelhoek voor. Neem de buitenvorm over op een passend bestaand merk. Inspringingen met meerdere intervallen per kolom vragen handmatig overtrekken. |
| 5 | Vrijgave | Combinatiecontrole op de beschikbare geometrie, dagmaat, profielbreedte, glaslat, glasdikte, randpassing en dorpelmeldingen. Onbekende en schematische doorsneden vragen beoordeling aan de hand van de leverancierstekening. |
| 6 | Techniek | Genereer de details van aangrenzende vakken aan alle vier de randen. Bewaar per aansluiting een SVG met legenda. Wandgegevens komen uit het project. Ontbrekende lagen worden niet uit de afbeelding afgeleid. |
| 7 | Contourcontrole → IFC-revisie | Neem bij ongewijzigde geometrie nieuwe posities en rotaties over. Lokale afwijkingen draaien mee om de bronpositie. Een afwijkende bronreferentie of gewijzigde maat vraagt beoordeling. |
| 8 | Techniek | Laat het bestaande beslagmechanisme ontbrekende sets bepalen en lees per vak de bewerkingsvolgorde. Handmatige keuzes blijven behouden. De JSON met werkstappen bevat geen freesbanen of geverifieerde ordermal. |
| 9 | Vrijgave | Bevestig een scan met naam en rapportnummer. Een gewijzigd ontwerp, onvolledige richting, verouderde bladkoppeling of open herstelmelding kan de interne vrijgave tegenhouden. De voortgangsknoppen controleren die vrijgave opnieuw. Dit is geen vergrendeling van externe machines. |
| 10 | Orderverloop | Bewaar een raming, registreer materiaal, geef intern vrij en boek per onderdeel de voortgang. Registreer daarna vrachtbrief en ontvangst per positie. |

## Onderlegger en BIM

| Nr. | Mogelijkheid |
|---|---|
| 11 | Alle bladen doorzoeken met tekstfilter en paginakeuze. Stoppen werkt tussen de pagina’s. Schakel OCR expliciet in voor scans met een gedeeltelijke tekstlaag. |
| 12 | Tabelregels met koppen Merk of Mark, Breedte of W, Hoogte of H en optioneel Aantal of Qty. Gebruik vaste kolommen met één woord per veld. Daarnaast worden OFS-merkblokken met maatlabels gelezen. |
| 13 | Binnen- en buitenaanzichten volgen zichtbare aanduidingen op het blad. Gemengde en onbekende aanzichten blijven ter controle. De software spiegelt geen vakken op basis van een gok. |
| 14 | Een eenduidige schaal 1 op n in de PDF-tekst kan de hele pagina kalibreren. Gebruik voor afzonderlijk verschaalde aanzichten de vier hoeken. |
| 15 | De vergelijkingsscore trekt punten af voor afwijkingen in naam, afmeting, aantal, oriëntatie en OCR. Het is geen statistische kans. |
| 16 | De tabel toont verschillen in breedte, hoogte en aantal. Gebruik de knop met het merk om de bronregel te beoordelen. |

## Kozijntechniek

| Nr. | Mogelijkheid |
|---|---|
| 17 | Tekeningen genereert bij een hoek een driedimensionale koppelstijl met instelbare breedte en voeg. De kleinste kozijnhoogte bepaalt de lengte. |
| 18 | Bij een rechte koppeling ontstaat een tussenprofiel. Bewaar de samenstelling en download de horizontale contouren in mm. Studieonderdelen worden niet toegevoegd aan de IFC-posities of productiezaaglijst. |
| 19 | Techniek bepaalt bij vaste houten rasterkozijnen een lat per rand uit de beschikbare ruimte. Bij buitenbeglazing onderaan kan een neuslat of ventilatielat volgen. Controleer oplegging en afwatering. |
| 20 | Vervang een vast vak door een rooster. Vul artikel en opgegeven capaciteit in. Het artikel telt mee bij de materiaalbehoefte. |
| 21 | Bij geschikte houten buitendeuren met stijlen van 67 × 114 en vrije onderzijde volgt een voorstel voor DTS BI51 of BU67 inclusief neutartikelen. Bij onbekende richting volgt geen keuze. |
| 22 | Kies automatisch beslag bij een deur. Download bij een meerpuntsluiting de malstructuur. Vul de originele artikelrevisie, de hoogtes z ten opzichte van onderkant vakopening en per slot en kom de offset, breedte, lengte en diepte in mm in. Laad de ingevulde JSON. De vergelijking controleert draairichting, aantal, referentiehoogte, verticale overlap en bereik. De gegevens zijn een controleblad. Materiaaldoorsnede en volledige 3D-freesvorm vragen onafhankelijke beoordeling. |
| 23 | Bewaar een combinatie van raam-, deur- en kozijnprofielen en latten met leverancier en revisie in het project. Toepassing controleert materiaal, toepassing, houtmaat en vaktypen. |
| 24 | Beweging toetst IFC-driehoeken tegen een rechthoekig draai- of kiepvolume. Tussenstanden worden conservatief afgedekt met een marge bij maximaal 0,5° per stap. Een waarschuwing kan vroeg vallen. Uitstekend beslag en onderling bewegende vleugels vereisen eigen controle. |

## Werkplaats, planning en bedrijfsvoering

| Nr. | Mogelijkheid |
|---|---|
| 25 | Werkbon sorteert onderdelen per positie volgens een voorgestelde opbouwvolgorde. Toets deze aan de werkplaatsmethode. |
| 26 | Materiaal gebruikt de zaagoptimalisatie met zaagsnede en oude reststukken. Registreer na uitvoering met een unieke partijreferentie welke resten beschikbaar blijven. |
| 27 | Boek ontvangst en uitgifte met naam en referentie. Negatieve voorraad wordt geweigerd. De registratie geldt per project. |
| 28 | Download een HTML-werkbon met QR en scan de code bij dezelfde positie en ontwerpversie. |
| 29 | Registreer voortgang op afzonderlijke exemplaren. Inkooponderdelen slaan zagen en bewerken over. |
| 30 | Leg uitval vast bij de werkbon en sluit de melding met een oplossing. De registratie bestelt geen nieuw materiaal. |
| 31 | Bewaar per machine gereedschapsnummer, revisie, bewerking, diameter en diepte. |
| 32 | Machinecontrole vergelijkt een genormaliseerde JSON-order met de modelstukken, aantallen, materialen, profielnamen, lengtes, hoeken, gereedschapsgegevens en X-bereik. Download het formaat en gebruik een onafhankelijk uit de machine geëxporteerde order. Een teruggelezen voorbeeld bewijst geen machinecompatibiliteit. Native Bos- en WEINIG-orders zijn niet gevalideerd. |
| 33 | Offerte werkt bedrijfsprijzen bij uit een geselecteerde CSV of XLSX. Controleer de verschillen en bevestig. Gewijzigde leverancier, eenheid of artikelcode wordt geweigerd. Er is geen permanente leveranciersverbinding. |
| 34 | Leg varianten van de projectraming vast met naam en opslag. De bedrijfsprijzen staan los van de projectraming. |
| 35 | Kies een eerdere variant om meer- en minderwerk per merk naar CSV uit te voeren. |
| 36 | Vergelijk begroting met uitgaven en geregistreerde uren tegen het ingestelde tarief. Voorkom dubbel geboekte arbeid. |
| 37 | Levering deelt de bokken in volgens capaciteit, ingevoerde massa en omgekeerde montagevolgorde. De software meldt ontbrekende of te grote posities. |
| 38 | Leg restpunten, oplossingen, vrachtbrief en ontvangst vast. Bewaar het opleverrapport als JSON. |
| 39 | Het orderoverzicht toont begroting, werkelijke uitgaven inclusief arbeid, voortgang en open punten. |
| 40 | Lees via de bestaande lokale API of MCP met de tool **frame_orderverloop** geregistreerde bewerkingen, blad, open punten en aflevermomenten. Filter desgewenst op id. De tool geeft geen vrijgave. |

## Validatie

Twee IFC-bronnen zijn opnieuw ingelezen met de eerder gemeten brongeometrie en opnieuw geëxporteerd. De proeven omvatten 22 merken, 46 posities, 105 randdetails en 34 draaiproeven in beide richtingen. De vijfbladige PDF leverde 17 regels op, waarvan 15 zonder handmatige correctie koppelbaar waren. De OCR-proef gebruikte een gegenereerde rasterafbeelding. De machinevergelijking gebruikte afgeleide testorders met gecontroleerde afwijkingen. Voor productie blijven fysieke praktijkproeven, onafhankelijke machineorders en vrijgegeven gegevens noodzakelijk.

## Nieuw in 2026.51.25

* **Onderlegger** toont per bronregel de passende IFC-posities bij een maatafwijking tot en met 2 mm. Filter op afwijkingen en open Posities. Controleer verdieping, coördinaten en GUID tegen het aanzicht. Verdeel meerdere bronregels over alle exemplaren van één projectmerk. Een positie mag maar één keer voorkomen. Een handmatig gekozen afwijkende merknaam verandert het IFC-merk niet. Bevestig OCR-gegevens eerst via de merkknop. Schakel filters uit en kies Volledige koppelingen opslaan. De CSV vermeldt ook ontbrekende merken. Bewaar daarna het project.
* **Vrijgave** toont de bronregels en posities. Een nieuwe verdeling maakt een eerdere interne vrijgave ongeldig. De API en MCP tonen de bladen per positie en signaleren verouderde koppelingen.
* **Beweging** vergelijkt beide openingsrichtingen met dezelfde IFC-geometrie. Beide resultaten staan in één CSV. Een vrije proefstand bewijst de bedoelde richting niet.
* **Montage en Levering** tonen per positie ontbrekende gegevens en overschrijdingen in mm en kg. In Orderverloop → Levering is de uitzonderingenlijst als CSV beschikbaar.
