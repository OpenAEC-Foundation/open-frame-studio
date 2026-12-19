# IFC-sparingen en draaiproeven in 2026.51.27

Werk op een kopie en bewaar de wijzigingen als OFS-project. De bron-IFC blijft ongewijzigd.

## 1. Maatvoorstellen

Open **Projectregie → Aansluiting** en lees het IFC-bronmodel in. Kies de gewenste voeg en open **Maatvoorstellen voor alle merken**. De tabel toont aantallen, oude en nieuwe buitenmaten en de grootste verplaatsing van een positie. Je kunt een selectie doorvoeren of eerst de voorstellen als CSV bespreken.

- Gelijke voegmaten in verschillende wandlagen leveren één maatvoorstel op. Dit zegt niets over de materiaalopbouw.
- Bij tegenstrijdige gegevens kies je de wand per positie en bewaar je de keuze. Als de doelmaten binnen één merk verschillen, splits je het afwijkende exemplaar.
- Rechthoekige vrije vakindelingen behouden de onderlinge verhoudingen van hun deelvakken. Bij spiegelen wisselen horizontale buren en hun scharnierkanten.
- De selectie wordt vóór verwerking op contourfouten gecontroleerd. De maatvoorstellen gebruiken de IFC-sparingen. Handmatige renovatiemetingen blijven apart.
- Lees na de wijziging het bronmodel opnieuw in om de nieuwe voegen te controleren.

## 2. Het hele project testen

Open **Projectregie → Draaiproeven**. Gebruik dezelfde IFC-revisie als bij Aansluiting. De bestandscontrole gebruikt de inhoud van het bestand. Lees een nieuwe revisie eerst in bij Aansluiting.

Het programma leest de gebouwvlakken één keer en sluit per proef de eigen brononderdelen uit. Een proef gebruikt 90° voor draaien en 15° voor kiepen. Een draaikiepraam wordt in de projectproef draaiend onderzocht. Voor de kiepstand gebruik je de afzonderlijke proef bij Beweging.

- De kolommen Buiten en Binnen tonen beide richtingen. Bij onbekende scharnierkant verschijnen beide scharniermogelijkheden. De filters onderscheiden een mogelijke botsing, ontbrekende draairichting en niet beoordeelde posities.
- Klik op het merk om de positie in Beweging te bekijken. Exporteer de gefilterde lijst naar CSV. De BCF bevat het kozijn en de geldige GlobalIds van de geraakte onderdelen.
- **Binnen toepassen** en **Buiten toepassen** wijzigen het hele merk na bevestiging. Het programma controleert de gekozen scharnierkant en richting op alle gekoppelde posities. Handmatig beslag en mallen vragen afzonderlijke beoordeling.
- Na een ontwerp- of positiewijziging moet je de proef herhalen. Een oud resultaat telt niet mee als actuele controle. Na gebruik van de projectproef verschijnen een verouderde proef of mogelijk contact in de gekozen richting ook bij de interne vrijgave.

## 3. De resultaten beoordelen

De gemelde hoek is de vroegst mogelijke raakstand van een rechthoekig vleugelvolume met marge tussen de bemonsterde standen. Een obstakel in de alternatieve richting betekent niet dat de gekozen richting botst. Controleer de werkelijke scharnieras, kruk, beslag, aangrenzende bewegende vleugels, draairichting en bouwkundige eisen apart. De proef levert geen formele goedkeuring op.
