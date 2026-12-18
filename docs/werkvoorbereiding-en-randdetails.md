# Werkvoorbereiding en randdetails

Open [het proefproject](../samples/werkvoorbereiding-proef.ofs) in een versie met het tabblad **Kozijnstaat → Werkvoorbereiding**. De fictieve maten, fabrieksinstellingen en leveringen zijn bedoeld om de functies uit te proberen. Gebruik ze niet als werkplaatsinstructie.

## Vier proeven

1. **Revisies.** Kies bij *Van* de eerste revisie en bij *Naar* de tweede. Merk B is 100 mm breder geworden. Controleer welke zaagstukken en glasmaten daardoor veranderen en exporteer de verschillen. Bij vergelijken met het heropende ontwerp hoort revisie 02 geen verschillen op te leveren.
2. **Deelorders.** Voor B zijn twaalf exemplaren verdeeld over bouwnummers 101 en 102. De tweede groep is gespiegeld. Eén exemplaar is als geleverd geregistreerd. De maatwijziging vraagt om een nieuwe beoordeling. Neem de actuele revisie over voor de openstaande exemplaren. De geleverde eenheid blijft bij de oorspronkelijke revisie. De leverstaat registreert aantallen en spiegelinstructies. Hij vermenigvuldigt de projectcalculatie niet en maakt geen gespiegelde productietekeningen.
3. **Fabrieksbibliotheek.** Kies D. Gebruik de proefversie als uitgangspunt, geef een nieuw versienummer en een kortere maximale brutolengte op. Koppel die versie om afwijkende zaagstukken te vinden. De fabrieksregels verwijzen naar bestaande basisprofielen. De optionele beslagtekst wordt vergeleken met de beslaglijst. De bewerkingsroute is een tekstuele instructie. De JSON-export wisselt deze regels uit tussen projecten. Eigen profielcontouren moeten in het doelproject beschikbaar zijn.
4. **Praktijkcontrole.** Kies D. De fictieve tekening vermeldt 1210 mm, het ontwerp meet 1200 mm. De afwijking bedraagt −10 mm. Controleer de open punten, voer de werkelijke referentiematen in en noteer wie welke visuele controles heeft gedaan. Exporteer de controlestaat voor het dossier. Per merk wordt de laatste controle bewaard. Een ontwerprevisie bewaart gegevens voor vergelijking en kan geen eerdere tekening herstellen.

## Sponningen en randen

In de 2D-editor kun je per zijde de muurzijde kiezen. Wijzig bij kalk- of renovatiesponning de breedte en diepte. Een kalksponning wordt gecentreerd. Een renovatiesponning laat aan de buitenkant een lip staan. **Standaard** herstelt de bestaande catalogusvorm. Bij een eigen profiel met reeds bewerkte muurzijde blijft de bestaande contour leidend.

De [linkerstijl van D](../samples/werkvoorbereiding-proef-D-links.svg) heeft een groef van 60 × 8 mm. De drager past tussen de lippen. Schuif hem over een lip en controleer hoe de inligging verandert. Klik op de doorsnede om te vergroten. De SVG is gemaakt op schaal 1 op 5 bij afdruk op 100 procent.

Bij een vast glasvak met voldoende profielgegevens toont de doorsnede de glasopbouw uit de geometrie, met afzonderlijke maten voor glassponning, omtrekspeling en glasinval. In de proef heeft de onderdorpel een sponning van 53 mm terwijl de glaspassing van het basisprofiel 51 mm gebruikt. Het detail meldt het conflict en laat het onzekere glaspakket weg. Voor draaiende delen, paneelvullingen, onvolledige profielgegevens en bijzondere contouren is een afzonderlijk productspecifiek detail nodig.

De [KVT voor kozijnaansluitingen](https://kvt-online.nl/het-eindproduct/11-kozijnaansluitingen/) en de [KVT over beglazing](https://kvt-online.nl/het-eindproduct/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/) zijn gebruikt om onderscheid te maken tussen de bouwkundige aansluiting, de glassponning en de afdichtingen. Controleer afzonderlijk de [waterdichting](https://kvt-online.nl/het-eindproduct/11-kozijnaansluitingen/11-7-dichtingen-lucht-en-water/11-7-2-waterdichting/11-7-2-2-aanbrengen-en-uitvoering-van-de-waterdichtingen) en de [hieldichting](https://kvt-online.nl/het-eindproduct/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/12-12-water-en-luchtdichting-bij-binnenbeglazing-hieldichting-zie-tekening-12-0312-05-en-12-08). De getekende dichting is schematisch. Het programma certificeert geen aansluiting.

Sla het project als .ofs op na wijzigingen. Oudere softwareversies kunnen bij opnieuw opslaan de nieuwe gegevens verliezen.
