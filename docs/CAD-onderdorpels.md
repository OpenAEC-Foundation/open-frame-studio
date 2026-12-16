# CAD-controle van onderdorpels

**Status per 15 december 2026 – controle voor werkvoorbereiding. Geen vrijgave voor productie of CNC.**

Open Onderdorpels.ofs in Open Frame Studio. Kies O1, O2 of O3 en bekijk in 3D **Montage uit elkaar**. De cyaankleurige pijl volgt het buitenvlak. Bekijk op blad 2 van de PDF de doorsnede en het bovenaanzicht. Blad 3 toont de bevestiging. Gebruik werkelijke grootte bij afdrukken op A3. Het bovenaanzicht heeft een eigen schaal.

| Variant | Referentie | Netto doorsnede uit CAD, afgerond | Te controleren vóór bestelling |
|---|---|---:|---|
| [O1 Premax BU67](Onderdorpel-1-controle.dxf) | Massief, H52 | 4711,31 mm² | In 2D loopt de voet van Z−2 tot Z114. De 3D-envelop is 114 mm diep. Bevestig de buitenste 2 mm. |
| [O2 Trimax BU67](Onderdorpel-2-controle.dxf) | Drie kamers, H52 | 1536,23 mm² | Bevestig manchet, bevestigingsdiepte en afwatering per order. |
| [O3 IsoStone PS0100](Onderdorpel-3-controle.dxf) | Twee kamers, H55 | 1344,01 mm² | Controleer de derde schroef, kopzittingen, houtdichtheid en fabrieksafwatering. |

Alle maten zijn in mm. X loopt vanaf links. Z begint op het buitenvlak van het stijlhout en loopt naar binnen. H begint aan de onderzijde. De Premax volgt voor het controlebeeld de 2D-doorsnede. Houd het nulpunt bij de stijl.

## Bevestiging en waterafvoer

Bij Holonite zijn de bevestigingspunten montageassen. Kies de bevestigingsvariant afzonderlijk. Houd rekening met de compressie van het manchet. De boor- en inschroefdiepte vragen een bevestigde boormal.

Bij BUVA liggen de twee hoofdassen op Z30 en Z92. De modelmaten komen uit doorsnede SE2 van 1353 D01 en de neutaanzichten van 1363 G01. De onderwand geeft toegang tot de schroefkop via Ø18,5. De bovenwand heeft een doorgang van Ø8,5. De neut heeft een boring van Ø12. De schroefkoppen zijn op H40,572 en H34 weergegeven. Dit zijn afgelezen referenties. Het model vereenvoudigt de pakking, de uitsparing bovenin de neut, de schroef en de vervorming van de PE35-eindafdichting rond de bevestiging.

**STOP voor de derde schroef.** De neutaanzichten in 1363 G01 geven Z56. In 1353 D01 liggen de randen op Z47,75 en Z52,25 en ligt de as dus op Z50. Beide locaties zijn rood gemarkeerd. Er is geen boorcirkel voor deze schroef. Gebruik uitsluitend een vrijgegeven revisie voor het gekozen artikel.

Het buitenvlak van de CAD-doorsnede bepaalt de richting van afvoer. De gereedschapstoegang in de onderwand is geen waterafvoer. Er zijn geen extra drainageboringen toegevoegd. Controleer de fabrieksopeningen, de vrije uitloop en de aansluiting op de onderbouw met de leverancier.

## Bestanden en broncontrole

De DXF gebruikt mm op ware grootte. PROFIEL en KAMERS bewaren de lijnstukken en cirkelbogen. NEUT bevat het bovenaanzicht met Z0 op Y−150. ASSEN, BOVENWAND en ONDERZIJDE kunnen afzonderlijk worden getoond. CONTROLE bevat de waarschuwingen. De CSV vermeldt de SHA-256 van het bronbestand van de doorsnede. De numerieke precisie is geen fabricagetolerantie.

- [Holonite Premax](https://cad-bestekservice.holonite.nl/Product.aspx?pgProdId=19&grId=1&pvSubGroep=31) en [Trimax](https://cad-bestekservice.holonite.nl/Product.aspx?pgProdId=115&grId=5&pvSubGroep=110) met BU67, sponning 67 × 17, dagmaat 900 en eindneuten 67. De doorsneden en eindneuten komen uit de 2D-DXF. De 3D-DXF dient als maatcontrole. De tussenneut is een afzonderlijke patroonreferentie.
- [BUVA tekeningen- en verwerkingspakket](https://www.buva.nl/wp-content/uploads/2022/12/Tekeningen-en-verwerkingspakket-IsoStone-onderdorpel-voor-houten-kozijnen.zip) met profiel 20070049.1341 B01, blok SE4, neut 1363 G01, stijl 1313 G01 en montage 1353 D01. Controleer de geldende revisie voor de order.
- Zie [Onderdorpels](Onderdorpels.md) voor de montagevoorschriften en aanvullende voorbeelden O4 en O5.

Voor herhaling in de broncode gebruikt tools/sill_cad.py Python met ezdxf en shapely. Plaats premax.dxf, premax3.dxf, trimax.dxf, trimax3.dxf, 1341.dxf, 1353.dxf en 1363.dxf in één map. De namen met 3 staan voor de 3D-bestanden. Voer vanuit de projectmap `python tools/sill_cad.py MAP uitvoer.json` uit en vergelijk de uitvoer met ofs-core/src/sill_cad.json. Beoordeel gewijzigde tekeningen opnieuw vóór opname.
