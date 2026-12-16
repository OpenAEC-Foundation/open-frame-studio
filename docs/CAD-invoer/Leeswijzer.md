# CAD-invoer voor hefschuifbeslag

Deze bestanden demonstreren de import met een **zelfgemaakte proefmal**. De maten zijn fictief. Gebruik ze niet voor productie. De GU-beslagkeuze in het proefproject dient alleen om de koppeling te testen.

## Zelf proberen

1. Open CAD-invoer.ofs en kies P1 (schuift links) of P2 (schuift rechts). Beide bevatten de DXF-proefmal al.
2. Open **3D → Hefschuifbeslag → CAD van leverancier**. Bij een nieuw kozijn kies je eerst **Koppel aan pui** en **Opslaan bij kozijn** met een passende beslagset en profiel.
3. Kies Proefmal.step, Proefmal.dwg of Proefmal.dxf. In STEP is onderdeel 1 de bewerkte regel. Kies bij twijfel wieldiameter 24. Voor deze proef staan de assen in XYZ, is de onderzijde het bewerkingsvlak en zijn de 2D-eenheden mm.
4. Vergelijk het voorbeeld met de ordertekening. De verticale strepen geven wielassen aan, gekleurde vlakken de groeven en stippen de boringen. De symbolen zijn schematisch. Controleer ook de afzonderlijke getallen.
5. **Overnemen in pui** vervangt de ordermal. Bij deelgegevens vul je eerst de ontbrekende maten in en sla je de mal op. Controleer eventuele meldingen, bekijk het model en sla het project op. Bewaar het bronbestand samen met de order. De referentie bevat de ingekorte bestandsnaam en de eerste 16 hextekens van SHA-256.
6. Vergelijk de resultaten met P1.pdf of P2.pdf, pagina 4, en met het bijbehorende DXF-controleblad. Die bladen zijn geen invoermal.

## Controlewaarden in mm

De vleugel is 1538 breed met een doorsnede van 90 × 68. X loopt vanaf de sluitkant, Z vanaf het hart van de vleugel naar binnen. Diepte loopt vanaf de afgewerkte onderzijde, inclusief de groef. De pui spiegelt X zelf bij een andere schuifrichting. Gebruik omkeren alleen om het bronbestand te oriënteren.

| Geometrie | Verwachte waarden |
| --- | --- |
| Vier wielassen | X 125 / 265 / 1273 / 1413 |
| Twee groeven | Begin X 36 en 1152, elk 350 × 22 en 32 diep |
| Vijf boringen | X 111 / 215 / 295 / 1220 / 1440, Z 0, Ø4 en 48 diep |

## Eigen bestanden

- DWG en tekst-DXF gebruiken de modelruimte, ook blokken met uniforme schaal. Gebruik punten of cirkels voor de wielassen, cirkels voor boorgaten en gesloten contouren met vier segmenten voor rechte, gecentreerde groeven. Deze mogen uit een polylijn of losse lijnen en halve cirkelbogen bestaan. Een recht uiteinde moet op de vleugelrand liggen. Binaire DXF wordt niet ondersteund.
- Kies de eenheid en het nulpunt van de sluitkant in tekeneenheden. De hoek geeft de richting van de lengtemaat in graden. Controleer de laagfunctie per objectgroep. Bijvoorbeeld WIELASSEN, BOOR_DEPTH_48 en GROEF_DEPTH_32. Een diepte in een laagnaam volgt de tekeneenheid. Handmatige diepte is altijd in mm. Ontbrekende diepte moet je zelf invullen.
- STEP of STP vereist solids met analytische vlakken. Selecteer de regel met de juiste vleugelbreedte en -diepte, de assenvolgorde en het bewerkingsvlak. De lezer zoekt rechte groefwanden, halfronde einden en cilindrische gaten vanaf de groefbodem. Volle buitencilinders dwars op de lengterichting in de assemblage zijn mogelijke wielen. Filter op diameter en controleer alle vier asposities. Ook andere onderdelen kunnen zulke cilinders bevatten.
- Een los beslagmodel bevat meestal geen absolute montagepositie in de vleugel. Gebruik daarvoor de bijbehorende montagetekening. De import is beperkt tot de onderzijde van het schuifdeel met vier unieke wielassen, één of twee groeven en maximaal tien boringen. De bestaande Roto-controle vereist de systeemgroeven en vijf boringen Ø3,5. De proefmal past daar niet bij.
- Niet alle tekenobjecten worden herkend of meegeteld. Controleer altijd de volledigheid. Vrije freesvormen, schuine boringen, slotkast, kruk en sluitplaten worden niet uit deze import afgeleid. Een geldige maatcontrole bewijst geen leveranciersgoedkeuring. Bevestig type, revisie, passing en proefstuk vóór productievrijgave.
- Het bestand wordt lokaal verwerkt, maximaal 64 MiB per keer en maximaal 90 seconden leestijd in de achtergrondtaak.

## Gebruikte software

De DWG-conversie gebruikt [LibreDWG Web](https://github.com/mlightcad/libredwg-web) 0.9.12 (GPL-3.0). De 2D-lezer gebruikt [dxf-parser](https://github.com/gdsestimating/dxf-parser) 1.1.2 (MIT). De STEP-lezer gebruikt [replicad-opencascadejs](https://www.npmjs.com/package/replicad-opencascadejs) 1.2.1 (LGPL-2.1-only). Controleer de licentievoorwaarden bij verspreiding van de applicatie.
