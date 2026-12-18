**Archief van de eerdere controle van Wagenmallen.ofs. Voor Werkplaats.ofs is de GU-tussenruimte aangepast naar 28 mm. Zie Leeswijzer.md.**

# Hefschuifpuien — controle van de productiegeometrie

16 december 2026 · Open Frame Studio · Wagenmallen.ofs

**Alle zes puien blijven geblokkeerd voor productievrijgave in dit onderzoek.** De waarschuwingen op de tekeningen zijn een controle voor de werkvoorbereider. Ze vormen geen machinebeveiliging. De studie gebruikt rechthoekige proefprofielen. Er is geen originele digitale ordermal geïmporteerd.

## Resultaat

Maatcontrole.csv bevat 94 regels. 78 maatvergelijkingen komen overeen, vier GU-vergelijkingen wijken af, vier posities hebben alleen een proefmaat, twee regels tonen een bronconflict en op zes puien ontbreekt de wagenmal. Dezelfde maat telt afzonderlijk voor links en rechts en soms zowel als invoer als in 3D. Dit is geen goedkeuringspercentage.

### P1 en P2 · GU-934 hout

[Schachermayer, blad 1 en 2](https://webshop.schachermayer.com/cdn/medias/docus/83/schm_5_GU-934_HS_Uebersicht_Beschlagsteile_Fuehrung_P1786_P1850.pdf) geeft 68 mm vleugeldikte en 28 mm tussenruimte voor P1786 en P1850. [FERCO, uitgave 01.2014](https://ferco.ca/wp-content/uploads/2021/02/05.1_LiftSlide-Timber-Hardware_v2013.pdf) bevestigt de 28 mm op blad 05.1.7 en in doorsnede 05.1.20. De rekengeometrie geeft 136 − 34 − 68 = 34 mm. Dat is 6 mm meer. De proefpuien hebben geen bevestigd railprofiel. Leg de sporen vast ten opzichte van de definitieve dorpel en bovengeleiding.

Voor 6-30021-24 geeft FERCO op blad 05.1.7 een greephoogte van 1010 mm. De modelmaat is 980 mm vanaf de onderzijde van de dekrail plus 25 mm proefafstand, dus 1005 mm. Bevestig het nulpunt en de uitvoering voor aanpassing. De software toont beide afwijkingen in de beslagstudie en op blad 4. De kastdiepte van 60 mm blijft proefinvoer.

[AMEX-Bączek, GU-tekening 0-48971-FF-0-0, blad 5](https://amex-baczek.pl/images/system/docs/okucia/v-motion-82-gretsch-unitas-01.pdf) vermeldt 6-39690-01 voor GU-934. Het hoofdblad betreft VEKA VEKAMOTION 82 met GU-937. Gebruik het boorbeeld en afstandstuk van die combinatie niet voor deze houten proefpuien. De documenten 0-48511-FJ, 0-48512-FJ en 0-48567-FJ en een bemate wagenmal blijven nodig.

### P3 en P4 · SIEGENIA HS 300, 92/30

[DBT, HSde1053](https://dbt.hr/pdf/siegenia-aubi-podizno-klizna-drvo.pdf) toont op gedrukt blad 17 het greeppatroon en de kastdoorsnede. De maten stemmen overeen met [KH0130-01, afb. 25–26 en blad 34](https://www.siegenia.com/api/service/file/194876_de?locale=de). Onder meer greepas 45,5 mm, breedte 22 mm, kastdiepte 62 mm, recht freestraject −70 tot +30 mm en hartafstand 80 mm voor de twee Ø12-boringen. DBT behandelt hout van 56, 66 en 68 mm. De oudere mal PABB0040 vervangt de 92 mm selectie PABB0170 met PALB0070 niet. De sluitpenmal 155066 en freesmal 141373 zijn teruggevonden als artikelverwijzing.

De aandrijving geeft bij FH 2180 mm twee uitkomsten, 2065 en 2060 mm. KH0130-01 bladen 6 en 23 verschillen. Bevestig de afkortmaat en vraag H48.HS_HZS103DE met wagenmontagepunten op.

### P5 en P6 · Roto Patio Lift PVC

[Formatic, IMO 324 DE v1](https://formatic.rs/wp-content/uploads/Okov-za-prozore-i-vrata-Roto-Patio-Lift-_-PVC-IMO_324_v1_DE-03-2021.pdf) is de basis voor set 840245 met adapter, s20a1287-900. [Formatic, EN v2](https://formatic.rs/wp-content/uploads/Roto-Patio-Lift_PVC-IMO_324_v2_EN-10-2021.pdf) en [A2 Aksesuar](https://a2aksesuar.com/wp-content/uploads/2024/11/Roto-Patio-Lift_PVC_EN.pdf) leveren exact dezelfde tweede versie. Dit is één bron. Bladen 81–83 bevestigen voor doornmaat 37,5 zonder boorbeveiliging de kast van 22 × 232 mm, hart −2 mm, diepte 32 − 7,5 = 24,5 mm vanaf de oplegging en de gekozen kom van 30 × 96 × 14 mm. De gemodelleerde profielgroef van 20 mm brengt het bereik in de proefstijl op 44,5 mm.

**Meng de wagensets niet.** EN v2 behandelt op bladen 39, 78, 84 en 90 sets 899520/899522, een andere groef, andere voorboringen en een andere stangformule. De modelselectie blijft 840245. De freesdiepte 36 mm is een proefmaat. De uit de afbeelding gemeten wielassen blijven controlepunten. Een profielbeoordeling met versterking, eigen wagenmal en orderrevisie ontbreekt.

## Herhaalbaarheid en beperkingen

- Open Wagenmallen.ofs en vergelijk de 3D-weergave met blad 3 en 4 van P1–P6 en de DXF-controlebladen. Deze zijn geen boormallen op schaal.
- Na het bouwen van de WASM-module voert `node tools/hs_supplier_check.mjs` vanuit de repository de controle uit. Dit schrijft de CSV en zes DXF-bestanden opnieuw. Het script vergelijkt de opgeslagen referentiematen met de productiegegevens en gebruikt snijstralen in het 3D-model voor kastdiepte, komdiepte en de randen van de greepboringen. Het detecteert veranderingen in de bekende afwijkingen. Het leest de PDF's niet automatisch uit.
- Bronnen.csv bevat de koppelingen en SHA-256-waarden. De tien PDF's bevatten geen ingesloten bestanden. [Exalco Albio 235](https://exalco.ro/descarcari/?doc_search=&doc_cat=albio-235&doc_tag=autocad) bood dertien DWG-links die naar aanmelding leidden. [De productpagina](https://exalco.ro/sisteme/albio-235/) noemt GU-937/957 in aluminium. Die bestanden zijn niet toegepast.
- Bevestig per order het profiel, de revisie, het datumvlak, het gereedschap en de boorcoördinaten. Toets daarna een proefstuk. Geen vrijgave van wagenboringen, afkortingen of CNC-uitvoer op grond van dit pakket.
