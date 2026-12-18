# Open Frame Studio · werkplaatsproeven

Dit pakket bevat proefprojecten en controlebestanden voor de aangepaste versie van Open Frame Studio. Geen van de zes puien heeft productievrijgave. De profielen, prijzen, invoergewichten en projecteisen zijn voorbeelden. Gebruik de bestanden niet als machineprogramma of boormal.

## Probeer de software

1. Open **Werkplaats.ofs**. Ga naar **Kozijnstaat → Werkvoorbereiding → Onderdeelbladen**. Selecteer een kozijn en daarna een onderdeel. Het aantal exemplaren op dit scherm is een rekenkeuze. De deelorders blijven ongewijzigd.
2. Selecteer P1 en vergelijk het bestand **Montage.dxf** met de opgeslagen bron. De naam en SHA-256 zijn in de versie opgenomen. Een overeenkomende controlesom bevestigt de bestandsinhoud, geen goedkeuring door de leverancier.
3. Onder **Fabrieksbibliotheek** kun je een versie als uitgangspunt kiezen. Vul een nieuw versienummer in en stel handelslengte, zaagsnede, tarieven en ontwerpgrenzen in. Neem desgewenst de actuele gekoppelde ordermal op. De koppeling van de versie en de toepassing op de pui zijn afzonderlijke handelingen. Bevestig het toepassen per kozijn. De plaats van het schuivende deel blijft behouden. Sla daarna het project op.
4. Kies in **3D** de optie **Onderdelen uiteen** voor de schuivende vleugel en **Hele pui** om terug te keren. In **Hefschuifbeslag** kan bij GU zonder gekoppelde dorpel een tussenruimte worden ingesteld. Een lege invoer gebruikt de automatische spoorverdeling.
5. Open **Atelier.ofs** voor zes historische ontwerpen. Bij een houten kozijn met een vrije veelhoek vind je de nieuwe boogvormen, een schuifregelaar voor de booghoogte en **Vrij tekenen of foto overtrekken**. Markeer de rand in volgorde, verplaats de punten en kies per punt een scherpe of vloeiende overgang. De invoer wordt op de ingestelde buitenmaat gepast. Geen perspectiefcorrectie of automatische beeldherkenning. De foto blijft lokaal. Het project bewaart de resulterende contour als maximaal 100 punten.

## Voorbeelden en controles

| Merken | Proefopstelling | Aandachtspunt |
|---|---|---|
| P1 en P2 | GU-934 hout, 68 mm, tussenruimte 28 mm | Synthetische wagenmal en kast. Greephoogte 1005 mm tegenover 1010 mm in de FERCO-referentie. |
| P3 en P4 | SIEGENIA HS 300, 92/30 | Twee verschillende afkortmaten in de bron. Geen digitale wagenmal. |
| P5 en P6 | Roto Patio Lift PVC 840245 | Verstek 45°. Netto is de maat tussen korte punten. De lange zijde in STEP is de gemonteerde buitenmaat. Bruto omvat de toeslag. Controleer doorsnede, diepte en versterking. Geen digitale wagenmal. |

Oneven merken schuiven links, even merken rechts. De 28 mm is specifiek ingesteld voor deze GU-proef. Bestaande orders zijn niet aangepast. De GU-proefmal is de eigen testtekening uit CAD-montage. Bronverwijzingen en toepassingsgrenzen staan in Profielcontrole.md en Bronnen.csv.

De raming bij P1/P2 gebruikt één meterprijs voor profielmateriaal en minuten per zaagstuk. Het voorbeeld voor één pui komt op €306,00 aan handelslengtes plus €64,80 arbeid. Het plan sorteert per materiaal en profiel op aflopende lengte en telt een zaagsnede tussen twee stukken. Controleer de profielidentiteit, inklemming, kopverliezen en toeslagen. Afwijkende buitencontouren zijn uitgesloten van dit rechte zaagplan. Glas, beslag, montage en btw zijn niet inbegrepen.

Bij P1 wordt de massa van de bewegende vleugel indicatief berekend uit de bestelde glasoppervlakte, 25 kg/m² en 44 kg voor overige delen. De Uw-berekening voor één gekoppeld hefschuifvak gebruikt de zichtbare openingen van beide delen. De uitgangswaarden voor Uf, Ug en de glasrand blijven indicatief. De ontwerpgrenzen zijn gebruikersinvoer. Ontbrekende ventilatie is gemarkeerd. Er is geen wettelijke daglicht-, Bbl- of KVT-toets uitgevoerd.

## Export

- **Onderdeelbladen.pdf** telt 72 A3-bladen. Per merk staan er twaalf in volgorde van de zaaglijst. Vier per merk beschrijven de bewegende vleugel inclusief gemodelleerde bewerkingen. Overige onderdelen hebben een zaagblad. De QR-code identificeert de kozijn-ID, de stukcode, de eventuele revisie en de bibliotheekversie. Bij een werkstand zonder revisie is dat veld leeg. Afdruk op 100%, controleer de maatlabels.
- De werkplaats-PDF's P1 t/m P6 geven de samenstelling en het beslag weer. De SVG-bladen en JSON per merk komen uit de nieuwe werkvoorbereiding. De maatvoering van doorlopende groeven kan buiten een afzonderlijk stuk beginnen of eindigen. De geometrie wordt op de onderdeelgrenzen afgesneden.
- De 24 STEP-bestanden hebben per onderdeel hun eigen oorsprong linksonder aan de buitenzijde in buitenaanzicht. X loopt naar rechts, Y omhoog en Z naar binnen. De posities in de JSON zijn in millimeters. De onderdelen zijn rechthoekige proefdoorsneden, inclusief gemodelleerde uitsparingen en waar van toepassing verstek. Geen vrijgegeven profielkamers, fijne randdetails of materiaalvervorming.
- **Puien.ifc** is een coördinatiemodel op LOD200. De eigenschappenset OFS_Hefschuif bevat onder meer stukcode, schuifrichting, greephoogte en controlepunten. De freesgeometrie staat in de STEP-bestanden.
- De bewerkings-JSON bevat geen gereedschapspaden, machineparameters of CNC-vrijgave. Controleer de ordertekening, detailmaten en een fysiek proefstuk.
