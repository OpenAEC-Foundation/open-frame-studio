# Onderdorpels voor houten kozijnen

**Lees eerst de [CAD-controle en vrijgavepunten](CAD-onderdorpels.md).** De Premax-voet en de BUVA-neutschroef hebben tegenstrijdige bronmaten.

Open [Onderdorpels.ofs](Onderdorpels.ofs) met de bijgewerkte Open Frame Studio. Ga naar **Kozijnstaat → Werkvoorbereiding → Praktijkcontrole** en kies bij de onderzijde de leverancier. Voor Holonite is er een tweede keuzelijst voor de stijlbevestiging. Onder **3D** opent **Montage uit elkaar** de aansluiting bij de linker stijl. Draai naar de binnenzijde om de ondersteuning te zien.

| Merk | Uitvoering | Tekening | Montagebeeld | Posities |
|---|---|---|---|---|
| O1 | Holonite Premax BU67 met MaxFix | [A3](Onderdorpel-1.pdf) | [3D](Onderdorpel-1-3D.png) | [CSV](Onderdorpel-1.csv) |
| O2 | Holonite Trimax BU67 met lamellenpluggen | [A3](Onderdorpel-2.pdf) | [3D](Onderdorpel-2-3D.png) | [CSV](Onderdorpel-2.csv) |
| O3 | BUVA IsoStone PS0100 met QuickConnect | [A3](Onderdorpel-3.pdf) | [3D](Onderdorpel-3-3D.png) | [CSV](Onderdorpel-3.csv) |
| O4 | DTS BI51 standaard | [A3](Onderdorpel-4.pdf) | [3D](Onderdorpel-4-3D.png) | [CSV](Onderdorpel-4.csv) |
| O5 | DTS BI57 met loodsponning | [A3](Onderdorpel-5.pdf) | [3D](Onderdorpel-5-3D.png) | [CSV](Onderdorpel-5.csv) |

Elke PDF bevat het aanzicht, een montageplan en een doorsnede langs de bevestigingsassen. Print op A3 op 100% en controleer de maat 114. Neuten en details hebben een eigen schaal. De bevestigingsassen zijn in de breedte geprojecteerd op één doorsnede. Gebruik voor het aftekenen altijd het bovenaanzicht en de tabel, vooral bij de versprongen assen van Holonite.

X loopt vanaf de linker kop, Z vanaf het buitenvlak en H vanaf de onderzijde. Alle maten zijn in mm. De CSV gebruikt puntkomma's en decimale komma's. De posities worden berekend met de volledige modelprecisie. Het aantal decimalen geeft geen fabricagetolerantie aan.

## Holonite

De twee BU67-profielen hebben een nominale stijldiepte van 114 en zijn 52 hoog met een sponning van 67 × 17. Premax heeft een massieve doorsnede met een voet van 116 in de 2D-DXF. Trimax heeft drie kamers. Het water loopt over het buitenvlak van H35 naar H32. De blauwe pijl volgt dit afschot. De software voegt geen onbevestigde afvoergaten toe. De maximale gemodelleerde lengtes voor variabele neuten zijn 2960 en 6000. Zie het [productassortiment 2025, bladen 10 en 27](https://www.holonite.nl/wp-content/uploads/2025/10/Productassortiment-kozijnindustrie-2025.pdf).

Het linker eindpatroon PBU33.5 plaatst het buitenste bevestigingspunt op X25 en Z28,5 en het binnenste op X33,5 en Z85,5. Rechts wordt het patroon gespiegeld. Bij de tussenneut PBUTN staan de assen in het midden. Het plan toont de hoofduitsparingen. De optionele wanduitsparing is niet ingetekend. Zie [Premax boorpatronen](https://www.holonite.nl/wp-content/uploads/2014/10/Boorpatronen-Premax.pdf) en [Trimax boorpatronen](https://www.holonite.nl/wp-content/uploads/2020/06/Boorpatroon-Trimax.pdf).

Voor MaxFix geeft de software bevestigingsassen zonder houtboring. Bij de lamellenplug is de voorboormaat 14 en bij Plug 140 is die 8. De blauwe beugelposities in 3D staan onder de stijlen met tussensteunen tot maximaal 400 h.o.h. De zaaglijst rekent nominaal met H82 plus een gecomprimeerd manchet van 2. Bevestig deze aftrekmaat met de ordertekening en houd rekening met de compressietolerantie van 1. Zie de verwerkingsvoorschriften van [Premax](https://www.holonite.nl/wp-content/uploads/2026/03/Verwerkingsvoorschrift-Premax-2026.pdf) en [Trimax](https://www.holonite.nl/wp-content/uploads/2026/03/Verwerkingsvoorschrift-Trimax-2026.pdf).

## BUVA IsoStone

PS0100 heeft een binnensponning van 51 × 17, hoogte 55 en een aftrekmaat van 90 inclusief Q-seal. Voor de stijlen van 67 is de gecentreerde variant 50.04.320/321 gekozen. Z is 30 en 92. Het model toont de QuickConnect 14-6, de schotelkopschroef 6 × 100, de eindafdichtingen en stopdoppen bij tussenstijlen. De houtboring van 70 hoort bij deze toepassing. De algemene minimale boordiepte van 60 is hier niet toegepast. Controleer de houtdichtheid. Boven 750 kg/m³ geldt 14,5 in plaats van 14. De software leest geen gemeten houtdichtheid in.

De spouwlat heeft eigen bevestigingspunten op circa 50 uit de uiteinden met een onderlinge afstand van maximaal 550. De constructieve verankering moet per bouwkundige aansluiting worden bepaald. Houd voor en onder de dorpel ruimte vrij voor afvoer en beluchting. De pijl toont het afschot. Fabrieksopeningen zijn orderafhankelijk. Zie [BUVA technische documentatie voor hout, bladen 7, 8, 35, 38, 40 en 42–43](https://www.buva.nl/wp-content/uploads/2022/11/Technische-documentatie-IsoStone-onderdorpel-houten-kozijnen.pdf) en [BUVA attest 20878/24](https://www.buva.nl/wp-content/uploads/2023/11/SKH-KOMO-attest-IsoStone-onderdorpels-2025.pdf).

## DTS

BI51 en BI57 hebben in het model schuine open kanalen van 10 mm onder 20 graden. Vanaf de buitenste rand van de goot op H45 loopt de as naar H22,1 of H24,3 op het buitenvlak. Voor maatwerk wordt 30 uit de sponningkant aangehouden, vervolgens maximaal 300 h.o.h. Ankers hebben een eigen verdeling op 100 uit de dagkant, met maximaal 300 h.o.h. De afvoer naar onderen voor een balkon of galerij is een andere uitvoering en is niet gekozen. Voor KVT BU67 toont de software het afschot en de bevestigingsassen. De specifieke afvoerboringen en verzinkingen vragen een ordertekening.

Controleer de actuele uitvoeringsvariant aan de hand van [BI51](https://www.onderdorpels.nl/wp-content/uploads/2023/10/DTS-BI51-neutoverzicht-2023.pdf), [BI57](https://www.onderdorpels.nl/wp-content/uploads/2023/10/DTS-BI57-neutoverzicht-2023.pdf), [KVT BU67](https://www.onderdorpels.nl/wp-content/uploads/2021/06/DTS-KVT-neutoverzicht-20222.pdf) en het [montagevoorschrift](https://www.onderdorpels.nl/wp-content/uploads/2015/08/K_verwerking-montage_1.021.pdf). Het gatenplan en de boortrappen zijn historische referenties uit [attest 20676/13, bijlagen 2 tot en met 4](https://www.onderdorpels.nl/wp-content/uploads/2015/08/KOMO-DTS-attest.pdf). Dit is geen actuele certificeringsverklaring.

## Grenzen van de geometrie

Gebruik rechte houten kozijnen met standaardhoeken, buitenstijlen 67 × 114 en een vrije onderzijde. De onderste vakmaat, de aansluiting op de stijl en de zaaglijst worden per gekozen profiel berekend. Een melding bij een ongeldige combinatie betekent dat het basisprofiel nog in beeld staat. Controleer gemengde sponningen, zijlichten, glasoplegging, deurspeling en peil afzonderlijk.

De kamers en profielbogen van Trimax en PS0100 volgen de CAD-doorsnede. Manchetvormen, schroefkoppen, plugcontouren, de dikte van de BUVA-pakking, eindafdichtingen, beugels en de inbouwdiepte van bevestigingen zijn deels schematisch. De gekleurde onderdelen in de montageweergave zijn voor inspectie uit elkaar geplaatst. Gebruik de PDF en CSV als controlebladen. Voor productie zijn de actuele artikeltekening, boormal en de gekozen onderconstructie nodig. De software geeft deze onderdelen niet vrij voor CNC.
