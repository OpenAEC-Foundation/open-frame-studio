# Nemef 4139/17 en 4119/17 – maatproef

**Alleen voor controle. Geen productie- of CNC-vrijgave.** Bij gebruik van het lokale proefpakket pak je de map volledig uit en open je Nemefproef.ofs vanuit de app. BU02 is een proef op het 64 mm pasmodel. BI01 bevat handinvoer. De bestanden met TEST in de naam zijn zelfgemaakte rekenvoorbeelden.

## 77, 81 en 82 mm

Kies het montageblad dat bij de levering zit. De bestaande productmatrix en blad A blijven ongewijzigd. De nieuwe keuze 4139-17-12 is een interne aanduiding voor het blad met onderboring Ø12, geen door Nemef uitgegeven revisiecode.

| Bron | Maat kastgat vanaf de deurkant | Cilinderboringen |
|---|---|---|
| [ASSA ABLOY productmatrix 4139](https://nl.assaabloy.com/media/files/Handleidingen/Nemef_MH_veiligheidssloten_4109_4429.pdf#page=3) | B 77 + 2 = 79 mm diep, C 17 + 2 = 19 mm breed | Ø18 en Ø12 |
| [Nemef 4139/17, figuren 1 en 3](https://cdn.paqt.com/pkmapp-production-public/storage/app/public/product-files/4878/manuals/42-5920-2-1389699628.pdf#page=2) | 82 mm diep, 18 mm breed | Ø18 en Ø12 |
| [Nemef 9413917531_A](https://static.gamma.nl/dam/392776/147) | 82 mm diep, 18 mm breed | Ø18 en Ø18 |
| [Nemef 4119, productmatrix](https://static.gamma.nl/dam/699082/147#page=3) | B 80 + 2 = 82 mm diep, C 16 + 2 = 18 mm breed | Ø18 en Ø12 |

[De Jong & Roos](https://www.jrs.nl/nl/1200379-nemef-veiligheidsslot-pc72mm-type-413917-50-din-links) en [Skantrae, blad 85](https://www.houtcentre-debruin.nl/pdf/prijslijst%20Skantrae%20buiten.pdf#page=85) noemen 81 mm voor de 4139. Deze handelsmaat is geen voorschrift voor de freesdiepte. De maatlijn B in de productmatrix omvat de voorplaat. Tel daar geen 4 mm bij op. Alleen bij afzonderlijke meting achter de voorplaat is die correctie nodig. Het is niet aangetoond dat de twee bronnen hetzelfde exemplaar beschrijven.

Meet in het STEP-model van de losse kast vanaf de deurkant. Leg het contactvlak achter de plaat op Z=4. Het proefmodel heeft 77 mm romp achter de plaat en dus 81 mm totaal. Bij 79 mm ontstaat 2 mm overlap en bij 82 mm resteert 1 mm. Controleer daarnaast de vrije ruimte per zijde en boven en onder. De voorbeeldkast heeft in de hoogte geen extra speling. Kies geen ander blad uitsluitend omdat het beter past.

## Bediening en controle

Open de editor, Scharniermal en de slotkast. Kies bij 4139 het montageblad en ga naar Beslagmaten uit CAD. Controleer bij een wisseling alle invoer opnieuw. Oude bronkoppelingen vervallen bij toepassen als ze niet meer bij de variant of maten passen. Een meting vervangt geen leveranciersvrijgave.

Voor de proef BU02 kies je 9413917531_A, artikel 9413917531 en als revisie TEST GEEN ORDER. Voer per bestand de betreffende meetgroepen in. Kies Maten overnemen en daarna Frezingen toepassen. De bestandsidentiteit en meetgegevens blijven in het project.

1. TEST-4139.dxf bevat twee plaatgaten en de kruk- en cilinderboringen. X loopt vanaf de kop, Y=0 op de plaatas en Y=50 op de boormal. Controleer de afstand tot de onderste cilinderboring onafhankelijk van de diameter.
2. TEST-4139.step bevat de houtboringen en schootvolumes. Controleer vlakke bodems vanaf Z=4. Bij verschillende schroefharten tussen plaat en hout weigert de invoer de tweede meting. Ontkoppel pas na controle. De montagebladen noemen schroeven van 40 mm. Bij 4 mm plaat resteert nominaal 36 mm in het hout. Dit is geen voorbooradvies.
3. TEST-kast-81.step bevat alleen het kastvolume. Kies Slotkast toetsen. De opgeslagen meting wordt met het kastgat vergeleken zonder de uitsparing automatisch te vergroten.
4. TEST-contour.dxf bevat twee strikt convexe gesloten polylijnen. Kies Schootcontouren na de volumemeting. Gebruik per schoot 3 tot 64 hoekpunten, vooraanzicht, X vanaf plaatkop en Y vanaf plaatas. De grenzen moeten overeenkomen met de schootvolumes. De 3D-weergave trekt de contour recht uit over de opgegeven uitsteek. De toets gebruikt de omhulling. Afgeschuinde neuzen, variabel profiel en bewegingsbaan zijn niet geverifieerd.

Controleer op blad 2 van Maatcontrole.pdf de zes bronregels, de achterruimte en beide contouren. Druk af op A3 bij 100% en meet de controlelijn. De maatbladen zijn geen boormallen.

## Identificatie van de levering in 2026.51.7

Gebruik bij de slotinstellingen **Levering en productierevisie**. Vul de EAN van het etiket, het lot of ordernummer en de door de leverancier opgegeven productierevisie in. De software controleert de EAN tegen de tabel en tegen het geselecteerde montageblad en CAD-artikel. Partij en productierevisie worden als opgave bewaard. Tekeningrevisies blijven afzonderlijk per meetgroep bewaard. Ontbreekt het bewijs, laat alle drie velden leeg. Op de afdruk staat dan dat de partij en revisie ontbreken.

| Serie | Artikel en bron | EAN |
|---|---|---|
| 4119/17 | [9411917501](https://www.ijzerwarenunie.nl/item/Y19500828/nemef-veiligheidsdeurslot-pc-uitsparing-4119-17-50-dr-draairichting-1-3-9411917501-8713515021102) | 8713515021102 |
| 4119/17 | [9411917502](https://www.sloterop.nl/nemef-veiligheidsslot-4119-17-rechthoekig-pc55-dm50-rvs-din-rs-skg-incl-sluitplaat/) | 8713515021119 |
| 4119/17 | [9411917531](https://www.gyzs.nl/nemef-veiligheidsdeurslot-skg-25x174mm-50mm-9411917531.html) | 8713515021126 |
| 4139/17 | [9413917501](https://www.jrs.nl/nl/1200379-nemef-veiligheidsslot-pc72mm-type-413917-50-din-links) | 8713515136981 |
| 4139/17 | [9413917502](https://www.sloterop.nl/nemef-veiligheidsslot-4139-17-rechthoekig-pc72-dm50-rvs-din-rs-skg-incl-sluitplaat/) | 8713515136998 |
| 4139/17 | [9413917531](https://www.ijzerwarenunie.nl/item/Y19500841/nemef-veiligheidsdeurslot-pc-uitsparing-4139-17-50-dr-draairichting-1-3-blister-9413917531-8713515123400) | 8713515123400 |

De [4119 bij Nauta](https://www.nauta.com/nl/260937-nemef-veiligheidsinsteekslot-4119-skg) is opgegeven als 122 × 81 × 16 mm. Een kast van 122 mm past niet in de matrixhoogte van 116,5 mm. Meet de geleverde kast. Voor [4139 bij Nauta](https://www.nauta.com/nl/260939-nemef-veiligheidsinsteekslot-4139-skg) staat 150 × 81 × 17 mm vermeld. De handelsgegevens bepalen niet automatisch de montage-instructie of de aanmaakrevisie.

## Aanvullende artikeltekeningen van Nauta

Activeer **Artikeltekening Nauta (TEK)** voor de afwijkende geometrie. Gebruik **TEK-maten overnemen** om de actieve velden bij te werken. Controleer het eerste schroefhart vanaf de plaatkop voordat je het tweede afleidt. Oude CAD-koppelingen van een andere variant vervallen bij toepassen. De uitsparing, de kruk- en cilinderas en de schootvolumes volgen de gekozen variant. Bij 4139 met de algemene matrix is 79 mm te ondiep voor deze kast.

| Maat in mm | [4119/17](https://www.nauta.com/media/catalog/product/9/4/9411917501TEK.jpg?fit=bounds&height=650&optimize=low&width=890) | [4139/17](https://www.nauta.com/media/catalog/product/9/4/9413917501TEK_2_2.jpg?fit=bounds&height=650&optimize=low&width=890) |
|---|---|---|
| Kast H × diepte vanaf voorzijde × dikte | 122 × 81,3 × 16 | 150 × 81 × 17 |
| Kastkop vanaf plaatkop | 28,7 | 44 |
| Kruk en bovenste cilinderhart vanaf plaatkop | 72,2 en 127,2 | 94,5 en 166,5 |
| Plaatboringen en hartafstand | Ø5,5 en 154 | Ø5,5 en 213 |
| Dagschoot hart vanaf plaatkop, hoogte × breedte × uitsteek | 52,55 en 23,7 × 12,6 × 11,5 | 75 en 24 × 12 × 11 |
| Nachtschoot hart vanaf plaatkop, hoogte × breedte × uitsteek | 108,9 en 24,2 × 10 × 20,5 | 153 en 34 × 10 × 20 |

De tekening van de 4139 vermeldt 51 mm vanaf de buitenkant van de voorplaat tot de as. De catalogus vermeldt 50 mm. In TEK is de maatlijn 51 leidend. Gebruik de PC-mal voor 50 mm daarbij niet zonder controle. Bij de 4119 is 83,3 mm een rekenproef met de matrixregel B + 2. Bevestig het werkelijke freesvoorschrift per levering. De lichaamsmaten van de schoten zijn omhullingen. De plaatgaten hebben geen afzonderlijk bemate afstand tot de kop. De tekeningen zijn ongedateerde rasterafbeeldingen zonder vrijgegeven orderrevisie.

## Openstaande vrijgave

Voor beide sloten ontbreken nog vrijgegeven schroefharten, boorvoorschriften per houtsoort en schroef, onderste cilinderhartafstand en werkelijke schootvormen met toleranties. Vereist zijn het juiste orderblad, controle aan een echt slot en de bijbehorende kom, en een proefbewerking in de werkplaats. Laat de leverancier ook bevestigen voor welk artikel en welke revisie de 77 en 81 mm gelden. De app kan deze bevestiging niet uit een bestandsnaam of maat afleiden.
