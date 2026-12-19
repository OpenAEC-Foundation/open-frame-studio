# Projectaanpak in 2026.51.26

Open **Project → Projectregie → Orderregie → Projectaanpak**. Kies een merk en begin op Route. Bij een bewerking gelden de wijzigingen voor alle posities van het gekozen merk. Splits afwijkende exemplaren eerst. Maak voor een ingrijpende wijziging een merkversie en bewaar het projectbestand. Een werkplaatsstudie is geen opdracht voor een machine.

## Ontwerp en controle

| Nr. | Mogelijkheid | Werking en grens |
|---|---|---|
| 1 | Aanpassen aan IFC | Meet in Aansluiting. Kies bij ambiguïteit de wand per positie. Maten en revisies berekent buitenmaten en lokale verplaatsing bij gelijke doelmaten. Bevestig het voorstel en meet opnieuw. |
| 2 | Houtverbinding | De montagestudie toont pennen of deuvels op basis van de hoekkeuze en ingestelde maten. Schuif de onderdelen uit elkaar. De contramal en negatieve freesvorm zijn niet opnieuw berekend. |
| 3 | Detailboek | Route en Tekeningen genereren lokale HTML met alle randdetails per vak en merk. Druk af op A4 zonder browserkop of voettekst. Eén detail per blad. |
| 4 | PDF, IFC en eigen ontwerp | Open de IFC-selectie en zoek kaders in Onderlegger. Zet de projectcontour aan. Blauw is het ontwerp, rood het beschikbare IFC-raster. Visuele schaalvergelijking. |
| 5 | Wandaansluiting | De bestaande laagherkenning vereist drie eenduidige wanddelen. Ankerverdeling volgt de ingevoerde randafstand en steek. Ondergrond en draagvermogen blijven te controleren. |
| 6 | Profieladvies | Vul op Materiaal leveranciersgrenzen per glasmaat, gebruik en glasmassa in. De lijst toont mogelijke artikelen. Wind, veiligheidsklasse en volledige vleugelmassa apart toetsen. |
| 7 | Maat wijzigen | Dubbelklik op een bewerkbare maatlijn in de 2D-editor of klik op het getal. |
| 8 | Vak in 3D | Dubbelklik in een vak. Wijzig de vulling of kies de openingsrichting. Beperkt tot vast glas, draaikiep, deur en paneel. |
| 9 | Maakbaarheid | Kies een kaart op Route voor de blokkades van dat merk. Bekijk ook de projectcontroles in Vrijgave. |
| 10 | Werkvolgorde | Route leidt langs acht bestaande schermen. De werkvoorbereider beoordeelt de gegevens en geeft vrij. |
| 11 | Magnetisch uitlijnen | Bij slepen worden aangrenzende vakken gelijk binnen 6 mm van het midden. Alt onderdrukt dit. |
| 12 | Maatketen | De gekoppelde verdeling behoudt de verhoudingen of maakt vakken gelijk. Het laatste vak vangt afronding op. |
| 13 | Symmetrie | Verdeel de maatwijziging over de twee buitenste vakken. Binnenliggende maten blijven gelijk. |
| 14 | Spiegelen | Rechthoekig raster met vakken en scharnierkant. De kern herberekent automatisch beslag. Handmatige mallen en afwijkende verbindingen vergen aparte controle. |
| 15 | Gebogen stijl | Teken drie punten voor een kwadratische boog. Bewaar de 3D-studie bij het merk. Deze splitst het glas niet en komt niet in zaaglijst of IFC. |
| 16 | Erker en hoek | Kies onder Tekeningen meerdere merken in projectvolgorde. Stel hoek, voeg en koppelbreedte in. Lokale montageopstelling met behoud van IFC-posities. |
| 17 | Koppelstukken | Bewaar de samenstelling voor de voorraadlijst en afzonderlijke CSV. Eén set per opgeslagen opstelling. |
| 18 | Historische vormen | Kies uit twaalf buitenvormen met voorbeeld. Controleer vakken, bogen en beslag na toepassing. |
| 19 | Leveranciers-CAD | Lees gesloten rechte polylijnen uit DXF of DWG. Neem volledig ingesloten contouren optioneel mee als tekenlaag. Bogen, lagen en exacte profielkamers vergen controle. |
| 20 | Sponning herkennen | Automatisch bij een enkel haaks zespuntprofiel met sponning rechts. Bij andere contouren handmatig instellen. |

## Werkplaats

| Nr. | Mogelijkheid | Werking en grens |
|---|---|---|
| 21 | Dichtingen | Afzonderlijke stroken op beide glasvlakken van rechthoekige ruiten in de studie. |
| 22 | Glasblokken | Toets twee onderste blokken op ruimte en overlap. Geen toets van diagonale klossing of draagkracht. |
| 23 | Waterafvoer | Kies waterslag, lekdorpel of raamdorpelsteen met diepte en overstek. Stap 4 toont de ruimte. Details zoals afschot en eindstukken zijn leveranciergebonden. |
| 24 | Stelrand | Keuze uit multiplex, hardhout of kunststof. Vaste studiedikte 18 mm. |
| 25 | Ankers | Verdeling per rand, inclusief begin en einde, met CSV. Pas voorbeeldwaarden aan op het montagevoorschrift. |
| 26 | Bouwtype | Kies metselwerk, HSB, prefab beton of renovatie. Dit wijzigt wandtype en bouwsituatie. Controleer alle laagdiktes. |
| 27 | Bewegend beslag | De schematische kruk beweegt met de eerste vleugel. Geen volledige beslagkinematica. |
| 28 | Bewerkingen | Ordermal onder Techniek met freesvlakken en optionele drills. Per boring gelden part (slot of kom), z vanaf onderzijde opening, y vanaf buitenvlak, diameter en depth in mm. Controle op referentiemaat en dubbele boringen. |
| 29 | Gereedschapscontrole | Voeg bij genormaliseerde stukken clamps toe als lijst van objecten met from en to. Geef per bewerking endX en holderDiameter op. Toets langs de lengte inclusief gereedschapsstraal. Zonder klemgegevens geen klemtoets. Geen simulatie van een volledige machine. |
| 30 | Montage | Vier stappen tonen kozijn, vleugel, glas en aansluiting. De studie heeft een schuif voor de onderlinge afstand. |
| 31 | Houtvolume | Bruto en netto zaaglengte maal rechthoekige doorsnede. Onbekende doorsneden zijn apart vermeld. Freesverlies ontbreekt. |
| 32 | Plaatverdeling | Rijindeling per paneeltype met zaagsnede zonder rotatie. Controleer materiaal, dikte en nerfrichting voor bestelling. |
| 33 | QR | Zoek de werkbon in het hele project. De code bevat positie, ontwerpversie en stuk. |
| 34 | Werkstation | Werkbon toont per status de volgende controle. Capaciteit filtert de planning per station. |
| 35 | Vervanging | Archiveer de voortgang van het stuk en start opnieuw. Een herstelmelding blokkeert de normale vrijgave totdat deze beoordeeld is. |

## Uitwisseling en bedrijfsvoering

| Nr. | Mogelijkheid | Werking en grens |
|---|---|---|
| 36 | BCF | Kies in Levering de positie of een gekoppelde IFC-component via GlobalId. |
| 37 | IFC-revisie | Open bij Contourcontrole twee revisies. Bij verschillen toont Oud en nieuw beide rasters met plaatsingsverschil in het aanzicht. Controleer diepte en verdraaiing afzonderlijk. |
| 38 | Revisiestaat | Vergelijk met de laatst bewaarde projectrevisie. CSV vermeldt ook nieuwe en vervallen merken. |
| 39 | IFC-velden | Vrije tekstvelden per merk in OFS_Order bij de reguliere IFC-export. Geen overschrijving van standaardsets. |
| 40 | Bibliotheek | Deel de bedrijfsstandaard en afzonderlijk de gereedschappen en profielgrenzen als JSON. Import na bevestiging vervangt de lokale lijsten. |
| 41 | Merkversies | Herstel het ontwerp bij dezelfde gekoppelde posities. Behoud plaatsingen en werklog. Controle en vrijgave opnieuw uitvoeren. |
| 42 | Klantreactie | De lokale offerte laat opmerkingen per merk toe en geeft een antwoordbestand terug. Identiteit zelf verifiëren. Geen online dienst of digitale handtekening. |
| 43 | Offerte | Aan de bestaande modelbeelden zijn toepassing, kleuren, vullingen, draairichting en glastype toegevoegd. |
| 44 | Korting | Percentage op de tariefregel voor leverancier en productrol in de kostprijs. Eén actief tarief per rol. |
| 45 | Transport | Combineer de eigen lijst met een tweede projectbestand met geldige maten en massa. Exporteer het bokplan inclusief afwijkingen. |
| 46 | Leverfase | Bewaar per positie de fase. Een leeg zoekveld toont alle fasen. |
| 47 | Capaciteit | Eén medewerker per station. Dezelfde medewerker kan meerdere stations bedienen. De planning schuift overlappend werk door. Geen personeelskalender. |
| 48 | Houtpaspoort | Voer een emissiefactor en EPD met fase in. Het resultaat omvat uitsluitend het berekende bruto houtvolume. |
| 49 | Marge en risico | Vergelijk verkoopbedrag met geregistreerde werkelijke kosten en open punten per merk. Controleer of alle kosten zijn geboekt. |
| 50 | MCP | frame_projectcontrole meldt prioriteit en reden per merk voor contouren, duplicaten, draairichting, metingen, herstel en vrijgave. Alleen advies. |
