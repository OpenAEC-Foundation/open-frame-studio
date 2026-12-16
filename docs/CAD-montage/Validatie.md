# CAD-montage en slotkasten · 16 december 2026

**Status: geometrieproef. Geen productie- of CNC-vrijgave.** De drie PDF's zijn opnieuw gedownload en op inhoud en bijlagen gecontroleerd. De SHA-256-controlesommen kwamen overeen met de eerder geraadpleegde kopieën. Ze bevatten geen bijgevoegde CAD-bestanden. In publiek toegankelijke bronnen is voor deze drie selecties geen passende oorspronkelijke DWG-, DXF- of STEP-ordermal gevonden. De DXF's in deze map zijn eigen proefbestanden.

## Bronnen en onafhankelijke controles

- [GU K-16488-00-0, productblad](https://www.g-u.de/Medien/Produktabbildungen/GU%20Bau/Beschlagdaten/Katalogdaten/K-16488-00-0-x_kd01.pdf). De isometrische weergave van de wagens geeft geen bruikbaar montagenulpunt. Geen asposities of boormaten uit perspectief gemeten. Alle bewerkingen in Montage.dxf zijn fictief. SHA-256 `18ac755d9a5baebaa5169b927b00963d8ce8c82850e56a25ba3a5e6e23af67b7`.
- [SIEGENIA PORTAL HS 300, KH0130-01, mei 2014](https://www.siegenia.com/api/service/file/194876_de?locale=de), bladen 22 en 30, afb. 15 en 25. De verbindingsstang is FB min 620. Dat geeft geen wielassen. Voor de schijffrees Ø200 is het rechte traject ten opzichte van het greephart −70 tot +30 mm. Dit geeft 100 mm recht traject met hart −20 mm, breedte 22 en diepte 62 mm. In de rekenproef markeert een rechthoek dat traject. De 3D-uitsparing heeft gebogen uitlopen. De profieltekening H48.HS_HZS103DE ontbreekt. SHA-256 `f3ed266072da57b28a21e3048066b5edb7531d55f8db322170a9f43ec8d58740`.
- [Roto Patio Lift PVC, IMO 324 DE v1, maart 2021, kopie bij distributeur](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf), blad 76. Alleen doornmaat 37,5 met profielcilinder. Breedte 22, lengte 232, bovenkant 114 boven het greephart, hart 114 − 116 = −2 mm. Bij de gekozen proefonderlegger van 7,5 mm geldt 32 − 7,5 = 24,5 mm vanaf de beslagoplegging. Het model telt de profielgroef apart mee. Blad 80, s20a1287-900, biedt geen digitaal gevalideerde ordermal. SHA-256 `32f37a3f78b5f2c6694820517f83a1f07f27fb1cb7b0f1cce19d2f6e58a4c116`.

## Proberen in Open Frame Studio

1. Open CAD-montage.ofs, P1 of P2, en kies **3D → Hefschuifbeslag → CAD van leverancier**. Kies Montage.dxf. Beide puien bevatten de geïmporteerde proefmal al.
2. De twee montagepunten zetten de sluitkant op (400,165) en de lengteas op 90°. Controleer de hartlijn en dwarsrichting. Bij omkering van de schuifrichting spiegelt de pui zelf. De vier wielassen staan op 125, 265, 1273 en 1413 mm vanaf de sluitkant.
3. Na overnemen moeten de vijf boringen 48 mm diep zijn, de groeven 32 mm en de zevenhoekige uitsparing F1 14 mm. De afgeronde proefkast is 22 × 226 mm met diepte 62 en hart −12. In beide 3D-modellen zijn de dieptes met snijstralen gecontroleerd. Controleer ook P1/P2.pdf blad 3 en 4 en de DXF-laag VRIJE_CONTOUR. De PDF is schematisch.
4. Open Wagenmallen.ofs. Selecteer P3 of P4 voor SI-rekenproef.dxf, P5 of P6 voor RO-rekenproef.dxf. **Slotkast toetsen** vergelijkt met de berekende systeembewerking. Een afwijking blokkeert de overname. De bestaande wagenmal blijft bij deze losse toets behouden. Een losse GU-kast vult het orderformulier in en moet daarna worden opgeslagen.

## Ondersteunde invoer

DWG en tekst-DXF gebruiken hetzelfde 2D-pad. Kies de laagfunctie zelf bij afwijkende laagnamen. MONTAGEPUNT en EINDPUNT zijn elk één punt of cirkel op de hartlijn van de vleugel. De onderlinge afstand moet FB zijn. Bij één startpunt blijft de hoek handmatig. GREEPHART markeert het lokale nulpunt van het afzonderlijke kastaanzicht, met lengte langs de positieve dwarsas. De positie van de greep in het kozijn volgt de beslagset en de ingevoerde profielmaten.

SLOTKAST_DEPTH_62 is een gesloten groef met twee halve cirkels. GETRIEBEKASTEN_D200_DEPTH_62 vereist het rechthoekige freespad en de expliciete gereedschapsdiameter. CONTOUR_DEPTH_14 is een gesloten polylijn van rechte stukken met constante diepte vanaf de vleugelonderkant. Maximaal acht contouren van 3 tot 128 hoekpunten tussen de stijlen. De controle gebruikt omsluitende rechthoeken, waardoor ook sommige dicht naast elkaar gelegen vormen kunnen worden afgekeurd. Vrije splines, binnenringen, variabele dieptes en willekeurige 3D-vormen vallen buiten deze import.

STEP kiest het onderdeel, de assenvolgorde en het bewerkingsvlak voor als profielmaten en groefeinden precies één oplossing geven. Controleer zelf de sluitkant, de dwarsrichting, de cilindertypen en alle aantallen. De nieuwe vrije contouren en slotkastpaden gebruiken de 2D-lezer. Niet-ondersteunde geometrie kan ontbreken in de voorvertoning.

## Voor vrijgave

Vergelijk per artikel en revisie een originele bemate ordermal en bijpassende profieldoorsnede met het resultaat, inclusief assen, bevestigingen, aanslag, gereedschapsradius en diepten. Controleer bereikbaarheid, versterking, tolerantie en proefstuk op de bedoelde machine. De geometriecontrole bewijst geen passing of belastbaarheid. Gebruik de proefbestanden uitsluitend voor softwarecontrole.
