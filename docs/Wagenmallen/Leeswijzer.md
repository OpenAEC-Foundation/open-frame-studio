# Hefschuifpuien · loopwagens en mallen

Open Wagenmallen.ofs in de bijgewerkte Open Frame Studio. P1 en P2 tonen GU-934, P3 en P4 SIEGENIA HS 300, P5 en P6 Roto Patio Lift. De zes voorbeelden gebruiken proefprofielen. Geen van deze puien is vrijgegeven voor productie.

## Invoer en controle

Kies in 3D **Hefschuifbeslag**, **Koppel aan pui** en **Ordermal invoeren**. Gebruik de profielgebonden ordertekening. Leg de referentie inclusief revisie vast, samen met vleugelbreedte, stijlbreedte en vleugeldiepte. De koppeling gebruikt één rechthoekig vak. Bij de voorbeelden zonder leveranciersdorpel is de verdeling symmetrisch met 3 mm zijspeling per einde, 4 mm boven en onder. De profielen zijn rechthoekige proefstukken, zonder vrijgegeven kamers.

- Geef vier oplopende wielassen in mm vanaf de sluitkant. Rechts schuivend wordt automatisch gespiegeld. Het model tekent de assen volgens de orderinvoer. De wagenbehuizingen blijven schematisch.
- Geef voor GU of SIEGENIA één of twee centraal gelegen groeven met start, lengte, breedte en diepte. Een groef die op de vleugelrand uitkomt is open. Een gesloten uiteinde heeft een straal van de halve breedte. Andere freesvormen vereisen een afzonderlijke tekening. Voor Roto volgt de lengte uit de adaptertekening. Vul de diepte in op basis van het profiel.
- Voer per onderboring de afstand uit de sluitkant, de offset uit het vleugelhart, de diameter en de totale diepte vanaf de onbewerkte onderkant in. Positieve offset wijst naar binnen. Deze invoer is handmatig en wordt niet digitaal door de leverancier geauthenticeerd.
- Controleer de stukcode in Controle.csv, de maatketens op blad 3 en het onderaanzicht op blad 4. In DXF staan ondergroeven op WAGENGROEF, ingevoerde boringen op ORDERMAL en uitsluitend gemeten referenties op CONTROLE. De proefprojecten bevatten geen verzonnen boormal. De onderzijde is in DXF apart onder het vooraanzicht getekend.
- De geometriecontrole detecteert onder meer verkeerde FB, afwijkend vleugelprofiel in de ingevoerde maten, overlappende boringen en boringen die een rand of stijlverbinding raken. Controleer daarnaast zelf het profiel, de versterking, het beslaggewicht, montagetoleranties, gereedschap en proefstuk. Geen CNC-export.

## Broncontrole

**GU-934 hout** · [Boormal 6-39690-01-0-0](https://www.g-u.de/de-de/shop/bohrlehre-6-39690-01-0-0~p154968), [isometrische producttekening van 9 mei 2018](https://www.g-u.de/Medien/Produktabbildungen/GU%20Bau/Beschlagdaten/Katalogdaten/6-39690-01-0-x_kd01.pdf) en [montagehandleiding G34777](https://beschlagswelt.de/mediafiles/Sonstiges/Einbauanleitung%20HSK%20934%20937.pdf). De asafstanden zijn niet uit het perspectief afgeleid. Blad 7 verwijst naar 0-48511-FJ, 0-48512-FJ en 0-48567-FJ. Deze ontbreken. Gebruik geen maatvoering van een ander profielsysteem. De voorbeeldkast 22 × 230 × 60 en de offset −10 zijn fictief. Greepas en referentiehoogte zijn eveneens proefmaten.

**SIEGENIA HS 300 92/30 KH0130-01** · [Montagehandleiding mei 2014](https://www.siegenia.com/api/service/file/194876_de?locale=de), bladen 6, 18, 22–23, 26–27 en 30–34. [Catalogus augustus 2014](https://catalog.siegenia.com/pdf_downloads/portal_pk_hs300_de.pdf) bladen 100 en 103. Sluitpenhoogtes zijn maten volgens afbeelding 21 en geen algemene boorhoogtes vanaf de vleugel. De stanglengte volgt FB − 620. De catalogus bevestigt FH − 115 voor de aandrijving, terwijl het montageblad FH − 120 geeft. Geen keuze zonder orderbevestiging. H48.HS_HZS103DE met doorsneden en wagenassen ontbreekt. De hoekmal geldt alleen op ECO PASS B203.

**Roto Patio Lift kunststof** · [IMO 324 DE v1 van maart 2021](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf), bladen 37, 74–81, 87 en 92. Standaardbeslag, adapter, profielcilinder, geen DesignLocking. De diepte 36, de greepas 42, het oplegvlak 20 en de groef 20 zijn proefmaten. Onderlegger 7,5 is een voorbeeld uit de tabel. De getoonde kunststofprofielen zijn geen bevestigd systeem. De gekoppelde glasregels blijven geblokkeerd.

De tekening s20a1287-900 op blad 80 geeft een breedte van 22 mm. Een eerder voorbeeld met 24 mm mag niet zonder controle worden hergebruikt. In de meettekening is de 365 mm achterfrezing als ijklengte gebruikt en de 60 mm eindmaat als controle. De twee voorste wielassen zijn op circa 274,4 en 124,4 mm uit het binnenste freesuiteinde gemeten. De achterste assen liggen in de tekening op circa 272,1 en 122,1 mm uit de achterzijde. De getoonde verzinkingen zijn gemeten uit dezelfde vectorweergave. Dit zijn géén zelfstandig bemate posities en ze sturen de boorbewerkingen niet aan.

Herhaal de meting met tools/roto_review.py en het vectorbestand met SHA256 32f37a3f78b5f2c6694820517f83a1f07f27fb1cb7b0f1cce19d2f6e58a4c116. Geen native DWG-, DXF- of STEP-bestanden van deze leveranciers werden gevonden die alle ontbrekende bewerkingen vastleggen.
