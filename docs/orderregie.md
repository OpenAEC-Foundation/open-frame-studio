# Van startstukken naar order · 2026.51.21

Open **Project → Projectregie → Orderregie**. De bovenste keuzelijsten bepalen het merk en de positie. De tweede navigatieregel bevat de werkruimten. Bewaar ingevulde gegevens in het onderdeel en sla daarna het projectbestand op.

## Praktijkproef

1. Importeer het bronmodel opnieuw. Nieuwe imports bewaren de GlobalId's van los gemodelleerde vleugels. Oudere OFS-bestanden kunnen die koppeling missen.
2. Kies bij **Aansluiting** het oorspronkelijke IFC-bestand in hetzelfde coördinatenstelsel. Kijk per positie naar materialen, voegen en overlap. Een IFC-sparing kan veel dieper zijn dan het materiaal dat hij doorsnijdt.
3. Kies **Beweging** en controleer de proefstand, openingsrichting en scharnierkant. Lees het model in voor de 3D-proef. Een nieuwe stand vereist een nieuwe proef.
4. Vergelijk twee bronbestanden in **Project → Contourcontrole → IFC-revisie**. Neem alleen de verplaatsingen over en controleer de gewijzigde aansluitingen. Een nieuwe of verdwenen GUID blijft een aparte beslissing.
5. Kies in **Orderregie** de merken en bladmaat, verifieer de beslagstaat en registreer controles per positie. Houd controles, interne vrijgave en daadwerkelijke productiebeslissing gescheiden.

## Functies en grenzen per ontwikkelpunt

| Nr. | Waar | Werking en controle |
|---|---|---|
| 1 | Beweging | Toetst een rechthoekig draai- of kiepvolume tegen driehoeken van gangbare IFC-gebouwonderdelen in stappen tot 2°. Dit is een steekproef. Beslag, vrije contouren en onderlinge bewegingen van vleugels blijven te beoordelen. |
| 2 | Aansluiting | Leest materiaalnamen en diktes uit rechtstreeks gekoppelde IFC-materiaallagen. Bij drie opeenvolgende sparingen met herkenbare isolatie volgt een voorstel voor buitenblad, spouw, isolatie, binnenblad en negge. |
| 3 | Aansluiting | Het bevestigde voorstel vult de wand en de vier laagafstanden op merkniveau. Controleer alle posities van dat merk. Details worden uit de actuele parameters getekend. |
| 4 | Vrijgave | Toont bron en revisie van gekoppelde leveranciersprofielen. Leg de bronhash vast om een latere afwijking te zien. Alleen beschikbare bronprofielen zijn gedekt. |
| 5 | Vrijgave | Controleert de beschikbare randaansluitingen op glasconflicten, oplegging, sponning en achterhout. Niet-gemodelleerde afdichtingen vragen een eigen beoordeling. |
| 6 | Tekeningen | Kies meerdere merken voor een koppelstudie in projectvolgorde. Stel hoek en voeg in en bewaar de opstelling. De studie verandert de bouwkundige plaatsingen niet en genereert geen hoekstijl. |
| 7 | Onderlegger | Trek rechte lijnen en kwadratische en kubische Béziers over. Curven worden benaderd met lijnsegmenten. Voor ronde en getoogde kozijnen bestaan afzonderlijke contourtypen. |
| 8 | Werkvloer | Een schuifregelaar scheidt de onderdelen in de diepte. De nummering volgt de modelvolgorde. Controleer de werkelijke montagevolgorde apart. |
| 9 | Contourcontrole | Vergelijkt GUID, maat, vorm, vakken, draairichting, type en positie tussen twee modellen. Nieuwe en verdwenen posities worden apart gemeld. |
| 10 | IFC-revisie | Zuivere translatie van een gemeten positie met overeenkomende bron wordt een keer toegepast. Eigen verschuivingen, vakken, beslag en profielen blijven behouden. Rotaties en vormwijzigingen vragen beoordeling. |
| 11 | Tekeningen | Exporteer positienummers op basis van bedrijfsvoorvoegsel, woning, niveau, gevel en volgorde. De codes worden opnieuw berekend bij wijziging. |
| 12 | Tekeningen | Gevelprojectie vanaf buiten met merk en maten. Groepeer op gevelnaam of oriëntatie. Controleer overlappende projecties bij verschillende dieptes. |
| 13 | Levering | BCF 2.1-archief met omschrijving, detailnaam, kozijn-GUID voor gekoppelde posities en orthogonale camera. De selectie betreft de samenstelling. |
| 14 | BIM | Start de desktopviewer en voeg een verse kopie toe. Stuur de actieve positie of volg de viewerselectie elke 1,5 seconde op dit tabblad. Modelwijzigingen vragen een nieuwe overdracht. |
| 15 | Levering | Bewaar per opdrachtgever een merkselectie met onderdelenexport of LOD. Toets aanvullende ILS-eisen afzonderlijk met IDS. |
| 16 | Tekeningen | Buitenaanzichten op A4/A3 met buitenmaat en vakgegevens. Controleer de detaillering en maatvoeringsregels vóór uitgifte. |
| 17 | Tekeningen | Genereert horizontale en verticale middensneden en voegt gelijkwaardige sneden met dezelfde profielgegevens samen. Gebruik het detailboek voor afwijkende snijposities. |
| 18 | Vrijgave | Registratie op naam met rapportnummer, controles, actuele visuele beoordeling per positie en ontwerpversie. Wijzigingen kunnen een eerdere beoordeling ongeldig maken. Geen gecertificeerde ondertekening of blokkade van externe machines. |
| 19 | Werkvloer | Grote bediening, barcode-invoer via toetsenbordscanner, werkbladen en urenregistratie. Gebruik een positie-GUID bij herhaalde merken. |
| 20 | Voorraad | Registreer aantallen hout, glas en beslag per artikel en exporteer tekorten. Reststukken staan onder Werkplaats. Tellingen zijn projectgebonden. |
| 21 | Voorraad | Voeg de geëxporteerde zaagvraag van een tweede project toe aan de eigen zaaglijst. Controleer uitgesloten profielen en voorraad vóór bestellen. |
| 22 | Productiecontrole | Bij berekende freesbanen met simulatie kun je gereedschapsposities in drie projecties doorlopen. Bestaande afstandscontroles blijven leidend. Geen machinevrijgave of aansturing. |
| 23 | Werkvloer | Beslagstaat op basis van productiedata en eigen artikelreferenties. Onbekend beslag wordt gemeld. Controleer boorposities aan de hand van de ordermal. |
| 24 | Werkvloer | Beweeg door de 3D-laadvolgorde van een bok met ingevoerde massa's. De proef visualiseert de stapeling. Borging, verpakking en kraanbereik vallen erbuiten. |
| 25 | Bedrijf | Begroot materiaal, arbeid en machine-uren met verlies en opslag. Het machine-uurtarief geldt hier voor alle ingeplande fase-uren. |
| 26 | Bedrijf | Gebruik het voorbeeld voor CSV en XLSX met vijf kolommen en één tarief per onderdeelrol. Alleen waarden op sheet1 worden ondersteund. |
| 27 | Kosten | Nacalculatie telt geregistreerde minuten tegen het arbeidstarief en werkelijk geboekte uitgaven. Voorkom dubbel geboekte arbeid. |
| 28 | Kosten | Vergelijk benoemde alternatieven met handmatige prijsverschillen per stuk en per merk. |
| 29 | Offerte | Lokaal klantbestand met bedrijfsnaam, draaibare dieptelagen en afdrukbaar aanzicht. De offerte gebruikt de bestaande raming en offerteopslag. De afzonderlijke bedrijfscalculatie wordt niet automatisch overgenomen. |
| 30 | Kosten | Fasen per merk worden na de levertijd ingepland. Een gedeelde machine wordt achtereenvolgens belast. De uitkomst is in werkdagen vanaf orderdatum. |
| 31 | Tekeningen | Wijzig basis-RAL en een compatibele lokale profielset voor meerdere geselecteerde merken. Eigen onderdeelkleuren kunnen voorgaan. |
| 32 | Herstel | Doorloop de bewerkingsgeschiedenis van het actieve editorkozijn. De miniaturen tonen buitenmaten. Projectbrede bewerkingen vallen buiten die geschiedenis. |
| 33 | Herstel | Na 2,5 seconden zonder nieuwe wijziging wordt bij lokale bewerkingen een herstelkopie in IndexedDB gemaakt. Maximaal vijf kopieën per gebruikersprofiel, inclusief prijzen en foto's. Download als OFS om te heropenen. Geen back-up voor Docs-gehoste projecten. |
| 34 | Bedrijf | Deel versiegebonden JSON met tarieven, artikelnummers en standaarden. Importeren en opslaan gebeurt per project. Geen centrale server. |
| 35 | MCP | De leestool frame_projectcontrole doorloopt alle merken en geeft suggesties voor contour- of merkproblemen. Geen automatische wijziging. |
| 36 | Beweging | Houttextuur, schaduw, reflectie en draaibare weergave. Materiaalstudie zonder fotorealistische garantie. |
| 37 | Onderlegger | Open een PDF-pagina, PNG of JPEG. Kalibreer met twee punten en trek de contour handmatig over op een passend merk. De buitenmaat moet binnen 2 mm overeenkomen. |
| 38 | Project | Controles op merk, dagmaat en dubbele positie-identiteiten bij projectwijziging en opslaan. De IFC-projectexport controleert deze gegevens opnieuw. De interne vrijgave heeft aanvullende controles. |
| 39 | Orderregie | De gekozen rol onthoudt lokaal het starttabblad. Deze keuze geeft geen toegangsrechten. |
| 40 | Vrijgave | Per merk zijn open controles, actuele aanbieding en interne vrijgave zichtbaar. De voortgang van transport en oplevering vereist nog aparte registratie. |

## Validatie

De lokale proeven gebruikten twee IFC-modellen met 11 en 35 posities. De revisieproef verplaatste de gemeten brongegevens gecontroleerd 185 mm en controleerde op dubbel toepassen. De bewegingsproef doorliep 34 vleugels met een proefstand van 90° voor deuren en draaistanden en 15° voor kiepramen. Bij ontbrekende informatie is een proefrichting gekozen. Een raakvlak vraagt controle van de werkelijke uitvoering. De tests leveren geen productievrijgave op.
