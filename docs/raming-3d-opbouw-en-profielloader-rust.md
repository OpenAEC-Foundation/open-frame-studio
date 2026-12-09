# Raming: 3D-opbouw en profielloader van Open Frame Studio naar Rust

9 december 2026. Basis: vijf onafhankelijke doorlichtingen van de code (opbouw, bijzondere vormen,
profielketen, Rust-kant en Open BIM Suite, tests als specificatie). **Er is niets gebouwd, gemeten of
gecompileerd**: alle getallen komen uit het lezen van de code, het tellen van functies en het benoemen van
de algoritmen. Een Rust-prototype zou de grootste onzekerheden (sweep, clipping) het snelst verkleinen.

Doel: de Open BIM Suite toont een kozijn rechtstreeks uit `ofs-core` als mesh, zonder Three.js.

## Conclusie

- `ofs-core` heeft vandaag **geen 3D-opbouw**: geen triangulatie, geen extrusie, geen mesh. De 2D-payload
  (`compute_2d_geometry`) bevat voetafdrukken. De hoogste 3D-vorm in Rust is de IFC-LOD300: een
  voetafdruk-extrusie over de volle diepte. De glTF-export schrijft alleen blokken uit het raster.
- De opbouw zit in JavaScript: ca. 3.800 regels in `ui/src/components/viewer3d/*.js`,
  `ui/src/lib/frame3d.js`, `profileContour.js` en `systemProfileSolids.js`. Het grootste bestand,
  `frameGroup.js` (1303 regels), is één functie met ca. 25 geneste closures.
- Het werk is **geen "extrusies porteren"**, maar ook minder dan het lijkt: de *beslissingen* zijn al
  grotendeels Rust (glasmaat, vleugelmaat, sponning, glaslat, afdichtingen via `glazing_fit.rs`; boogcontouren,
  zaagplannen en pen-gatmaten via `curved_contour.rs`, `curved_timber*.rs`, `tenon.rs`). Wat ontbreekt is het
  *lichaam*: de diepte-opbouw, het frezen van sponningen, het vegen van doorsneden en het knippen van
  driehoeken.
- Een kozijn met alle details (vleugels, PVC/alu-systemen, gebogen vormen, pen-gat) is **vijf tot acht
  maanden werk voor één ervaren Rust-ontwikkelaar**. Een zichtbaar kozijn met verstek, getrapte omtrek en
  glas is **vier tot zeven weken**.

## Raming per niveau (persoondagen, cumulatief, incl. eigen tests en pariteitscontrole)

De som van de losse rapporten (190-321) telt veel dubbel; onderstaande getallen zijn door mij ontdubbeld
per werkpakket. Reken met de bandbreedte, niet met het midden.

| Niveau | Wat de Suite krijgt | Dagen | Werkweken* |
|---|---|---|---|
| **1. Lichaam** | Kozijn met verstek, getrapte omtrek, tussenstijlen als balken, glas, paneel; bogen via contourtessellatie. Geen profielen, sponning, vleugel | 23-39 | 5-8 |
| **2. Hout, echte profielen** | + profielextrusie met sponning, glas in de sponning, glaslatten, T-verbindingen, metselwerk. Zonder draaiende delen en PVC/alu-systemen | 50-80 | 10-16 |
| **3. Rechthoekig en getrapt, volledig** | + vleugels en deuren (hout), PVC/alu-systeemprofielen met afdichtingen, stolp | 67-107 | 13-21 |
| **4. + gebogen vormen en details** | + rond/boog/trapezium met geveegde profielen, pen-gat, ornament, beslag, doorsnede-inspectie | 100-165 | 20-33 |
| *Daarbovenop: kozijn als element in de Suite* | opslaan, selecteren, in een wandopening plaatsen (raakt bim-core en IFCX via Quint) | +4-8 | +1-2 |

*Werkweek = 5 dagen, één ontwikkelaar, zonder onderbrekingen.

Niveau 1 komt overeen met wat `add_lod300_body_representation` al uit de payload haalt, maar dan als mesh.
De Suite-aansluiting (adapter naar `shown_element`, kleuren per rol, picking) is daarin ca. 6-10 dagen.

### Profielloader apart

| Onderdeel | Dagen |
|---|---|
| Types en loader: `innerWalls`/`innerWallTypes` typeren, 81 profielen insluiten, opzoeken op id, samenvoegen met eigen profielen | 3-5 |
| Eén bron van waarheid: browserlijst en `profiles/*.json` gelijktrekken (zie hieronder) | 2-4 |
| DXF-pad: `ImportedProfile` naar `ProfileDefinition` | 1-2 |
| **Minimaal om de bibliotheek te tonen** | **6-11** |
| Contourgenerator `profileContour.js` porten (alleen nodig als niet alles in JSON wordt gebakken) | +3-5 |
| Sectie-algebra voor systeemprofielen (solids, clips, rebate-kanalen; telt ook mee in niveau 3) | +3-5 |

Het minimale pad hoeft de generator niet te porteren: 74 van de 81 profielen zijn byte-identiek aan wat de
generator zou maken, en hun `crossSection` staat al in de JSON. Dat voorkomt een tweede implementatie.

## Wat de raming bepaalt

**Duurste onderdelen** (dagen, laag-hoog): sweep van een profiel rond een gebogen contour (8-14), hout-vleugel
met lip en sponningen (7-10), `splitTimberWeb`/`dividerMesh`-clipping (4-8 per stuk), PVC/alu-systeemafdichtingen
(6-9), orkestratie van het gebogen kozijn (6-10).

**Waarom dit geen vertaalklus is:**
- *Three.js doet werk dat niet in de code staat.* `ExtrudeGeometry` draait de windingrichting zelf om,
  trianguleert de eindkappen en geeft vlakke normalen. In Rust moet dat expliciet. Een fout geeft een
  binnenstebuiten lid.
- *Epsilon-gestuurd knippen.* Er zijn geen booleans, wel handgemaakte Sutherland-Hodgman-knipbewerkingen met
  tolerances van 1e-5, 1e-6, 1e-7 en vaste drempels van 0,1-0,2 mm. Andere waarden geven scheuren of dubbele
  vlakken.
- *f32 tegenover f64.* De JS rekent tussendoor in f32; Rust in f64. Pariteit is dus metrisch (volume,
  oppervlak, bounding box per rol), nooit per driehoek.
- *Identiteit via tekststrings en Map-volgorde.* Sectie-id's met afgeronde getallen bepalen gedrag; in Rust is
  een stabiele sleutel en een geordende map nodig.
- *Bouwvolgorde is semantiek.* Leden → tussenleden → glas; beslag raycast tegen eerder gebouwde meshes.

## Pariteit: er is nog geen meetlat

- Er bestaat **geen dump van driehoeken** uit de JS. Alleen `__OFS_3D_SUMMARY__` (bounding box per mesh).
- De 56 bestaande tests zijn grotendeels **straalproeven** op echte driehoeken (ca. 170 stralen, 93 asserts met
  tolerantie 0,001 mm). Ze leggen topologie vast op ca. 0,1 mm van zaagvlakken. Dat is een goede
  specificatie, maar geen formaat dat Rust direct kan vergelijken.
- Windingrichting is functioneel getest (voorkant/achterkant). Een Rust-mesh heeft dus een
  `double_sided`-vlag per mesh nodig.
- Dekking ontbreekt voor verstek en rechte standaardpaden, melkmeisje/metselwerk, polygon-vormen en deuren
  (9,5-17,5 dagen aanvullend, zie rapport).
- **Aanbevolen eerste stap (3-5 dagen, scherpste pariteit):** JSON-in/uit-vectoren voor de ca. 28 pure functies
  (`frame3d.js`, contour- en profielhulpen), tolerantie 1e-9. Daarna een scènesamenvatting met volume en
  oppervlak per rol (3-5 dagen), en pas dan de straalproeven (4-7 dagen).
- Een volledig harnas (golden-bestanden, vergelijker, fixtures) kost 17,5-30 dagen; het zit grotendeels
  al in de bedragen hierboven.

## Gevonden onderweg: Frame Studio zelf

1. **Twee bronnen van waarheid voor profielen.** De browser gebruikt 31 profielen die hardgecodeerd in
   `ui/src/stores/profiles.js` staan; de desktopapp leest `profiles/*.json` (81 profielen). Elf sponningwaarden
   en twee Uf-waarden verschillen. Veertien profielen bestaan alleen in JS (`raam-*`, `deur-*`, `spouwlat-*`,
   `dk-*`); daardoor kan hetzelfde project op desktop en web anders in 3D verschijnen. In de draaiende app niet
   bevestigd.
2. **Het bakscript overschrijft handwerk.** `temp/bake-profile-sections.mjs` herschrijft de `crossSection` van
   elk profiel; zeven met de hand uit datasheets getekende profielen (o.a. `veka-softline82`,
   `reynaers-cs77-standard`) zouden daarbij verloren gaan.
3. **Latent: `SponningInfo.position` is leeg** voor profielen zonder `position`; `tenon.rs` test op
   `position.contains("buiten")`. Gevolg voor buitensponning-profielen niet gecontroleerd.
4. `ProfileDefinition` eist `cross_section`, `uf_value` en `applicable_as` zonder default; een profiel met een
   onbekende waarde laadt niet.

## Aansluiting op de Suite (uit de lezing van de Suite-code)

- **Route A (aanbevolen): ruwe mesh.** `ofs-core` levert driehoeken met rol en eigenaar-gegevens; de Suite
  voedt zijn bestaande weergave-, selectie- en kleurpijplijn (`shown_element` in `modeller.rs`). De Suite
  heeft `earcutr 0.5` al; `ofs-core` krijgt die als enige nieuwe afhankelijkheid.
- **Route B (niet als start): `Solid`.** `Solid::check` weigert open driehoekssoep (alle geknipte sweeps) en
  `Profile::new` weigert zelfdoorsnijdende ringen. Alleen rechte leden en convexe stroken passen; 4-7 dagen,
  optioneel.
- Het bestaande Suite-`Frame` (generieke leden en glas) blijft voor andere systemen; een kozijn uit `ofs-core`
  is een eigen elementsoort. Dat is een ontwerpbesluit, geen codeprobleem.
- `Mesh::of` laat een niet-trianguleerbaar onderdeel stil weg; de mesh-API van `ofs-core` moet fouten per
  onderdeel teruggeven.
- Wijzigingen in `bim-core` lopen volgens `work-split.md` via Quint; hoe de Suite een kozijn bewaart is niet
  onderzocht (dat is de onzekerste post, 4-8 dagen).

## Goedkopere alternatieven

| Alternatief | Kosten | Wat je opgeeft |
|---|---|---|
| Alleen niveau 1 | 23-39 dagen | Profielen, sponning, vleugels |
| Vereenvoudigd niveau 2: leden met verstek, vleugel en glas als blokken, glaslat als ring | 15-22 dagen | Pariteit met de huidige viewer; sponningen, afdichtingen |
| Bestaande Svelte-viewer in een webvenster in de Suite | dagen, niet onderzocht | Selectie, oplichten en kleur per status in het 3D-venster van de Suite. De Suite heeft zo'n webvenster al als proef voor Open Planner Studio (Windows, WebView2) |

## Aannames en onzekerheden

- Geen metingen, geen prototype. De hoge kant van sweep, `splitTimberWeb` en `dividerMesh` is vooral debuggen
  van randgevallen, niet typen.
- Of de Suite de lip-/sponningfrezing en systeemafdichtingen werkelijk als mesh wil tonen, of alleen kozijnleden
  en glas, scheelt ca. 30 dagen.
- Pariteitsdoel is niet vastgelegd; voorgesteld is metrisch (volume, bounding box, oppervlak per rol, stralen op
  1e-3 mm). Vertex-gelijk is niet haalbaar.
- Het assenstelsel en de windingconventie van de Suite-renderer (Z omhoog, mm tegenover meter) zijn niet
  geverifieerd; ingerekend als één aparte transformatie.
- Gebogen 3D: ellips en driehoek hebben in de huidige JS geen eigen opbouw (alleen rond en boog). Een port
  neemt ze dus niet over maar bouwt ze nieuw.
- De werkmap heeft ongecommitte wijzigingen in o.a. `frameGroup.js`, `geometry.rs` en `kozijn.rs`: de opbouw
  beweegt onder de port door. Leg een referentiecommit vast voordat goldens worden gemaakt.
- Licentie niet meegerekend: `ofs-core` (AGPL-3.0 in `Cargo.toml`, CC BY-SA 4.0 in `LICENSE`) in de Suite
  (LGPL-3.0-or-later) trekt het geheel naar AGPL. Dat is een besluit, geen werk.
- Stolp: de rechthoekige code kent geen term "stolp", maar behandelt een dubbele deur via twee passingen
  (`fits.length === 2`, `meetingSide`). Niet in de browser geverifieerd.

## Aanbevolen volgorde

1. Besluiten: licentie, assen/eenheden, pariteitsdoel, niveau (1, 2 of 3), en welke bibliotheek de referentie is.
2. Profielen eerst gelijktrekken (2-4 dagen); dat verbetert Frame Studio zelf al en is voorwaarde voor elke port.
3. Pure-functievectoren uit de JS (3-5 dagen): de meetlat.
4. Niveau 1 met Suite-adapter; laten zien en beslissen of niveau 2 nodig is.
5. Een Rust-prototype van `sweepRing` (2 dagen) voordat niveau 4 wordt toegezegd; dat is het grootste risico.
