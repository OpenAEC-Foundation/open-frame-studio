# CAD-onderlegger "Basis afkijktekening" — notes for the data model and section/detail editor

Source: `Basis afkijktekening.dxf` (195 MB, DXF AC1032, converted from DWG with ODA). Read-only; analysed with a streaming parser, nothing uploaded.
Scope: only this drawing. It is a kozijnenmaker's crib sheet of standard sections and project details for timber frames (houten kozijnen), plus a printed library of rebate figures.

Evidence tags used below:

- **SAW** = looked at a rendered PNG of the geometry.
- **MEASURED** = taken from coordinates (hatch boundaries, polylines, line chains) or from the measured value stored in a DIMENSION entity.
- **READ** = taken from a text label or block attribute in the drawing.

Working files (scripts, intermediate JSON, renders) are in the session scratchpad folder `onderlegger\work` (`scripts\`, `data\`, `render\`). That folder is temporary.

---

## 0. Main findings in short

1. The drawing is not one sheet but a 63 m x 30 m model space with four labelled zones: **Vlakvullingen** (294 standard sheets with title block), **Details** (about 45 project detail sheets), **Div** (a few sheets and loose parts) and **Sponningen** (a printed catalogue "Overzicht Sponningsfiguren" with 1871 rebate figures plus a row of 34 master figures).
2. The **Sponningen** zone is the most valuable part for a data model. Every figure is one *side* of a member cross-section: a closed outline, straight on one side (the cut through the timber) and profiled on the other. A frame member is evidently composed of two such figures (dagzijde + muurzijde) with a free thickness in between; this matches the labels ". . .X114" on the standard sheets (thickness left open, depth fixed).
3. The standard sheets are built from those figures: the measured bovendorpel/stijl/onderdorpel on sheet C-101 match library figures 901a/901b/901c edge for edge (with one small difference in the waterhol), and a renovation detail matches a "..32 renovatiesponning Z" on the wall side with a "BI 17x51" on the daylight side.
4. About 60% of the figures need more than rectangles: slopes (afschot 10 degrees on onderdorpels, 3 degrees on door stiles, 30/45 degree chamfers) and arcs (R1, R2, R3 corners everywhere, R7/R7.5 noses, duiveljager and kraal profiles). Pure axis-parallel stepped forms are the largest single class but not the majority.
5. **Spouwlatten are almost absent as a labelled new-build item.** The word occurs 11 times, 6 of them "Bestaande spouwlat" in renovation details. What the drawing does show at the wall: a stelkozijn 39x83 (on aluminium sheets), timber 44x110 behind the frame with DPC-folie 150 mm, multiplex strips 18x79 against an existing spouwlat, compriband, PUR, lood, aluminium waterslag/lekdorpel, raamdorpelsteen. See section 4.

---

## 1. Inventory

### 1.1 File, units, scale

| Item | Value | Evidence |
|---|---|---|
| DXF version | AC1032 (2018), 24.47 M lines | READ header |
| `$INSUNITS` | 1 (inches) | READ header. **Wrong for the content**: all geometry is in millimetres (a 67 mm member measures 67 units, dimension values 67, 114, 17 etc.) MEASURED |
| `$MEASUREMENT` | 0 (imperial) | READ header, also not meaningful |
| `$DIMSCALE` | 2 | READ; sheets are labelled "1:2" / "1 : 2" in the title block, some project sheets "1 : 20" |
| Geometry scale | 1 unit = 1 mm, drawn 1:1 | MEASURED |
| Extents | x -31484 .. 31473, y -15055 .. 15420 | READ `$EXTMIN/$EXTMAX`, confirmed |
| Layouts / paper space | none used (0 paper-space entities) | MEASURED |
| Last saved by | the user's own account; created 2017, updated 2026 | READ header |

### 1.2 Counts

| Entity | Model space | Inside blocks |
|---|---|---|
| LINE | 163 362 | 214 000 (of which 45 450 in dimension blocks) |
| LWPOLYLINE | 16 419 | 1 867 |
| ARC | 8 445 | 21 594 |
| CIRCLE | 371 | 467 |
| ELLIPSE | 0 | 11 034 |
| HATCH | 3 904 | 6 807 |
| DIMENSION | 19 686 | 9 188 |
| TEXT / MTEXT | 4 028 / 2 586 | 1 272 / 5 322 (+28 874 dimension texts) |
| INSERT | 1 031 | 1 509 (+57 186 arrowheads in dimension blocks) |
| ATTRIB | 3 037 | 865 |

After expanding all inserts: about 715 000 primitives, 27 843 dimensions, 25 349 texts (excluding dimension texts), 11 804 hatches.

Dimensions per zone (MEASURED): zone 4 Sponningen 14 600, zone 2 Details 9 553, zone 1 Vlakvullingen 3 177, zone 3 Div 425.

### 1.3 Organisation of model space

Four columns, each with a 583 mm high heading on layer `Tekst - DW` at y = 14683 (READ):

| Zone | Heading | x range | Content |
|---|---|---|---|
| 1 | "Vlakvullingen" (x = -31098) | -31500 .. -15800 | 294 sheets with block `Tekenhoofd`, on a 390 x 563.5 mm raster. Row headings "Vlakvulling 01-001 tm 01-004" etc. |
| 2 | "Details" (x = -15359) | -15800 .. 0 | About 45 project sheets ("Detailblad", "Werkplaats tekening", "Kozijnblad", "Aansluitdetails"), mostly 1800 x 1350 units, pasted in as clipboard blocks `A$C...` |
| 3 | "Div" (x = 380) | 0 .. 15700 | Copy of the schuifpui detail sheets, a glass code list (GL-01 .. GL-06), loose parts |
| 4 | "Sponningen" (x = 16119) | 15700 .. 31500 | Printed table "Overzicht Sponningsfiguren" (footer "11-01-2017, 13:04"), three tables with 884 + 895 + 92 cells of 184 x 180 mm, plus a row of 34 master figures at y = 13000 |

Zone 1 in more detail (READ from title block attributes; full list in Bijlage A):

| Series | Count | Subject | Drawn by / date in title block |
|---|---|---|---|
| C-001 .. C-065 | 38 | Glasvak (vast glas): "Buitenbeglazing 17x67", "Binnenbeglazing 17x57", "Bi-begl. 21x57", "Bu-begl. 17X67 neuslat", "Vlakke dagkanten", "Binnenkozijnen 25x48" | first draughtsman, sheet scale "1:2" |
| C-101 .. C-163 | 28 | Ramen: "Buitendr raam", "Bi-dr.-/val- raam", "Draaikiep-/ valraam", "GU Contoura stolpraam", "BU raam Dubbel kader", "Draaikiep- brwd opgewaardeerd" | same |
| 201 .. C-257 | 22 | Panelen: "Colorbel op grondhout", "Multiplex Trespa", "Multiplex Emalite", "Rabatdelen", "Sandwichpaneel 21x57", "Mult. - Garant.", "Mult. - Eternit" | same |
| C-303 .. C-370 | 29 | Deuren and binnenkozijnen: "Buitendraaiende deur", "Binnendraaiende deuren", "Binnendr deur Premax", "Bu-dr. deuren - Holonite", "Bu-dr. deuren - DTS", "Binnenkozijn 17x48 / 25x48 / 15x25 opdek" | same |
| C-420, C-501 | 2 | "Parallelschuif-vouwbeslag", "Schuifraamdetail" | same |
| 01-xxx .. 20-xxx | 167 | A newer, systematic rework of the same subjects (project attribute "Standaard binnendetails", but the content is exterior glazing, ramen and stolpdetails). 01 = buitenbeglazing with neuslat; 02-08 = binnenbeglazing with Luvema G5 beglazingsprofiel; 09-10 = glaslatten; 11, 13, 18 = buitendraaiende ramen "Kader SPV 15 (F)" in 56x78 / 67x78 / 67x90; 12, 16 = dubbel kader; 14, 15, 17 = draaikiep with Luvema N2 / V3 / B3 aanslagprofiel; 19, 20 = "STOLPDETAIL" | second draughtsman, 2016-2017 |
| 39-, 41-, 44-, 50-, 51-, 52- | 8 | Loose sheets, mostly empty title blocks; 41-001 / 44-001 show a stijl with "Manchet" | third draughtsman |

Each standard sheet has the same layout (SAW on C-001, C-101, C-103, C-310): three sections labelled **BOVENDORPEL**, **ONDERDORPEL**, **STIJL**, each cut off by a green break line, with the member size written inside the member (". . .X114", "56X78", "15X17").

### 1.4 Layers and what they mean

Inferred from use (SAW/MEASURED), not from any legend in the file.

| Layer | Colour / linetype | Use |
|---|---|---|
| `KOZIJN` | 7, continuous | Main layer: outlines of frame members, sashes, glaslatten; most hatches |
| `DRAAIBU` | 6, continuous | "Draaiend buiten": the moving part and its hatches (sash, door leaf) on many sheets; also labels |
| `DRAAIBI` | 6, dashed | "Draaiend binnen": hidden or alternative position of moving parts |
| `ARCERING` | 1 | Hatches (all materials) and their boundaries |
| `MAATLIJN`, `MAATLTXT`, `MAAT`, `Maatlijn - DW`, `Maatlijn - AvE`, `MX_Maatlijnen` | 1, 2, 10 | Dimensions, break lines, dimension texts |
| `KOZOMSCH` | 2 | "Kozijnomschrijving": notes, material lists, status stamps ("Definitief", "Ter Controle") |
| `VULHOUTD` | 3, dashed | "Vulhout": hidden lines, filler timber, adjoining construction |
| `VERJONGD` | 5, dashed | Reduced ("verjongd") part of an existing member in renovation |
| `KADER` | 7 | Sheet frames and title block attributes (3037 ATTRIB) |
| `FOLIE` | 8, dashed | Foil / DPC lines |
| `LOOD` | 8, dashed | Lead flashing |
| `PUR`, `PUR-schuim` | 210 | PUR foam fill (hatch ANSI37 on its own layer) |
| `MOUSSE` | 252 | Foam band |
| `SPOUWLAT` | 3 | Exists, but holds **1 line** in the whole drawing |
| `Arcering BESTAAND`, `Bestaande kozijnen`, `-Bestaand`, `Demolished_...` | 6, 7, 10 | Existing construction in renovation sheets |
| `ALUMINIUM`, `ALLUMINIUM`, `KUNSTSTOF`, `KS-profiel`, `KS-Stuk`, `KS_STUK`, `ZR`, `DUCO_ROOSTER` | | Bought-in profiles (aluminium systems, plastic sills, ventilation grilles) |
| `0-18MM_010`, `0-25MM_254`, `0-35MM_050`, `0-10MM_080` | | Pen-width layers inside supplier blocks (tochtkaders) |
| `Kozijnhout - DW`, `Glas - DW`, `Breeklijn - DW`, `Tekst - DW`, `Kozijnhout - AvE`, `Tekst - AvE` | | A second layer convention (suffix = initials), used for zone headings, the master figure row and "Rabatdelen" |
| `Contramal` | 7 | **All geometry of the Sponningsfiguren tables**: 122 113 lines, 14 600 dimensions. Arcs are tessellated into short lines here |
| `Rij1`, `Rij2`, `Kolom3`, `Koptekst`, `Voettekst` | 7 | Table grid (15 004 polylines) and cell titles (1871 texts) of that table |
| `NEUT_PS0602TR_67`, `ISOSTONE-PS0400_`, `KOZIJNSTUK_BU_67`, `SLUITPOT_...`, `DIN_84_...` etc. | 7 | Leftovers from imported supplier 3D-to-2D parts (neuten, sluitpotten, screws) |
| `A-WALL`, `A-DETL-*`, `S-BEAM`, `XDIL$1A`, `$CMOL_CAC_*` | | Imported architect / aluminium-system drawings |

112 layers in total. There is no one-layer-per-material discipline: material is carried by the **hatch pattern**, not the layer.

### 1.5 Hatch patterns

Counts after expanding blocks; meaning from SAW (colour-coded renders) plus labels next to the hatched parts.

| Pattern | Count | Meaning |
|---|---|---|
| ANSI37 (cross hatch) | about 7 100 | New timber of the frame, sash, glaslat, neuslat. On layer `PUR*` it is PUR foam |
| ANSI31 | about 1 860 | Other timber and sheet seen in section: stelkozijn, achterhout, existing spouwlat, existing frame, and the two glass panes |
| SOLID | about 1 280 | Fills (title block logo, rubbers, small parts) |
| ANSI33 | about 440 | Sheet material / infill in panel details (rabat, plaat), sill part on one door sheet |
| ANSI32 | about 350 | Masonry (binnenblad, metselwerk) |
| ANSI36 | about 400 | Multiplex / board strips (for example "18x79 mult.") |
| DOLMIT, AR-CONC, EARTH, AR-PARQ1, HONEY, FP_* | about 300 | Plaster, concrete, insulation and imported architect hatches |

### 1.6 Blocks

29 363 block definitions: 28 874 anonymous dimension blocks (`*D`), 184 `*X`, 170 `*E`, 130 named.

| Block | Inserts | Size (mm) | What it is |
|---|---|---|---|
| `Tekenhoofd` | 294 (+18 nested) | 360 x 61 | Title block of the standard sheets; attributes: number, title, draughtsman, date, scale, project |
| `STEMPEL`, `fw`, `sw`, `onderhoek`, `STEMPEL KLEUR2` | 2-25 | | Other title blocks / stamps of project sheets |
| `715 SPV` | 298 (+16) | 7.0 x 21.9 | Tochtkader (weatherstrip) section, placed in the sash groove |
| `5112-S`, `AANSLAG-RAAM_GEARCEERD` | 102 (+52) | 7.0 x 19.9 | Second tochtkader type |
| `S6577` | 8 nested | 13 x 12 | Small seal profile |
| `10GLASPR` | 72 (+19) | 28 x 28 | Glass spacer symbol (crossed square) |
| `Glaslat 15x17`, `Glaslat 18x38`, `kaderlat 12x25 met kierdichting` | nested | 15.2 x 18.8, 37.8 x 17, 12 x 25 | Loose laths as blocks |
| `Muurschroef`, `schroef 3.5x40` | nested (59) | 9 x 123, 40 x 6 | Fasteners |
| `Dorpel aansluiting 67mm - 2`, `16164 - Bovendorpel inhaakkozijn`, `16164 - Onderdorpel inhaakkozijn` | nested | up to 257 x 97 | Ready-made detail fragments (an "inhaakkozijn" bovendorpel/onderdorpel pair from one project) |
| `Rabatdelen` | 0 | 27 x 290 | Rabat board sections 18x140, 18x185, 18x235, 27x235, 27x290 |
| `DUCOMAXCORTOZR`, `Q31AA-BU`, `REYNAERS_*`, `basiskoppelstuk 38`, `Axa 3319 - sluitkom small` | few | | Supplier parts |
| `A$C........` (about 100) | mostly 1 each | up to 24 044 entities | Clipboard pastes: each is a whole project sheet |

---

## 2. Sponningen (rebates) that must be drawable

### 2.1 How a rebate figure is defined in this drawing

MEASURED on all 1871 cells of the table and SAW on about 40 of them.

- A figure is **one closed outline**. One long side is a straight cut (x = 0); the opposite side carries the profile. The two short sides are the faces of the member.
- Frame-side figures (table 1 and 3) are drawn on a nominal width of **50 mm** (onderdorpel figures 45 mm, figures that describe a whole member 100 mm). The height is the member depth: 114 (466 of 884), 139 (131), 67, 90, 56, 102, 38, 79.
- Orientation, derived from the titles: bottom of the figure = **voor / buiten**, top = **achter / binnen**. Evidence: "..35 Groef voor" has its groove 21 mm above the bottom, "..36 Groef achter" 15 mm below the top; "BI 17x51" has its rebate at the top; "BU 17x67" at the bottom.
- Outer corners are rounded R3 as a rule; the inner rebate corner on the daylight side is R2; small steps R1. Only 48 of 1871 figures have no rounded corner at all (44 in table 1, 4 in table 2, none in table 3), for example "Haaks", "Recht geen ronde k...", the vingerlas figures and the 30-degree glass rebates 5120/5130.
- Each cell has dimensions along both axes giving the step sizes, so the figure is a parametric step list in practice.
- Cell titles are `code-description`, cut off at 32 characters in the source.

Notation used below and in Bijlage B: contour from bottom-left, counter-clockwise, `dx,dy` per straight piece in mm, `Rn` for a rounded corner.

### 2.2 The three tables

| Table | Position | Figures | Content | Shape classes (MEASURED) |
|---|---|---|---|---|
| 1 | x 16413 .. 17517 | 884 (581 standard codes, 303 project codes from 108 project numbers) | **Kozijn, dagzijde**: the side of stijl / bovendorpel / onderdorpel that faces glass, sash or door. Families 901-979, 4xxx stapeldorpels, 5xxx "Raam-Deursponning" (glass rebate of sash and door), BiK binnenkozijn, Fort, Henderson, BUVA Isostone neuten, RK rond kozijn | stepped 328, slope 257, slope + large arc 270 (of which about 113 are coarsely tessellated arcs and duiveljager shapes), arc only 15, plain rectangle 14; 689 distinct contours |
| 2 | x 18160 .. 19264 | 895 (362 standard, 533 project from 143 project numbers) | **Raam- en deurhout, omtrekzijde**: the edge of the sash or door that faces the frame (hang-/sluitnaad side, onderzijde, stolpnaad). Families 001-003 (38/40 mm), 101-124 (56 mm), 151-182 (67 mm), 201 (80 mm), 401-420 hefschuif | slope 605, stepped 252, rectangle 19, slope + arc 19; 752 distinct contours |
| 3 | x 20112 .. 21216 | 92 | **Kozijn, muurzijde, generic library "..NN"**: renovatiesponning, kalksponning, waterslagsponning, groef voor/achter, vlak, koppelstijl. Full list in Bijlage B | stepped 64, slope 26, rectangle 1, slope + arc 1; 88 distinct contours |
| row | y = 13000, x 20200 .. 23500 | 34 | Master figures "..01" .. "..3210x102", drawn as open polylines hanging from a line. SAW at small scale only; codes ..01 - ..11 exist here and not in table 3 | not analysed |

Size of the nominal figure: table 1 widths 50 (401), 100 (275), 45 (109); table 2 widths about 61 (495) and 100 (346), heights 67 (474), 56 (355), 38 (18).

### 2.3 Table of distinct rebate forms

All sizes MEASURED from the figure contours unless marked. "d x w" = depth into the timber x width along the member depth.

**A. Kozijn, dagzijde (daylight side)**

| Form | Role | Measured geometry | On which member | Shape |
|---|---|---|---|---|
| BU 17x67 (901a/b/c) | Raam-/glassponning from outside ("buitensponning") | Rebate 17 deep (15 + R2) x 67 wide measured from the outside face; 47 mm of timber left behind it on a 114 member | all | stepped |
| BU 17x67 stijl (901b) | idem + voorsponning | Extra step 5 deep (+R3 = 8 on the sheet dimension) x 19 at the outside edge, then the 17 x 48 step: a double rebate | stijl | stepped, 2 steps |
| BU 17x67 bovendorpel (901a) | idem + **waterhol** | Groove starting 5 mm from the outside face: sloped flank 6 deep over 4 mm, flat bottom 10 wide, back wall 8 high, so the dagkant lies 2 mm lower than the nose. On sheet C-101 the same waterhol measures: nose 6 wide, flank 3 over 6, bottom 10, back 8 | bovendorpel | needs a slope |
| BU 17x67 onderdorpel (901c) | idem with **afschot** | Figure 45 wide. Nose R3.5, sloped top 11.3 over 64 = **10.0 degrees**, opstand 17 (15 + R2), flat inner part 45 | onderdorpel | slope |
| BU 17x73 (902), BU 25x67 (903), BU 25x73 (904), BU 15x67 (901a-15), BU 16x65, BU 20x53, BU 13x60 (Fort) | Same topology, other depth x width | parameters only | all | as above |
| BI 17x51 (905), BI 17x57 (906), BI 17x67 (907), BI 17x62, BI 17x45, BI 8x57 | Sponning from inside ("binnensponning", for binnenbeglazing or binnendraaiend) | Rebate 17 (15 + R2) x 51 / 57 / 67 measured from the inside face | all | stepped |
| BI bovendorpel "Met w..." (905a, 906a, 907a) | idem + waterhol outside | Same waterhol as above at the outside: 2 from the corner, flank 6 over 4, 10, back 7 + R1 | bovendorpel | slope |
| BI onderdorpel (905c, 906c, 907c) | idem with afschot | Nose R7 (906c also R25), slope 11.9 over 67.1 / 10.8 over 61.1 / 9 over 51.1 = **10.0 degrees** in all three, opstand 17, flat inner part 39 / 45 / 55. Height variants 67, 79, 90, 99, 102, 114, 139, 150 | onderdorpel | slope + arc |
| BI 21x57 (908f/g), BI 25x51 (917), BI 25x57 (918), BI 25x67 (919) | Deeper single rebate | 21 or 25 deep, same topology | all | stepped |
| Stomp-56 21x57 (908a/b) | **Dubbele sponning** for a stomp draaikiepraam | Step 17, then a ridge 6 out (top sloped 0.8) x 6.5, then a further 12 (11 + R1) | stijl, bovendorpel | stepped with a slight slope |
| Contura-56 29x57 (910), Contura-67 29x67 (909) | Triple rebate, total depth 29 | Steps 17 / ridge 6 x 6.5-16.5 / 12 / 8, last step 35 wide | stijl, bovendorpel | stepped, 4 levels |
| Contura 41x67 "Dubbel kader" (911) | Four-step rebate, total depth 41 | Steps 17 / ridge / 12 / 12 / 8 | stijl, bovendorpel | stepped, 5 levels |
| Opdek-67 29x51 (912), Opdek-56 29x40 (913) | Rebate for opdek sash | as Contura with last step 18 wide | stijl, bovendorpel | stepped |
| "...p / ...q" variants (909p, 910q, 912q) | Same without the ridge | step 17, then 4 (3 + R1), then 8 | | stepped |
| "met voorlo..." (906f, 907f, 918f) | Rebate with an extra small step at the inside ("voorloopsponning") | 17 x 45, then 5-6 x 6 | stijl | stepped |
| Duiveljager (901d/e, 905d/e, 906d/e/g ... 921e) | Decorative moulding on the daylight edge | 24-30 edges, several arcs | stijl, bovendorpel | arcs; cannot be reduced to steps |
| Kraal (901n/o, "Kraal") | Bead on the inside edge | R8 / R8.5 quarter round with 5 x 3 fillets | stijl | arc |
| Hefschuif-56 (914, 944) | Grooves for hefschuif guide | Grooves 4 deep x 34 and 4 x 42 | bovendorpel, sluitstijl, stijl | stepped |
| Hefschuif-67 (929, 945, 959) | Full-width member 100 x 114 with stepped rebate and a 7 x 3 chamfered slot | | all | stepped + one slope |
| VLAK (916, "..37", "Mallen") | No rebate | plain, R3 corners | all | rectangle |
| BI-KOZ 17x48, 25x48, 25x62, 17x37 (920-926, BiK-...) | Binnenkozijn deursponning | 17 or 25 deep x 45-62; opdek variant 15 (13 + R2) x 25 on 90 or 114 | all | stepped |
| Tongstijl 399-BI / 399-BU | Stolp-tongstijl on 50 x 90 | Rebate 17 (15 + R2) x 57 (54 + R3) from inside or outside | tongstijl | stepped |
| Stapeldorpel 4001-4106 | Stacking joint of two dorpels | Tongue/groove 13 deep x 19 (two on 67), 13 x 38 (56), 13 x 20 (38), with 1.3 over 6.1 draft; or 10 x 18 with 3 x 3 chamfers | tussendorpel (stacked) | slope |
| DTS / Holonite / BUVA Isostone onderdorpel (901-DTS, 901-Holoni, BUVA_PS...) | Stijl foot on a bought-in sill | Narrow figures 26-55 wide with slope 6.8 over 65 or 4.7 over 54 | onderdorpel / neut | slope |
| RK "Rond kozijn" | | 100 x 114/139, slope 8.8 over 50.1, notch 19 x 10 | rond kozijn | slope |

**B. Kozijn, muurzijde (wall side), generic "..NN" library (table 3)**

| Form | Codes | Measured geometry | Shape |
|---|---|---|---|
| Vlak | ..37 | no rebate, R3 corners | rectangle |
| Renovatiesponning "Z" (material removed at the back, lip at the front) | ..32 and 18 size variants, ..34, ..41, ..43, ..50, ..51, ..54, ..56, ..58, ..73 | One step. Depth 7, 8, 10, 12, 13, 15, 17, 18 or 20; front lip 7 to 47 mm; examples 13 x 84 (lip 30), 10 x 97 (lip 14), 12 x 101 (lip 10), 17 x 96 (lip 15), 18 x 95 (lip 16), 15 x 106 on 139 | stepped, 1 step |
| Renovatiesponning "voor" (material removed at the front) | ..42 and variants, ..44, ..32-12x102voor | One step at the front: 10 x 94, 10 x 89, 12 x 102, 14 x 102, 15 x 94, 18 x 94 | stepped, 1 step |
| Renovatiesponning afgeschuind | ..32-schui | as ..32 with a chamfered front lip 7.2 over 27.1 | slope |
| Stijl renovatie kozijn (groove + step) | ..31-9x40, ..33, ..33-28mm | Groove 8 deep x 5 wide at 15 mm from the front, then after 10 mm a step of 13 / 18 / 28 deep over the remaining 84 | stepped |
| Kalksponning (recess in the middle, both edges full) | ..40 and 7 variants, ..55 | Recess 10 deep x 74 with 20 mm full at each edge; variants 10 x 102 (edges 6), 6 x 102, 10 x 70, 10 x 50, 15 x 74; on 139 and 150: 10 x 79, 10 x 90 | stepped |
| Kalksponning "met sch..." (with chamfered edge) | ..47, ..48, ..49 | Kalksponning 10 x 74 whose outer lips are 10 mm with a 0.7 over 7 draft, on one or both edges | slope |
| Schuine voorsponning | ..45, ..46, ..45&sp25x25 | Front (or back) part reduced by 24-27 over 18.5 mm with a 1.7 over 15 draft and a 1 x 1 chamfer | slope |
| Groef voor / achter | ..35, ..36, ..52 variants, ..57, ..74 | One groove: 10 deep x 15 wide at 24 from the front (..35) or 18 from the back (..36); 10 x 20 at 29; 10 x 28 at 44; 10 x 18 at 49; 5 x 15 at 15 from the front (..74) or 18 from the back (..57) | stepped |
| 2 groeven in stijl | ..38 | Two grooves 5 x 15, at 24 from the front and 18 from the back | stepped |
| Koppelstijl | ..39, ..39 (DIEP), ..39 (Ond), ..39-150 | Two recesses: 10 (or 5) deep x 40 at 29 from the front and 3 (or 10) deep x 15 at 18 from the back | stepped |
| Groef + sponning | ..59 | Groove 5 x 15 at 35 from the front, then a step 15 deep x 30 at the back | stepped |
| Waterslagsponning | ..61, ..61 met groef | At 14 mm from the front: sloped cut 14 deep over 8 mm, recess 45 long, then back to full width. Variant adds a groove 5 x 15 | slope |
| Waterslagsponning "en ..." (with a rebate at the back) | ..62 and 6 size variants, ..62a, ..63 | As ..61 plus a rebate at the back, inner corner R1. Titles name them 15x22, 21x39, 21x62, 28x32, VB10x32; measured about 21 - 40 deep and 10 - 28 high | slope |
| Waterslag renovatie | ..64 - ..70 | Sloped cut 14 over 8 at 14 (or 39) from the front, then the member stays reduced by 14 to the back, optionally with a second step 14-21 deep x 10-33 | slope |
| Sponning achter | ..71, ..72 | Step 15 x 27 at the back; ..72 adds the waterhol at the front | stepped / slope |
| Sponning "nep voor" | ..75 | On 139: front 50 mm reduced by 25, R3 | stepped |

**C. Raam- en deurhout (sash and door members)**

| Form | Codes | Measured geometry | Shape |
|---|---|---|---|
| Glassponning with chamfered outer lip | 5002, 5102, 5202, 5025 | Rebate 17 (16 + R1) x 54 / 43 / 25 / 67 on 67 / 56 / 38 / 80 mm timber; outer lip chamfered 2.1 over 9.1 (13 degrees) with R4 | slope |
| idem "ONDER" | 5003, 5103, 5203, 5111 | Same plus a groove 6 deep x 8 wide, 8 mm above the rebate floor. The label only says "ONDER-sponning"; the purpose (drainage/ventilation of the glass rebate in the bottom rail) is my reading, not a label | slope |
| Glassponning with 45 degree lip | 5005, 5105, 5205, 5305, 5405 | Rebate 17 x 54 / 43 / 25; lip 10.2 x 10.2 at 45 degrees with R7.5 | slope + arc |
| Glassponning with 30 degree lip | 5120, 5130 | Rebate 17 x 54, lip 7.5 or 8 over 13; "-22" variants are 22 deep | slope |
| Buitenbeglazing | 5013, 5109, 5114, 5125, 5126, 5198, 5199 | Rebate 16-17 deep at the outside, 40 / 51 wide, with rounded R8 or stepped nose | arc |
| Duiveljager on sash | 5104, 5112 | R8 moulding | arc |
| Door/sash stile edge, buitendraaiend | 001-Deur, 003-Deur, 101-ST-B, 151-ST-B ... | Plain edge with **3 degree draft**: 1.7 over 32 (38 mm), 1.7 over 34 (40 mm); R3 corners | slope |
| Door stile edge, binnendraaiend | 002-Deur, 102-Deur15/21 | Same draft the other way | slope |
| Onderzijde deur with groove | 001-On-Deu, 003-On-Deu, 101-On-Deu | Dovetailed groove in the bottom edge: 7.1 deep, 8 wide at the bottom, 13.2 wide at the mouth (2.6 per side), R1.5, 10 mm from one face. This 7.1 / 2.6 slope occurs 130 times in table 2 | slope |
| Onderdorpel raam with sponning | 101-On-22 / 29 / 33 / 50, 151-ON-22 / 25 / 30 / 36 / 42mm | Bottom rail edge with a rebate of the named width | stepped / slope |
| "met voorloopsponning" | 151-ON-VL, 162-ON-34, 167-ON | Bottom rail with an extra front step | stepped |
| Stolp | 001-Stolp, 101-ST972, 101-Stolp-Buva400, 151-STOLP-Actief, 163-STOLP | Meeting stile edges, plain or rebated for the stolpnaald / espagnolet | stepped |
| Kader-/beslaggroef in sash (from the sheets, not the table) | C-101, C-310 | Groove **5 wide x 6 deep** in the sash, directly in front of its inner lip, holding the tochtkader | rectangle |
| Euro-beslaggroef in draaikiep sash (from sheet C-103) | | Three-level slot: 12 wide x 9 deep, shoulders 16 wide x 3 and 20 wide x about 4; axis 25 mm from the inside face of a 56 mm sash | stepped |

### 2.4 What the editor has to support, in order of frequency

1. Axis-parallel steps with rounded corners (R1, R2, R3): covers "vlak", single rebate, double/triple/quadruple rebate, kalksponning, grooves, renovatiesponning.
2. One sloped segment between two steps: afschot 10 degrees (onderdorpel), waterhol flank, waterslag cut 14 over 8 (30 degrees), draft 3 degrees on door edges, chamfered lips 13 / 30 / 45 degrees, dovetail groove.
3. Larger arcs as part of the outline: nose R7 / R7.5 / R25 on onderdorpels, R8 kraal and duiveljager.
4. A free polyline fallback for the roughly 280 moulded figures that are not sensibly parametric.

Radii found over all 1871 figures (MEASURED, approximate counts of rounded corners): R3 3815, R2 723, R1 606, R2.5 169, R1.5 171, R3.5 141, R7 107, R6 97, R7.5 34, R6.5 32, R4 43, R8 13, R10 13, R25 10.

Not found as labelled items anywhere in the drawing: "condensgootje", "ventilatiegroef" as such, "euronut" by name. Ventilation is present as notes ("Kepen infrezen t.b.v. ventilatie en ontwatering", "Ventilatiesleufjes frezen 200mm h.o.h.", "Ventilatie happen", "Dit moet goed open zijn t.b.v. Ventilatie, ontwatering en event. onderhoud") and as the 6 x 8 groove in the "ONDER" figures.

---

## 3. Profielen (cross-sections)

### 3.1 Sizes that occur

Counts of size labels written inside or next to members, zones 1-3 (READ):

| Size | Labels | Typical use (from the sheet it stands on) |
|---|---|---|
| 67x114 | 312 | Kozijn stijl / dorpel |
| 56x78 | 296 | Raamhout |
| 67x90 | 295 | Raamhout zwaar, tongstijl, existing frames in renovation |
| 67x78 | 227 | Raamhout 67 dik |
| 15x17 (and 17x15) | 211 | Glaslat |
| 38x55 | 84 | Regel in renovation details (with 55 mm insulation) |
| 90x114 | 52 | Heavy stijl / tussenstijl |
| 56x114 | 51 | Dorpel / door member |
| 67x139 | 49 | Kozijn 139 diep |
| 44x60, 44x44, 44x67, 44x97 ... 44x130 | 49 + 44 + ... | Regelwerk of panels ("rekje") and backing timber |
| 90x139 | 42 | |
| 67x101 | 42 | |
| 56x139 | 37 | |
| 19x69 | 35 | Aftimmering |
| 56x67 | 29 | Stolp / narrow sash member |
| 17x28, 21x28, 25x25 | 24, 7, 15 | Glaslatten / ventilatielat |
| 67x79, 51x79, 79x79, 56x90, 61x78, 78x90, 54x114, 139x139, 114x114 | under 25 each | |
| ". . .X114", "... x 114", ". . x . ." | about 600 | **Open thickness**: the standard sheets deliberately leave the member thickness blank |

In the figure tables the member depth is 114 in 53% of frame figures and 139 in 15%; sash timber is 56 or 67 thick in 93% of sash figures.

### 3.2 Variants of one another

- BU 17x67 / 17x73 / 25x67 / 25x73 / 15x67: same topology, two parameters (rebate depth, rebate width).
- BI 17x51 / 17x57 / 17x62 / 17x67 / 21x57 / 25x51 / 25x57 / 25x67: same.
- For each of these a fixed set of member roles with their own topology: **a = bovendorpel (with waterhol), b = stijl, c = onderdorpel (with afschot)**, d/e = the same with duiveljager, j/k/l/m = bovendorpel variants without waterhol, f = stijl with voorloopsponning, p/q = Contura/Opdek without ridge.
- Onderdorpel height series for one topology: 67, 79, 90, 102, 114, 139, 150 (codes 9x5c - 9x9c, 935c - 949c, 965c - 979c).
- Suffix "-ZT": in several pairs (901a / 901a-ZT, 901b / 901b-ZT, 901c / 901c-ZT) the contour is identical to the base figure. The difference is therefore not geometric; the title is cut off at "ZONDER ...", so what is omitted is not readable.
- Suffix "-S" (901b-ZT-S "Scherp"): same figure with a sharp instead of R3 outer corner.
- Sash families 101.. (56 mm), 151.. (67 mm), 001.. (38 mm): same edge forms at different timber thickness.

### 3.3 How a section is composed on the sheets

MEASURED on sheets C-101, C-103, C-310 and a renovation detail; SAW on those and on C-001.

- **Each timber member is one closed LWPOLYLINE with bulges** (arcs as bulge values, mostly 0.414 = 90 degree corner), used as the boundary of one ANSI37 hatch. Rebates, waterhol, afschot, kader groove and euro groove are all part of that single outline; there are no separate "rebate objects" on the sheets.
- Example, bovendorpel on C-101 (114 deep, cut off at 38.7 above the rebate): `0,-16.7 R3 3,0 3,6 10,0 0,-8 48,0 0,-15 R2 42,0 R3 0,35.7 -114,0`.
- Example, raam 56x78 on C-101: 15-vertex outline with R2 corners, 3 degree top (1.8 over 36), glass rebate, kader groove 5 x 6 and an inner lip 11 thick.
- **Separate closed outlines**: glaslat (15x17 with a 2.5 over 12.6 sloped top and R3 nose; 17x28; 21x28 ventilatielat; 25x25), neuslat ("NEUSLAT", 34x57, with the dimension 44.9), weldorpel ("Weldorpel 30x60mm afgerond", "Weldorpel los leveren"), aanslaglat 12x35 / 12x18 / 12x25 kaderlat, wissellat, aftimmerlat 17x28 / 12x56, slijtstrip 12x30 / 12x35.
- **Glass**: two ANSI31 rectangles, 5 mm and 4 mm thick, 23.8 mm overall with the cavity (C-101), plus the spacer symbol; on other sheets a single rectangle with a cross. Glass codes in zone 3: GL-01 "Glas 5mm" / "4-15-5", GL-02 "4-9-5", GL-03 "4-12-5 / 33.1-9-33.1", GL-04 "4-15-5 / 33.1-12-33.1", GL-05 "10mm", GL-06 "33.1-6-33.1" (READ).
- **Tochtkader**: a block insert (`715 SPV`, `5112-S`), not part of the timber outline. Labels: "Kader 715-SV", "Kader SV 712-S", "KADER 5200-S", "Kader 5500-S", "Kader 5500-S in combi met 5109-S", "Kader SPV 15 (F)", "Kader SPV 12 (F)", "Kader S4050", "Deventer 712-SV", "Deventer S5751", "Deventer SP333" (READ).
- **Aluminium add-ons**: "Luvema G5 beglazingsprofiel", "Luvema N2.30 / V3.30 / B3.30 aanslagprofiel" (drawn on the onderdorpel under draaikiep sashes, SAW on C-103), aluminium waterslag, lekdorpel.
- **Bought-in sills**: "Premax BU" / "Premax - BI", "Holonite", "DTS HS-A dorpels", "BUVA ISOSTONE PS0100 - PS1100", "NIBO-STONE", with "Manchet" and "O.K. Stijl" level marks (SAW on C-310).

---

## 4. Spouwlatten, stelkozijnen and wall connection

### 4.1 Plain statement first

The drawing does **not** contain a set of standard new-build spouwlat details. Counts (READ over all 25 349 texts): "spouwlat" 11 (6 x "Bestaande spouwlat", 2 x in a general notes block listing timber species for "Kozijnen, Ramen, Deuren, Spouwlatten", 2 x "Spouwlat mag niet langer zijn dan de breedte van het kozijn.", 1 x "Spouwlat vervallen?"); "stelkozijn" 24; "stellat", "stelregel", "instelkozijn", "inhaak" (other than two block names), "slabbe", "latei", "neut": 0; "negge" 1; "dagkant" 2 (sheet title "Vlakke dagkanten"). Layer `SPOUWLAT` holds a single line.

The grooves that would take a spouwlat with nok do exist in the generic library (section 2.3 B: "Groef voor" 10 x 15, "Groef achter" 10 x 15, "Groef 20mm", "Groef 28mm", "Groef 15x5mm", "2 groeven in stijl", "Koppelstijl"), but none of those titles says "spouwlat". Linking those grooves to spouwlatten is an inference.

### 4.2 Every wall carrier that is drawn (those I found)

| Where | What is drawn | Size and position (MEASURED unless marked) | Joint to frame | Per side | Also drawn there |
|---|---|---|---|---|---|
| Zone 2, sheet around x -11850..-7500, y 8250..10050, details "40" .. "75" (SAW details 40, 43, 44, 47-49) | **Stelkozijn**, label "stelkozijn 39 x 83 mm". The frames on this sheet are an **aluminium** system, not timber | 39 x 83 (dimensions 39, 83 and 25 on the sheet; 14 ANSI31 rectangles of 39 x 83) | Aluminium frame screwed flat against the 39 mm face; no groove | 1 | "folie" on the wall side, "kit door derden", compriband symbol on the outside, "voorzijde stelkozijn" reference line, "drain" |
| Zone 2, "Detailblad D-01", x -15450..-13350, y 11100..14100, details 2 - 9 (SAW; detail 5 MEASURED) | Timber "44x110" behind the edge of a 114 deep frame member | Timber 44 x 108 (labelled 44x110). Its front face lies **67 mm behind the outside face** of the frame; it projects **61 mm beyond the inside face** (114 + 61 = 67 + 108). Variant with a 88 long timber projecting 41 | **Flat**: frame bears on the timber over 37 mm. Frame edge profile: nose 14 wide, sloped cut 14 deep over 8, recess 45 long, bearing zone 37, and a notch 10 x 20 at the inside corner. This is the library form "..61 / ..62 Waterslagsponning" | 1 | "DPC-folie 150mm" along the front of the timber; details 2-4 on the same sheet show the member on a "Premax BU" sill with "Manchet" and "O.K. Stijl", and a "47x55" block between two members |
| Zone 2, sheet around x -6150..-1950, y -12000..-10200, details 20 - 24 (SAW; detail 20 MEASURED) | Renovation in an existing cavity wall: "Bestaande spouwlat" + new multiplex strip "18x79 mult." | Existing spouwlat about 42 x 54 against the "Bestaand metselwerk (binnenblad)". Multiplex strip 18 x 79, flush with the inside face of the frame, standing in the wall-side rebate. New frame 67x114 with wall-side rebate **13 deep x 84** (front lip 30) and a groove **8 deep x 5 wide at 15 mm** from the outside face | Strip stands in the rebate with a **5 mm PUR-filled gap** to the frame (stelruimte); no nok/groef between strip and frame | 1 | Compriband symbol (crossed box) between frame lip and wall, a foil line drawn as an arc from the 8 x 5 groove to the wall, aftimmerlat "17x28" inside, daylight side "BI 17x51" (51 from inside, 63 remaining) |
| Zone 2, "Type 2b / 3 / 4 Standaard - blad 1-3", x -14700..-7050, y -14100..-4350 (SAW one strip of blad 1) | Renovation of a system-built house with external insulation: new 67x114 frame hung against "Bestaand 60x90" frame under a "Bestaande muurplaat" | Labels: "18x44" lath, "38x55" regel, "44x44", "12x40"; dimensions 13, 17, 32, 60 | New frame fixed against the existing frame; "Bestaande stijl verjongen" / "Bestaande dorpel verjongen" on sister sheets | - | "Aluminium lekdorpel rondom in kleur gemoffeld", "Aluminium waterslag in kleur gemoffeld en voorzien van anti-dreunfolie", "Ankers t.b.v. lekdorpels", "RAAMDORPELSTEEN", "Isolatieplaat", "55mm Koeltherm K12 (RC=2,5)", "Strikotherm afdichtingsband", "Fiberband o.g.", "Renderplas hoekprofiel", "16mm Cempanelplaat", "Rockpanel 6mm gespijkerd", "DUCOKLEP 17/30", "Thiokolkit o.g." |
| Zone 2, sheet around x -11850..-9300, y 4050..5850, "Detail 4" and "Detail 6" (SAW) | Frame 67x114 set in a multiplex lining with a steel angle | Labels: "Kozijnhoek GB 40x60x2.5mm ingelaten in multiplex, dan blijft stelruimte 5mm l/r over.", "Uitfrezen 35x3mm", "12x56" aftimmerlat, "Meranti aanslaglat 20x40mm wel verlijmd aanbrengen aan pui." (READ) | Steel angle let into the multiplex; aanslaglat glued | - | Same sheet "Detail 3": "Lood 18 ponds, 100mm breed", "Lood exact 70mm vanuit o.k. kozijn" |
| Zone 2, several sheets | "Opvullat door aannemer" (9), "Aanslaglat + rubber door aannemer smaller te maken (12x35 is standaard)" (7), "vullat 9x10mm", "10mm Multiplex strook" | READ only | | | |

### 4.3 Other wall-connection items and their counts (READ)

| Item | Count | Typical wording |
|---|---|---|
| DPC-folie | 114 | "Dpc-folie 150mm breed", "DPC-Folie 150mm" |
| Other foil | about 60 | "PE-folie", "Dikke PE-folie", "folie", "Dampremmende folie", "Dampdoorlatende folie" (in panel build-ups) |
| Compriband | 30 | legend "= Compriband" (crossed box), "Compri Type : CA402" |
| Afpurren | 29 | legend "= Afpurren" |
| Kit | 86 | "Thiokolkit o.g.", "kit door derden", "Zijkant afkitten", "In het werk afkitten." |
| Lood | 20 | "Lood 18 ponds, 100mm breed", "Lood 18 ponds, 300mm breed", "Lood strook 225mm breed 18 ponds", "Lood 15ponds 150mm breed", "Lood verbreden, door een strookje op het kozijn aan te brengen" |
| Aluminium waterslag | 39 | "... in kleur gemoffeld en voorzien van anti-dreunfolie", "waterslag 15 graden in kleur" |
| Aluminium lekdorpel | 12 (+21 "Ankers t.b.v. lekdorpels") | |
| Raamdorpelsteen | 25 | "RAAMDORPELSTEEN", "Nieuwe / Bestaande raamdorpelstenen" |
| Hardsteen | 12 | "Hardsteen NIET voor levering cq montage" |
| Anchors | 3 | "anker hoh 600 mm" |
| Negge | 1 | "Let op ! ! ! Bij een negge van 60mm komt het rooster voor het metselwerk in de weg te zitt..." |

---

## 5. Opbouw van ramen en deuren

All numbers in this section are MEASURED from the hatch outlines of the named sheet unless marked.

### 5.1 Buitendraaiend raam (sheet C-101, "Kader 715-SV", raam 56X78, kozijn . . .X114) — SAW

- Kozijn: rebate 17 x 67 from the outside (figure 901a/b/c). Bovendorpel with waterhol at the outside, stijl with the extra 5 x 19 voorsponning (sheet dimensions "8", "17", "19"), onderdorpel with 10 degree afschot and a 17 mm opstand.
- Raam 56 thick x 78: its outside face lies **22 mm behind the outside face of the kozijn**; its inside face lies 78 mm from the outside, so it passes the rebate shoulder (at 67) by **11 mm** with an inner lip.
- Omtrekspeling between raam and rebate floor: **3.1 mm at the outside, 4.9 mm at the inside**; the raam edge is drafted 1.8 over 36 (3 degrees).
- Aanslag: the kozijn shoulder overlaps the raam by **12 mm**.
- Tochtkader: groove **5 wide x 6 deep** in the raam directly in front of its inner lip; the kader block sits there and closes against the kozijn shoulder. Gap between the inner lip of the raam and the kozijn: **5 mm**.
- Glass: outer pane 5, cavity 14.8, inner pane 4 = **23.8** overall, 40.9 mm of glass drawn. Glaslat **15x17** (11 mm bearing + sloped nose 2.5 over 12.6, R3) at the outside of the sash. Sheet dimension "31" at the stijl; the companion sheets print "Maximale glas dikte incl band" (31 on C-001; "min. 26mm" on the binnenbeglazing sheets).
- Onderdorpel of the raam: two saw-cut lines and a notch at the bottom of the sash (drip / drainage), SAW; not measured.

### 5.2 Stolpraam (second sheet C-101, "HABO 962S - 96MP Kader SV 715-S") — SAW

- Two sash stiles meet on a loose **stolpnaald set**: three separate laths drawn above the section with their own dimensions: 57 x 21 (rebated 31 / 26, 15 / 6), and two of 40 x 16 (rebated 27 / 13, 7.5 / 8.5).
- Dimensions at the meeting stiles: 57, 15, 15, 27, 12, 25, 15, 30. Members labelled 56X78 and 56X67. Glaslatten 17X15.
- The systematic "STOLPDETAIL" sheets (19-002 .. 19-024, 20-002 .. 20-009) repeat this for 56x78, 67x78, 67x90 and rebate 67 / 73, with dimension sets such as 1, 9, 10, 11, 12, 15, 17, 19, 20, 23, 24, 30, 47, 50 (READ).

### 5.3 Draaikiep / valraam (sheet C-103, "KADER 5200-S", raam 56X78, "Luvema Lu-V3") — SAW

- Kozijn: binnensponning, total **29 deep x 57 wide** from the inside face (sheet dimensions "29", "57"), in two levels: 29 deep over the inner 35 mm, then about 16 - 21 deep with an aanslag ridge 8 wide x 7 high.
- Raam: stomp in the rebate (its inside face 1.3 mm inside the kozijn face). Speling between raam and kozijn at the inner level **5.2 mm** (sheet dimension "5.2" twice); further dimensions "24" and "5".
- Euro-beslaggroef in the raam edge: 12 x 9 with shoulders 16 x 3 and 20 x 4 (section 2.3 C).
- Tochtkader drawn in the rebate between the two levels.
- Onderdorpel: kozijn onderdorpel with afschot; an aluminium aanslag-/waterprofile "Luvema Lu-V3" stands on it under the sash. Glaslat 15x17 at the inside (binnenbeglazing).
- Related sheets (READ): C-102 / C-110 "Bi-dr.-/val- raam" with "Lu-N2" and rebate dimensions 21 / 57; C-115, C-154 with "Lu-V4" / "Lu-B3" and 29 / 34.8 / 40; C-104 "GU Contoura stolpraam"; C-111 "61x78"; C-153 with the note "Octrooi nr. 1020774".

### 5.4 Vast glas (sheets C-001 .. C-065, 01- .. 10-) — SAW C-001

- Buitenbeglazing 17x67: glass in the 17 x 67 rebate, glaslat 15X17 outside, on the onderdorpel a ventilatielat 21X28 standing on two small blocks (note on the sheet: "Deze ventilatielat voldoet niet aan KOMO / SKH eisen."). Dimensions 17, 19, 31, 48, 67, 8.
- Binnenbeglazing 17x57 / 17x51 / 21x57 / 25x57: rebate from inside, glaslat 15X17 inside, sheet dimensions 10, 15, 17, 39, 47, 57. Variants "naast Draai-kiepramen", "onder/boven Draai-kiepramen" (17/29x57), "naast dubbel kader" add an aanslaglat 12x35 or 12x18.
- "neuslat" variants (C-010, C-015, C-034, C-035, 01-002..004): loose neuslat on the onderdorpel, dimension 44.9.
- Series 02-08: glazing with aluminium "Luvema G5 beglazingsprofiel" instead of a timber glaslat; dimensions 15, 17, 25.6 / 36.6 / 42.6 / 52.6 for rebate widths 40 / 51 / 57 / 67.
- Series 09-10: glaslatten 17x28 and 25x25, note "Glaslatten voorboren max. 250mm H.O.H.".

### 5.5 Buitendraaiende deur and stolpdeur (sheet C-310, "Kader 5500-S in combinatie met 5109-S", "Premax BU", "BUVA 8034") — SAW

- Bovendorpel and stijl: identical kozijn figure to the raam (17 x 67 from outside, waterhol, voorsponning 5 x 19).
- Deurblad **54 thick** (sheet dimension "54"); outside face 24 mm behind the kozijn face, inside face at 78. Speling to the rebate floor 3.0 - 4.9 mm with the same 3 degree draft; kader groove 5 x 6; gap at the inner lip 5 mm. So the door edge is the same form as the sash edge.
- Onderdorpel: no timber onderdorpel. A plastic sill "Premax BU" with afschot under the door, a "Manchet" at the stijl foot, level mark "O.K. Stijl" with dimension 44. The door bottom carries the same 5 x 6 groove and inner lip as the other edges.
- Stolp: tongstijl "67x90" between the two leaves, with an espagnolet box "BUVA 8034"; dimensions 19 / 31 / 17 (= 67), 30, 22, 10, 14, 35.
- Related (READ): C-303 "Premax BU"; C-323 "Holonite"; C-336 "DTS"; C-311 / C-349 binnendraaiende deuren with "CA 402", "CA 476", "TONGSTIJL", rebate 17 x 51; C-324 / C-335 with levels "32- Peil", "20+ Peil", "0+ Peil"; C-333 "HOLLODEEN".

### 5.6 Binnenkozijnen (sheets C-350 .. C-370) — READ

Rebates 17x48, 25x48, 25x67, opdek 15x25; rubber profiles "6699-S", "6615-S", "5467-S" in a groove (dimensions 4, 6, 7, 20); variants "H90" on 90 deep members.

### 5.7 Schuifpui / hefschuif — SAW at sheet scale only

- "Detail blad schuifpui" (zone 2, x -6300..-2850, y 4050..5400, and a copy in zone 3): about 40 small sections with 67x139, 139x139, 105x139, 114x114, 83x114, 44x120, "DTS HS-A dorpels", "Stapeldorpel", "GU-934", "GU-937", "Lood 18 ponds, 100mm breed", "DPC-Folie 150mm breed"; corner posts at 45 degrees. Cut lists on the sheet give rules such as "Lengte = Dagbreedte + 3mm" and "Lengte = Daghoogte (van bovendorpel tot o.k. stijl) - 16mm" (READ).
- Sheet C-501 "Schuifraamdetail": "90x139", "56x78", "15x17", note "Deze dorpel contramallen, en aan het bovenraam bevestigen voor het spuiten" (READ; not viewed).
- Sheet C-420 "Parallelschuif-vouwbeslag": no labels, not viewed.
- Hefschuif rebate figures: codes 914, 929, 944, 945, 959 and 401-420 (section 2.3).

### 5.8 Panelen — READ

Sheets 201 - C-257 give panel build-ups as text, for example "Paneel-opbouw Van binnen naar buiten: 10mm Ocoume Multiplex - Dampremmende folie - Regelwerk Vuren - 60mm PUR-isolatie - Dampdoorlatende folie - luchtspouw - Trespa", with regels 44x52 / 44x60 / 44x62 / 44x67 / 44x86 and "Ventilatie happen".

### 5.9 Typical values

| Quantity | Value | Evidence |
|---|---|---|
| Kozijn depth | 114 (standard), 139 | READ + MEASURED |
| Kozijn rebate depth | 17 (15 + R2); also 21, 25, 29 (Contura/Opdek), 41 (dubbel kader) | MEASURED |
| Kozijn rebate width | BU: 67, 73; BI: 48, 51, 57, 67 | MEASURED |
| Raam thickness x width | 56x78, 67x78, 67x90, 56x90, 61x78 | READ |
| Deur thickness | 54 (C-310); 38, 40, 56, 67 in the edge figures | MEASURED |
| Omtrekspeling raam/deur buitendraaiend | 3.1 - 4.9 (drafted 3 degrees) | MEASURED C-101, C-310 |
| Speling draaikiep at inner level | 5.2 | MEASURED C-103 |
| Aanslag overlap | 12 | MEASURED C-101 |
| Gap at inner lip / kader space | 5 | MEASURED |
| Kader groove | 5 x 6 | MEASURED |
| Tochtkader block | 7 x 21.9, 7 x 19.9 | MEASURED |
| Glass build-up drawn | 5 - 14.8 - 4 = 23.8 | MEASURED |
| Glaslat | 15x17 (most), 17x28, 21x28, 25x25, 15x38 | READ + MEASURED |
| Afschot onderdorpel | 10 degrees | MEASURED on 6 figures |
| Opstand onderdorpel | 17 | MEASURED |
| Waterhol | bottom 10 wide, 6 - 8 deep, 5 - 6 from the outside face | MEASURED |
| Corner radius | R3 outside, R2 rebate | MEASURED |

---

## 6. Recurring parameters

Dimension values that repeat (MEASURED, counts in zone 1 / zone 2): 17 (766 / 394), 67 (258 / 537), 15 (208 / 415), 10 (142 / 441), 73 (148 / 60), 57 (122 / 45), 25 (111 / 165), 12 (72 / 351), 51 (67 / 117), 114 (- / 303), 90 (- / 314), 139 (- / 148), 44 (7 / 212), 48 (53 / 70), 29 (54 / 67), 21 (50 / 41), 5 (8 / 258), 20 (27 / 246).

**Candidates for parameters** (same topology, only a number changes):

| Parameter | Values seen |
|---|---|
| Member depth (kozijndiepte) | 67, 79, 90, 102, 114, 139, 145, 150 |
| Member thickness | left open on the sheets; 56, 67, 90 in labels |
| Rebate depth, daylight side | 13, 15, 17, 21, 25, 29, 41 |
| Rebate width, daylight side | 37, 40, 45, 48, 51, 57, 60, 62, 67, 73 |
| Rebate reference face | BU (from outside) or BI (from inside) |
| Wall-side rebate depth | 6, 7, 8, 10, 12, 13, 14, 15, 17, 18, 20 |
| Wall-side lip / recess length | lip 7 - 47; kalksponning recess 50, 70, 74, 79, 90, 102 |
| Groove (width x depth, offset from face) | 15 x 10, 15 x 5, 20 x 10, 28 x 10, 18 x 10, 5 x 8; offsets 15, 18, 24, 29, 35, 44, 49 |
| Corner radii | 3 outside, 2 rebate, 1 small steps, 0 for "Scherp" |
| Afschot | 10 degrees (fixed in every onderdorpel figure) |
| Opstand | 17 |
| Onderdorpel nose | R3.5 or R7 (+ R25) |
| Sash/door thickness | 38, 40, 44, 48, 56, 67, 80 |
| Glass rebate in sash | 17 or 22 deep x 25 / 43 / 54 / 67 |
| Lip chamfer on sash | 13, 30 or 45 degrees |
| Edge draft on door/sash | 3 degrees |
| Glaslat | 15x17, 17x28, 21x28, 25x25 |

**Differences by topology** (need a different template, not just other numbers):

- bovendorpel (with waterhol) versus stijl (with or without voorsponning) versus onderdorpel (afschot + opstand + nose);
- single rebate versus dubbele sponning with ridge (Stomp, Contura, Opdek) versus dubbel kader;
- vlak / kalksponning / renovatie-Z / renovatie-voor / waterslagsponning / groef / koppelstijl on the wall side;
- with or without duiveljager or kraal (free-form);
- sash edge: plain drafted / with dovetail groove / with voorloopsponning / stolp;
- timber onderdorpel versus bought-in sill (Premax, Holonite, DTS, Isostone) with neut or manchet;
- timber glaslat versus aluminium beglazingsprofiel versus neuslat.

A workable model that fits this drawing: `member = dagzijde-figuur + muurzijde-figuur + dikte`, each figure a role-specific template with the parameters above, a free-polyline fallback, and loose add-on parts (glaslat, neuslat, weldorpel, aanslaglat, kader, waterslag) positioned relative to a rebate.

---

## 7. What could not be determined, and surprises

**Not determined**

- Full titles of the rebate figures: every title is cut off at 32 characters in the source ("..62 - Waterslagsponning en", "901a-ZT-BU 17x67 - bovendorpel Z", "..49 - Kalksponning met sch"). What "ZT", "VDP", "WIS" stand for is not readable from the drawing. "RK" is readable once: the figure "Recht-geen RK" is titled "Recht geen ronde k...", and the "ZRK" / "NO-RK" figures indeed have sharp corners, so RK = ronde kanten.
- Which software printed "Overzicht Sponningsfiguren". There is no product name in the table; the layer is called `Contramal`.
- Whether the 50 mm nominal width of a frame figure has a meaning (minimum timber, or just a drawing convention).
- Orientation voor/achter is inferred from titles, not stated.
- In "Detailblad D-01" details 5 and 6 it is not certain whether the member against the 44x110 timber is an onderdorpel (vertical section) or a stijl (horizontal section). The matching library figure is called "Waterslagsponning", which points to the onderdorpel.
- The 34 master figures in the row at y = 13000 were only seen at small scale; their dimensions were not extracted.
- About 280 moulded figures (duiveljager etc.) were classified but not decoded segment by segment. In about 113 figures the arcs are so coarsely tessellated that my arc detection reports them as short slopes; the class counts "slope" versus "slope + arc" in table 1 are therefore approximate.
- Most of zone 2 (about 45 project sheets) was sampled, not read in full: I rendered and looked at 8 regions. Wall-connection content on the other sheets is known only from text search.
- Sheets C-420, C-501 and the 01-20 series were read from labels and dimensions, not viewed (except the general layout).
- Sash bottom-rail drip details (saw cuts, notch) on C-101 were seen but not measured.
- Dimension values come from the stored measurement (group 42), not from recomputed geometry; overridden dimension texts occur a few times (for example "17" stored 17.7, "5" stored 4.1 on C-501).

**Surprising**

- `$INSUNITS` says inches while everything is millimetres. An importer must ignore the header unit.
- 5 838 of the 9 188 dimensions nested in blocks have **stale anonymous dimension blocks**: the dimension's own points are right, but the picture block sits tens of metres away. Rendering through the `*D` blocks puts dimension graphics far outside the drawing; I redrew those from the definition points. The stored measurements are unaffected.
- Text rotation of MTEXT inside mirrored or rotated blocks does not come out right in my renders (labels appear turned). Geometry is not affected.
- The catalogue of rebate figures is by far the largest part of the file (122 113 of the 163 362 model-space lines), and almost half of it is project-specific one-offs (836 of 1871 carry a five-digit project number; 218 different numbers, prefixes 06 to 16, most of them 14, 15 and 16). The reusable core is small: 92 generic wall-side figures and roughly 580 + 360 standard daylight-side and sash figures, many of which differ only by one number.
- The sheets and the catalogue agree almost exactly (C-101 bovendorpel versus figure 901a), but not completely: the waterhol flank is 3 over 6 on the 2000-dated sheet and 6 over 4 in the 2017 catalogue.
- Material is encoded by hatch pattern, not by layer; the same pattern ANSI31 is used for glass panes, stelkozijn and existing timber.
- Members are single closed polylines with bulges. There is no separate geometry for a rebate anywhere on the sheets, so a rebate cannot be recognised without comparing against the figure library.
- The stelkozijn details that are drawn most carefully belong to aluminium frames.
- One sheet carries the note that the drawn ventilatielat does not meet KOMO / SKH requirements, and sheet C-114 notes that there is no certificate for the fire rating shown. The crib sheet therefore contains details its own author marks as non-compliant.


---

## Bijlage B — Generieke bibliotheek sponningfiguren "..NN" (tabel 3, 92 figuren)

Notatie contour (MEASURED uit de lijnstukken, startpunt linksonder, tegen de klok in): `dx,dy` = recht lijnstuk in mm, `Rn` = afgeronde hoek met straal n. De eerste term is de voorzijde (onderkant figuur), daarna loopt de contour langs de geprofileerde zijde omhoog naar de achterzijde, en via de rechte linkerzijde (`0,-114`) terug. Titels zijn in de bron afgekapt op 32 tekens.

| Titel (afgekapt) | BxH | Vorm | Contour |
|---|---|---|---|
| ..31-9x40-..31 - Stijl renovatie | 50x114 | stepped | `47,0 R3 0,12 -8,0 0,5 8,0 0,10 -13,0 0,44 -9,0 0,40 -28,0 0,-114` |
| ..32-..32 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,27 -13,0 0,81 R3 -34,0 0,-114` |
| ..32-10-..32 - renovatiesponning | 50x114 | stepped | `47,0 R3 0,27 -10,0 0,81 R3 -37,0 0,-114` |
| ..32-10109-..32 - renovatiesponn | 50x139 | stepped | `47,0 R3 0,27 -10,0 0,106 R3 -37,0 0,-139` |
| ..32-10x100-..32-10x100 renovati | 50x114 | stepped | `47,0 R3 0,11 -10,0 0,97 R3 -37,0 0,-114` |
| ..32-12x100-..32-12x100 renovati | 50x114 | stepped | `47,0 R3 0,11 -12,0 0,97 R3 -35,0 0,-114` |
| ..32-12x102voor-.. 32--renovatie | 50x114 | stepped | `35,0 R3 0,99 12,0 0,9 R3 -47,0 0,-114` |
| ..32-12x104-..32 - renovatiespon | 50x114 | stepped | `47,0 R3 0,7 -12,0 0,101 R3 -35,0 0,-114` |
| ..32-15109-..32 - renovatiesponn | 50x139 | stepped | `47,0 R3 0,27 -15,0 0,106 R3 -32,0 0,-139` |
| ..32-15x100-..32-15x100 renovati | 50x114 | stepped | `47,0 R3 0,11 -15,0 0,97 R3 -32,0 0,-114` |
| ..32-15x84-..32 - renovatiesponn | 50x139 | stepped | `47,0 R3 0,27 -15,0 0,106 R3 -32,0 0,-139` |
| ..32-17x49-..32 - 17x49 | 50x114 | stepped | `47,0 R3 0,27 -17,0 0,81 R3 -30,0 0,-114` |
| ..32-17x99-..32-17x99 renovaties | 50x114 | stepped | `47,0 R3 0,12 -17,0 0,96 R3 -30,0 0,-114` |
| ..32-70-..32-70 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,41 -13,0 0,67 R3 -34,0 0,-114` |
| ..32-79-..32-79 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,32 -13,0 0,76 R3 -34,0 0,-114` |
| ..32-8x80-..32 - renovatiesponni | 50x114 | stepped | `47,0 R3 0,7 -8,0 0,101 R3 -39,0 0,-114` |
| ..32-95-..32-95 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,16 -13,0 0,92 R3 -34,0 0,-114` |
| ..32-schui-..32 - afgeschuind | 50x114 | slope+arc | `39,0 R4 R3 7.2,27.1 -13,0 0,81 R3 -34,0 0,-114` |
| ..3210x102-..32 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,9 -10,0 0,99 R3 -37,0 0,-114` |
| ..3212x102-..32 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,9 -12,0 0,99 R3 -35,0 0,-114` |
| ..33-..33 - Stijl renovatie kozi | 50x114 | stepped | `47,0 R3 0,12 -8,0 0,5 8,0 0,10 -18,0 0,81 R3 -29,0 0,-114` |
| ..33-28mm-..33 - Stijl renovatie | 50x114 | stepped | `47,0 R3 0,12 -8,0 0,5 8,0 0,10 -28,0 0,81 R3 -19,0 0,-114` |
| ..34-..34 - renoatiesponning Z k | 50x114 | stepped | `47,0 R3 0,27 -18,0 0,81 R3 -29,0 0,-114` |
| ..34-20-..34 - renoatiesponning  | 50x114 | stepped | `47,0 R3 0,27 -20,0 0,81 R3 -27,0 0,-114` |
| ..35-..35 - Groef voor | 50x114 | stepped | `47,0 R3 0,21 -10,0 0,15 10,0 0,72 R3 -47,0 0,-114` |
| ..36-..36 - Groef achter | 50x114 | stepped | `47,0 R3 0,78 -10,0 0,15 10,0 0,15 R3 -47,0 0,-114` |
| ..37-..37 - Vlak | 50x114 | rect | `47,0 R3 0,108 R3 -47,0 0,-114` |
| ..38-..38 - 2 groeven in stijl | 50x114 | stepped | `47,0 R3 0,21 -5,0 0,15 5,0 0,42 -5,0 0,15 5,0 0,15 R3 -47,0 0,-114` |
| ..39 - (DIEP)-..39 - Koppelstijl | 50x114 | stepped | `47,0 R3 0,26 -10,0 0,40 10,0 0,12 -10,0 0,15 10,0 0,15 R3 -47,0 0,-114` |
| ..39 - (Ond)-..39 - Koppelstijl  | 50x114 | stepped | `47,0 R3 0,26 -5,0 0,40 5,0 0,12 -3,0 0,15 3,0 0,15 R3 -47,0 0,-114` |
| ..39-..39 - Koppelstijl | 50x114 | stepped | `47,0 R3 0,26 -10,0 0,40 10,0 0,12 -3,0 0,15 3,0 0,14 -4,0 0,4 -46,0 0,-114` |
| ..39-150-..39 - Koppelstijl hout | 50x150 | stepped | `45.5,0 R1.5 0,3.5 3,0 0,39 -5,0 0,33 5,0 0,40 -3,0 0,15 3,0 0,15 R3 -47,0 0,-150` |
| ..40-..40 - Kalksponning | 50x114 | stepped | `47,0 R3 0,17 -10,0 0,74 10,0 0,17 R3 -47,0 0,-114` |
| ..40-10x102-..40 - Kalksponning  | 50x114 | stepped | `47,0 R3 0,3 -10,0 0,102 10,0 0,3 R3 -47,0 0,-114` |
| ..40-139-..40 - Kalksponning hou | 50x139 | stepped | `47,0 R3 0,17 -10,0 0,79 10,0 0,37 R3 -47,0 0,-139` |
| ..40-150-..40 - Kalksponning hou | 50x150 | stepped | `47,0 R3 0,27 -10,0 0,90 10,0 0,27 R3 -47,0 0,-150` |
| ..40-50-..40 - Kalksponning 50mm | 50x139 | stepped | `47,0 R3 0,17 -10,0 0,50 10,0 0,66 R3 -47,0 0,-139` |
| ..40-50A-..40 - Kalksponning 50m | 50x114 | stepped | `47,0 R3 0,41 -10,0 0,50 10,0 0,17 R3 -47,0 0,-114` |
| ..40-6x102-..40 - Kalksponning | 50x114 | stepped | `47,0 R3 0,3 -6,0 0,102 6,0 0,3 R3 -47,0 0,-114` |
| ..40-70-..40 - Kalksponning groe | 50x114 | stepped | `47,0 R3 0,19 -10,0 0,70 10,0 0,19 R3 -47,0 0,-114` |
| ..41-..41 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,17 -10,0 0,91 R3 -37,0 0,-114` |
| ..4110x101-..41 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,10 -10,0 0,98 R3 -37,0 0,-114` |
| ..42-..42 - renovatiesponning vo | 50x114 | stepped | `37,0 R3 0,91 10,0 0,17 R3 -47,0 0,-114` |
| ..42-10x89-..42-10x89 | 50x114 | stepped | `37,0 R3 0,86 10,0 0,22 R3 -47,0 0,-114` |
| ..42-12x102-..42 - 12x102 | 50x114 | stepped | `35,0 R3 0,99 12,0 0,9 R3 -47,0 0,-114` |
| ..42-14x102-..42 - 14x102 | 50x114 | stepped | `33,0 R3 0,99 14,0 0,9 R3 -47,0 0,-114` |
| ..42-15x94-..42-15x94 - renovati | 50x114 | stepped | `32,0 R3 0,91 15,0 0,17 R3 -47,0 0,-114` |
| ..43-..43 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,17 -18,0 0,91 R3 -29,0 0,-114` |
| ..44-..44 - renovatiesponning vo | 50x114 | stepped | `29,0 R3 0,91 18,0 0,17 R3 -47,0 0,-114` |
| ..45-..45 - Schuine voorsponning | 50x114 | slope | `20,0 R3.5 1.7,15 24,0 1,1 0,92 R3 -47,0 0,-114` |
| ..45&sp25x25-..45 - Schuine sp 1 | 50x114 | slope | `20,0 R3.5 1.7,15 24,0 1,1 0,67 R3 -22,0 0,22 R3 -22,0 0,-114` |
| ..46-..46 - Schuine voorsponning | 50x114 | slope | `47,0 R3 0,92 -1,1 -24,0 -1.7,15 R3.5 -20,0 0,-114` |
| ..47-..47 - Kalksponning met sch | 50x114 | slope | `36,0 R3.5 0.7,7 10,0 0,10 -10,0 0,74 10,0 0,10 -10,0 -0.7,7 R3.5 -36,0 0,-114` |
| ..48-..48 - Kalksponning met sch | 50x114 | slope | `36,0 R3.5 0.7,7 10,0 0,10 -10,0 0,74 10,0 0,17 R3 -47,0 0,-114` |
| ..49-..49 - Kalksponning met sch | 50x114 | slope | `47,0 R3 0,17 -10,0 0,74 10,0 0,10 -10,0 -0.7,7 R3.5 -36,0 0,-114` |
| ..50-..50 - renoatiesponning Z k | 50x114 | stepped | `47,0 R3 0,27 -18,0 0,81 R3 -29,0 0,-114` |
| ..51-..51 - renoatiesponning Z k | 50x139 | stepped | `47,0 R3 0,47 -15,0 0,86 R3 -32,0 0,-139` |
| ..52-..52 - Groef 20mm | 50x114 | stepped | `47,0 R3 0,26 -10,0 0,20 10,0 0,62 R3 -47,0 0,-114` |
| ..52-44-..52 - Groef 28mm 44mm u | 50x114 | stepped | `47,0 R3 0,41 -10,0 0,28 10,0 0,39 R3 -47,0 0,-114` |
| ..52-67-..52 - Groef 20mm achter | 50x114 | stepped | `47,0 R3 0,46 -10,0 0,18 10,0 0,44 R3 -47,0 0,-114` |
| ..53-..56 - Sponning 17x57 | 50x114 | slope | `18.2,0 R3.5 11.2,54.1 15,0 R2 0,52 R3 -47,0 0,-114` |
| ..54-..54 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,13 -18,0 0,95 R3 -29,0 0,-114` |
| ..54-10x99-Sponning 10x99 | 50x114 | stepped | `47,0 R3 0,12 -10,0 0,96 R3 -37,0 0,-114` |
| ..54-20x98-..54 - renovatiesponn | 50x114 | stepped | `47,0 R3 0,13 -20,0 0,95 R3 -27,0 0,-114` |
| ..55-..55 - Kalksponning | 50x114 | stepped | `47,0 R3 0,17 -15,0 0,74 15,0 0,17 R3 -47,0 0,-114` |
| ..56-..56 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,12 -10,0 0,96 R3 -37,0 0,-114` |
| ..57-..57 - Groef 15x5mm achter | 50x114 | stepped | `47,0 R3 0,78 -5,0 0,15 5,0 0,15 R3 -47,0 0,-114` |
| ..58-..58 - renovatiesponning Z  | 50x114 | stepped | `47,0 R3 0,22 -15,0 0,86 R3 -32,0 0,-114` |
| ..59-..59 - Groef 15x5mm en spon | 50x114 | stepped | `47,0 R3 0,32 -5,0 0,15 5,0 0,34 -15,0 0,27 R3 -32,0 0,-114` |
| ..61 - met groef-..61 - Watersla | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,16 -5,0 0,15 5,0 0,13 R3 -47,0 0,-114` |
| ..61-..61 - Waterslagsponning | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,44 R3 -47,0 0,-114` |
| ..62-..62 - Waterslagsponning en | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,34 R3 -17,0 0,9 R1 -29,0 0,-114` |
| ..62-15x22-..62 - Waterslagsponn | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,29 R3 -19,0 0,14 R1 -27,0 0,-114` |
| ..62-21x39-..62 - Waterslagsponn | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,23 R3 -36,0 0,20 R1 -10,0 0,-114` |
| ..62-21x62-..62 - Waterslagsponn | 90x114 | slope | `87,0 R3 0,11 -14,8 0,45 14,0 0,23 R3 -59,0 0,20 R1 -27,0 0,-114` |
| ..62-28x32-..62 - Waterslagsponn | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,16 R3 -29,0 0,27 R1 -17,0 0,-114` |
| ..62-VB10x32-..62 - Waterslagspo | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,34 R3 -29,0 0,9 R1 -17,0 0,-114` |
| ..62a-..62a - Waterslagsponning  | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,34 R3 -22,0 0,9 R1 -24,0 0,-114` |
| ..63-..63 - Waterslagsponning en | 50x114 | slope | `47,0 R3 0,11 -14,8 0,45 14,0 0,32 R3 -17,0 0,11 R1 -29,0 0,-114` |
| ..64-..64 - Waterslag renovaties | 50x114 | slope | `47,0 R3 0,11 -14,8 0,89 R3 -33,0 0,-114` |
| ..65-..65 - Waterslag renovaties | 50x114 | slope | `47,0 R3 0,11 -14,8 0,82 -16,0 0,9 R1 -19,0 0,-114` |
| ..66-..66 - Waterslag renovaties | 50x114 | slope | `47,0 R3 0,11 -14,8 0,67 -21,0 0,24 R1 -14,0 0,-114` |
| ..67-..67 - Waterslag renovaties | 50x114 | slope | `47,0 R3 0,36 -14,8 0,64 R3 -33,0 0,-114` |
| ..68-..68 - Waterslag renovatie  | 50x139 | slope | `47,0 R3 0,36 -14,8 0,82 -16,0 0,9 R1 -19,0 0,-139` |
| ..69-..69 - Waterslag renovatie  | 50x139 | slope | `47,0 R3 0,36 -14,8 0,67 -21,0 0,24 R1 -14,0 0,-139` |
| ..69-33x35-..69 - Waterslag reno | 50x114 | slope | `47,0 R3 0,11 -14,8 0,59 -21,0 0,32 R1 -14,0 0,-114` |
| ..70-..70 - Waterslag renovaties | 50x114 | slope | `47,0 R3 0,11 -14,8 0,74 -14,0 0,17 R1 -21,0 0,-114` |
| ..71-..71 - Sponning 15x27 achte | 50x114 | stepped | `47,0 R3 0,84 -15,0 0,24 R3 -32,0 0,-114` |
| ..72-..72 - Sponning 15x27 achte | 50x114 | slope | `45,0 R3 0,2 -6,4 0,10 7,0 R1 0,67 -15,0 0,24 R3 -32,0 0,-114` |
| ..73-..73 - Sponning 7x84 | 50x114 | stepped | `47,0 R3 0,27 -7,0 0,81 R3 -40,0 0,-114` |
| ..74-..74 - Groef 15x5mm voor | 50x114 | stepped | `47,0 R3 0,12 -5,0 0,15 5,0 0,81 R3 -47,0 0,-114` |
| ..75-..75 - Sponning nep voor | 50x139 | stepped | `22,0 R3 0,47 22,0 R3 0,83 R3 -47,0 0,-139` |

---

## Bijlage C — Clusters in zone 2 "Details" en zone 3 "Div"

Automatisch geclusterd op geometrie (raster 150 mm); koppen = grootste teksten in het cluster (READ). Alleen clusters > 300 elementen.

| # | bbox x0,y0,x1,y1 | afmeting | elementen | grootste teksten |
|---|---|---|---|---|
| 2 | -15450,11100,-13350,14100 | 2100x3000 | 5953 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailblad ; D-01-..... |
| 3 | -11850,12300,-9300,14100 | 2550x1800 | 7225 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailblad ; D-02-D |
| 4 | -9000,12300,-6600,14100 | 2400x1800 | 6026 | A ; De Waal BV Timmerbedrijf ; Ter Controle ; Detailblad ; D-02-B |
| 5 | 150,13350,1050,14100 | 900x750 | 1540 |  |
| 6 | -6300,12300,-4500,13650 | 1800x1350 | 4492 | A ; De Waal BV Timmerbedrijf ; Ter Controle ; Detailblad ; D-02-A |
| 7 | -4200,12300,-2400,13650 | 1800x1350 | 3764 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailbladblad ; D-01-C |
| 8 | -13350,12450,-12450,12750 | 900x300 | 362 |  |
| 9 | -12450,10350,-9300,12150 | 3150x1800 | 6267 | A ; De Waal BV Timmerbedrijf ; DEFINITIEF ; Detailblad ; D-01-C |
| 10 | -6300,10650,-4350,12000 | 1950x1350 | 6712 | Ter Controle ; Werkplaats tekening ; H2 ; H3 ; H1 ; B1 ; B2 |
| 11 | -4200,10650,-2400,12000 | 1800x1350 | 5420 | Ter Controle ; Werkplaats tekening ; H2 ; H1 ; B1 ; B2 ; H3 |
| 12 | -6300,9000,-4350,10350 | 1950x1350 | 5206 | Definitief ; Werkplaats tekening ; B1 ; H1 |
| 13 | -4200,9000,-2400,10350 | 1800x1350 | 3576 | Definitief ; Werkplaats tekening |
| 14 | -11850,8250,-7500,10050 | 4350x1800 | 339517 | A ; voorlopig ; De Waal BV Timmerbedrijf ; Ter Controle ; Detailbladblad ; D-02-B ; D-03-B ; DucoMax Corto 15ZR |
| 15 | -15000,8550,-14700,8850 | 300x300 | 896 |  |
| 16 | -6300,7500,-4350,8850 | 1950x1350 | 6246 | Definitief ; Werkplaats tekening |
| 17 | -4200,7500,-2400,8850 | 1800x1350 | 9059 | Definitief ; Werkplaats tekening |
| 19 | -15300,4500,-8100,7950 | 7200x3450 | 44340 | Detail 1 ; Detail 2 ; Detail 3 ; Detail 4 ; Detail 6 ; Detail 7 ; Aftimmerlat 12x56mm los leveren: 16 stuks / 4400mm ; A |
| 20 | -6300,5850,-4500,7200 | 1800x1350 | 2942 | Gegrond excl. beglazing leveren  ; A ;   Mahonie - FSC  Mahonie - FSC     Grondlaag  Ral  ; Algemene opmerkingen: HOUTSOORTEN:  Kozijnen  Rame ; Weldorpel Type A ; De Waa |
| 21 | -4200,5850,-3000,6750 | 1200x900 | 2185 | Gegrond excl. beglazing leveren  ; A ;     Mahonie - FSC     Grondlaag    Ral 9001 / 7021 ; Algemene opmerkingen: HOUTSOORTEN:  Kozijnen  Rame ; De Waal BV Timmerbedrijf  |
| 24 | 3450,5700,4050,6000 | 600x300 | 356 |  |
| 25 | -11850,4050,-9300,5850 | 2550x1800 | 8336 | Detail 1 ; Detail 2 ; Detail 3 ; Detail 4 ; Detail 6 ; Detail 7 ; Vlakvulling A/A1 ; Vlakvulling B |
| 26 | -8250,4050,-6450,5400 | 1800x1350 | 7442 | A ; De Waal BV Timmerbedrijf ; Definitief ; Afwatering realiseren!! ; Detailblad ; D-01-C |
| 27 | -6300,4050,-2850,5400 | 3450x1350 | 7141 | A ; De Waal BV Timmerbedrijf ; LET OP ! !  ; Detail blad ; Detail blad schuifpui ; D-01-A ; D-02-A |
| 28 | 1650,4050,5100,5400 | 3450x1350 | 10799 | A ; De Waal BV Timmerbedrijf ; LET OP ! !  ; Detail blad ; Detail blad schuifpui ; D-01-A ; D-02-A |
| 31 | -15300,3000,-13500,4200 | 1800x1200 | 5737 | A ; De Waal BV Timmerbedrijf ; Ter Controle ; Detailblad ; D-01-A |
| 32 | -6300,2550,-4500,3900 | 1800x1350 | 7106 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailblad ; D-01-B |
| 33 | -12900,2550,-9300,3750 | 3600x1200 | 7896 | Definitief ; Ter Controle ; Lindesingel 6 ; Adrianalaan 335 ; Werkplaats tekening ; Los meeleveren |
| 34 | -4350,1350,-1800,3600 | 2550x2250 | 8531 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailblad ; D-01-C |
| 35 | -8250,2550,-6900,3450 | 1350x900 | 4225 | Ter Controle ; Werkplaats tekening |
| 36 | -15150,1350,-13350,2700 | 1800x1350 | 4995 | A ; De Waal BV Timmerbedrijf ; Definitief ; Detailblad ; D-01-B |
| 37 | -12900,1050,-9750,2400 | 3150x1350 | 8966 | Ter Controle ; A ; Werkplaats tekening ; De Waal BV Timmerbedrijf ; Detailblad ; D-01-A |
| 38 | -8250,900,-6900,1800 | 1350x900 | 1919 | Definitief ; Werkplaats tekening |
| 39 | -6300,300,-4500,1800 | 1800x1500 | 4959 | Vlakvulling D ; Vlakvulling E1 ; Vlakvulling E ; Vlakvulling A ; Vlakvulling A1 ; Vlakvulling B ; Vlakvulling C ; Vlakvulling F |
| 40 | -15150,-2700,-9450,750 | 5700x3450 | 24070 | A ; De Waal BV Timmerbedrijf ; Definitief ; Glascodes Ooijevaar ; Detailblad Schipholdijk 256-257 ; D-05-B |
| 41 | -6300,-2400,-3750,-300 | 2550x2100 | 9880 | A ; De Waal BV Timmerbedrijf ; Definitief ; Kozijnblad ; D-01-B |
| 42 | -9450,-1800,-8100,-900 | 1350x900 | 1575 |  |
| 43 | -14700,-14100,-7050,-4350 | 7650x9750 | 157496 | Type 2b Standaard - blad 1 ; Type 2b Standaard - blad 2 ; Type 2b Standaard - blad 3 ; Type 3 Standaard - blad 1 ; Type 3 Standaard - blad 2 ; Type 3 Standaard - blad 3 ; |
| 44 | -6150,-6150,-3750,-4350 | 2400x1800 | 6807 | DEFINITIEF ; Paraaf : ; Sponning getoogd frezen |
| 45 | -3450,-6150,-1650,-4800 | 1800x1350 | 4037 | DEFINITIEF ; Paraaf : ; Sponning getoogd frezen |
| 46 | -6150,-8100,-1950,-6300 | 4200x1800 | 11460 | Detail 4 ; Detail 5 ; Detail 6 ; Detail 8 ; Detail 10 ; Detail 9 ; Detail 1 (bestaand) ; Detail 1 |
| 47 | -6150,-10050,-4350,-8550 | 1800x1500 | 6682 | * ; DEFINITIEF ; Werkplaats tekening |
| 48 | -6150,-12000,-1950,-10200 | 4200x1800 | 11550 | Ter Controle ; Werkplaats tekening ; Zr. Mechelinastraat 2 en 4 |
| 49 | -6150,-13950,-3750,-12150 | 2400x1800 | 8035 | A ; De Waal BV Timmerbedrijf ; Ter Controle ; Kozijnblad ; D-02-A |

---

## Bijlage A — Bladen in zone 1 "Vlakvullingen" (294 tekenhoofden)

Bron: attributen van blok `Tekenhoofd` + teksten/maten binnen het bladkader (READ/MEASURED uit DIMENSION-waarden). Positie = invoegpunt tekenhoofd (rechtsonder van het blad, blad circa 360 x 528 mm, raster 390 x 563,5).

| Nr | Titel | Positie x,y | Labels op blad (excl. STIJL/BOVENDORPEL/ONDERDORPEL) | Maatgetallen op blad |
|---|---|---|---|---|
| C-311 | Buitensponning 17x51 | -30672, 13562 | . . . .x114; CA 402; CA 476; TONGSTIJL; BUVA 8034; 67x90; Kader 5500-S in combi met 5109-S | 0 3 8 9 10 12 14 17 19 22 30.8 32 33.9 51 54 66.8 |
| C-001 | Buitenbeglazing 17x67 | -30282, 13562 | 15X17 (2x); 21X28; Deze ventilatielat voldoet niet aan KOMO / SKH eisen. | 8 17 19 31 48 67 |
| C-002 | Binnenbeglazing 17x57 | -29892, 13562 | 15X17 (3x) | 10 15 17 28 39 47 57 |
| 003 | Binnenbeglazing 17x57 | -29502, 13562 | 57x34 (2x); NEUSLAT; 15X17 (2x); Wissellat tbv stijlen contramallen als hierboven | 10 17 31 34 44.9 47 57 |
| C-004 | Binnenbeglazing 17x57 | -29112, 13562 | 34x57 (2x); NEUSLAT; Wissellat tbv stijlen contramallen als hierboven; 15X17 (2x) | 10 17 34 47 57 |
| C-005 | Binnenbeglazing | -28722, 13562 | 15X17 (3x) | 10 17 33.7 41 51 |
| C-006 | Binnenbeglazing 17-21x57 | -28332, 13562 | 17X19 (2x); 21X19 | 10 17 21 47 57 |
| C-007 | Bi-begl. 17x57 | -27942, 13562 | 12x35; Binnenbeglazing naast Draai-kiepramen; 15X17 (3x) | 10 17 29 39 47 57 |
| C-008 | Buitenbeglazing 17x67 | -27552, 13562 | 15X17 (2x); 21X28; Deze ventilatielat voldoet niet aan KOMO / SKH eisen. | 0 17 19 31 48 67 |
| C-009 | Binnenbeglazing 17x57 | -27162, 13562 | 12x35; 15X17 (4x) | 10 15 17 29 39 47 57 |
| C-009 | Binnenbeglazing 17x57 | -26772, 13562 | 12x35; 15X17 (4x) | 10 15 17 29 39 47 57 |
| C-010 | Bu-begl. 17X67 neuslat | -26382, 13562 | NEUSLAT; 15X17 (2x) | 17 19 31 44.9 48 67 |
| C-011 | Bi-begl. 21x57 | -25992, 13562 | Vast glas naast een val-/binnendraaiend raam | 10 15 21 39 47 57 |
| C-012 | Bi-begl. 17/21x57 | -25602, 13562 | 15X17; Glasvak boven of onder een valraam | 10 15 17 21 39 47 57 |
| C-013 | Binnenbeglazing 17/29x57 | -25212, 13562 | Binnenbeglazing onder/boven Draai-kiepramen; 12x35; 15X17 (3x) | 10 15 17 29 39 47 57 |
| C-014 | Binnenbeglazing 17x57 | -24822, 13562 | 15X17 (3x) | 10 15 17 39 47 57 |
| C-015 | Bu-begl. 25X67 neuslat | -24432, 13562 | NEUSLAT | 25 31 44.9 67 |
| C-017 | Binnenbeglazing 25x57 | -24042, 13562 | 15X17 | 10 15 25 33 41 51 |
| C-018 | Binnenbeglazing 25x57 | -23652, 13562 | 15X17 | 10 15 25 39 47 57 |
| C-021 | Binnenbeglaz naast dubbel kader | -23262, 13562 | 15X17 (3x) | 17 41 67 |
| C-025 | Binnenbeglazing 17/29x51 | -22872, 13562 | Binnenbeglazing onder/boven Draai-kiepramen; 15X17 (3x); 12x18 | 10 15 17 18 29 33 41 51 |
| C-022 | Binnenbeglazing 17x51 | -22482, 13562 | 12x18; 15X17 (4x) | 10 15 17 18 29 33 41 51 |
| C-028 | Binnenbeglazing 17x51 | -22092, 13562 | 12x18; 15X17 (4x) | 10 15 17 18 29 33 41 51 |
| C-034 | Bu-begl. 17X73 neuslat | -21702, 13562 | NEUSLAT; 15X17 (2x) | 17 19 44.9 54 73 |
| C-035 | Bu-begl. 17X67 neuslat | -21312, 13562 | NEUSLAT; 15X17 (2x) | 17 33.8 42 43 67 |
| C-036 | Binnenbeglazing | -20922, 13562 | KADER 5200-S | 25 29 38.3 67 |
| C-051 | Buitenbeglazing 17x48 | -20532, 13562 | 17x28 (3x) | 17 28 48 |
| C-052 | Buitenbeglazing 17x48 | -20142, 13562 |  | 17 48 |
| C-053 | Vlakke dagkanten | -19752, 13562 |  |  |
| C-054 | Binnenkozijnen 25x48 | -19362, 13562 | 25x25 (3x) | 20 25 48 |
| C-055 | Beglazing 25x57 | -18972, 13562 | 25x25 (3x) | 25 57 |
| C-051 | Buitenbeglazing 17x48 | -18582, 13562 | 17x28 (3x) | 17 28 48 |
| C-057 | Beglazing 25x67 | -18192, 13562 | 25x25 (3x) | 25 40 67 |
| C-058 | Vlakke dagkanten | -17802, 13562 |  |  |
| C-059 | Binnenkozijnen 17x48 | -17412, 13562 |  | 17 28 48 |
| C-060 | Binnenkozijnen 25x48 | -17022, 13562 | 25x25 (3x) | 20 25 48 |
| C-054 | Binnenkozijnen 25x48 | -16632, 13562 | 25x25 (3x) | 20 25 48 |
| C-065 | Buitenbeglazing 17x57achter | -16242, 13562 | 17x28 (3x) | 17 26 28 57 |
| C-101 | Buitendr raam | -30672, 12998 | 56X78 (3x); Kader 715-SV | 8 17 19 30.8 67 |
| C-101 | Buitendr raam | -30282, 12998 | HABO 962S - 96MP Kader SV 715-S; 56X78 (2x); 17X15 (4x); 56X67 | 6 7.5 8.5 12 13 15 16 17 21 25 26 27 30 31 40 57 67 |
| C-101 | Buitendr raam | -29892, 12998 | Kader 715-SV | 12 13 15 18 20 21 22 24 28 30 39 56 78 |
| C-101 | Buitendr raam | -29502, 12998 | HABO 962S - Ivana sluitlijst Kader SV 715-S; 56X78 (4x); 17X15 (4x) | 0 1 5.5 9 10 11 12 12.2 12.3 17 19 20 22 23 24 30 47 50 67 |
| C-102 | Bi-dr.-/val- raam | -29112, 12998 | 56X78 (3x); Kader SV 712-S; Luvema; Lu-N2 | 10 17(17.7) 21 47 57 |
| C-103 | Draaikiep-/ valraam | -28722, 12998 | 56X78 (3x); 15x17 (3x); KADER 5200-S; Luvema; Lu-V3 | 5.2 23.8 29 57 |
| C-104 | GU Contoura stolpraam | -28332, 12998 | 56X78 (5x); 15x17 (5x); KADER SV712-S; Luvema; Lu-V4; I.C.M. 5112-S | 4.1 5.1 5.2 14.8 23.8 29 57 |
| C-107 | Bi.SPON17x57 -Bu.raam | -27942, 12998 | 34x57 (2x); 56X78 (3x); 17X15 (3x); Kader 5500-S | 10 17 34 47 57 |
| C-110 | Bi-dr.-/val- raam 67mm | -27162, 12998 | CA 473; 67X78 (3x); Kader SV 712-S; Luvema; Lu-N2 | 10 17(17.7) 21 47 57 |
| C-111 | Draaikiep-/ valraam 61x78 | -26772, 12998 | CA 473; 61X78 (3x); 15x17 (3x); KADER SV 712-S | 5.1 5.2 23.8 29 35 62 |
| C-112 | Buitendr paneel | -26382, 12998 | Kader 5500-S | 8 14 15 17 67 |
| C-113 | Buitendr raam | -25992, 12998 | 56X78 (2x); 56X90; 17X15 (3x); Kader 715-SV; Intendensstrip (3x) | 8 19 25 30 67 |
| C-114 | Draaikiep- brwd opgewaardeerd | -25602, 12998 | 56X78 (3x); KADER 5200-S; Luvema; Lu-V4; Intendensstrip (3x); Let op! ! ! er zit geen certificaat op brandwerendheid | 5.1 5.2 23.8 27.8 29 57 |
| C-115 | Draaikiep-/ valraam | -25212, 12998 | 56X90 (3x); 15x17 (3x); KADER SV712-S; Luvema; Lu-V4 | 5.8 5.9 29 34.8 40 |
| C-116 | Buitendr raam | -24822, 12998 | 56X78 (3x); 17X15 (3x); Kader 715-SV | 8 17 19 30 73 |
| C-116 | Buitendr raam | -24432, 12998 | HABO 962S - 96MP Kader SV 715-S; 56X78 (2x); 17X15 (4x); 56X67 | 6 7.5 8.5 12 13 15 16 17 21 25 26 27 30 31 40 57 73 |
| C-120 | Bi-dr. ramen | -24042, 12998 | 56X90 (2x); Definitief C-120; Kader SV 712-S; 56X114 | 3.1 21 32 48.9 57 84 |
| C-121 | BU-dr.-/uitzet- raam | -23652, 12998 | 56X78 (3x); Kader SV 712-S |  |
| C-151 | Buitendr raam | -23262, 12998 | 67x78 (3x); Kader 715-SV | 8 17 31 67 |
| C-151 | Buitendr raam | -22872, 12998 | 67x78 (3x); Kader 715-SV; Met extra kaderlat | 8 17 31 67 |
| C-153 | Draaikiep-/ valraamDK | -22482, 12998 | KADER 5200-S; 67x90 (5x); Luvema; Lu-N2; 15X17 (5x); Octrooi nr. 1020774; R | 5 8 12 27 39.2 41 67 90 |
| C-154 | Draaikiep-/ valraam | -22092, 12998 | 67X90 (3x); 15x17 (3x); KADER SV712-S; Luvema; Lu-B3 | 5.8 5.9 6 9 9.1 20 25 26 29 34.8 51 |
| C-155 | Draaikiep-/ valraam | -21702, 12998 | 67X78 (3x); 15x17 (3x); Luvema; Lu-B3; 15X17 (2x); 67x78 (2x) | 1.7 3.8 5 5.1 5.2 11.8 12.2 14 18.4 20 23.8 29 43 67 |
| C-156 | BU raam Dubbel kader | -20922, 12998 | Kader 712-SV ^I+ 4050-S; 67x90 (3x); Deze detailering is specifiek voor Timmerbedrijf de Waal Veen BV | 90 |
| C-157 | Buitendr raam | -20532, 12998 | 67x90 (3x); Kader 715-SV | 8 17 31 73 |
| C-162 | Draaikiep-/ valraam | -20142, 12998 | 67X90 (3x); Luvema; Lu-B3; KADER 5200-S | 5.1 23.8 26.8 29 67 |
| C-163 | Binnendraaiend raam/Deur DK | -19752, 12998 | Luvema; Lu-N2; 15X17 | 33 67 |
| D | Draaikiep-/ valraam 29x67 | -21312, 12990 | 15X17 (3x); 67x90 (3x) | 5.1 5.2 15 23.8 29 67 89.7 |
| 201 | Colorbel op grondhout | -30672, 12435 | 17X15 (2x); RANDSTIJLEN; 44x60 (3x) | 4 6 10 10.3 12.7 13 14.6 15 15.3 17 44.9 45 47 50 |
| 201 | Colorbel op grondhout | -30282, 12435 | 44x60 (4x); TussenStijltjes; Aan beide zijde contramallen (4x); RandStijltjes; Ventilatie happen | 10 10.3 14 15 15.3 17 20 24 25 27 34 35 44 44.4 50 60 60.3 |
| C-202 | Multiplex Trespa | -29892, 12435 | 44X62 (2x); 60MM PUR-isolatie; 44X67 | 10 12 17 25 27 32 35 62 |
| 205 | Multiplex Emalite | -29502, 12435 | 44X67 (3x); 50MM PUR-isolatie; 15X17 (2x); NEUSLAT | 6 10 12 17 22 30 34.8 37 57 |
| C-207A |  | -29112, 12435 |  | 17 41 67 |
| C-207b | Rabatdelen | -28722, 12435 |  |  |
| 209 | Multiplex Emalite | -28332, 12435 | 44X67 (3x); 50MM PUR-isolatie; 15X17 (2x); NEUSLAT | 6 10 12 17 22 30 34.8 37 57 |
| C-210 | Multiplex Trespa | -27941, 12435 | 44X67 (3x); 50MM PUR-isolatie | 8 10 12 15 17 22 32 35 52 |
| C-212 | Mul - Gar | -27552, 12435 | 44X52 (3x) | 10 12 17 20 27 32 35 37 52 |
| C-213 | Multiplex Trespa | -27161, 12435 | 12x35; 44X67 (3x) | 10 29 47 |
| 201 | Colorbel op grondhout | -26772, 12435 | 17X15 (2x); RANDSTIJLEN; 44x60 (3x) | 4 6 10 10.3 12.7 13 14.6 15 15.3 17 44.9 45 47 50 |
| 201 | Colorbel op grondhout | -26382, 12435 | 44x60 (4x); TussenStijltjes; Aan beide zijde contramallen (4x); RandStijltjes; Ventilatie happen | 10 10.3 14 15 15.3 17 20 24 25 27 34 35 44 44.4 50 60 60.3 |
| C-207b | Rabatdelen | -25992, 12435 | 44x54 (3x) | 10 12 17 18 20 34 36 54 |
| C-240 | Binnenbeglazing 17x57 | -25602, 12435 | NEUSLAT; 15X17 (5x) | 10 15 17 44.9 47 56 57 62 |
| C-240a | Binnenbeglazing 17x57 | -25212, 12435 | 15X38 (3x); 17X38 | 7 10 17 21 38 47 |
| C-242 | Sandwichpan.+ neuslat | -24822, 12435 | NEUSLAT; 15X17 (2x) | 17 19 31 44.9 48 67 |
| C-244 | Sandwichpaneel 21x57 | -24432, 12435 | NEUSLAT; 15X17 (2x); 15X21 (3x); Sandwichpaneel - Trespa (kleur ............) - Pur isolatie - Trespa (kleur ............) | 10 15 20 21 44.9 47 62 |
| C-246 | Mult. - Garant. | -24042, 12435 | 56x67 (3x) | 10 14 18 24 32 33 34 43 53 57 |
| C-246a | Mult. - Garant. | -23652, 12435 | 56x67 (3x) | 10 14 18 24 32 33 34 43 53 57 |
| C-247 | Mult. - Eternit | -23262, 12435 | 12MM MULT.; 44X55 (3x) | 7 8 12 14 16.1 17 17.2 18 21 33 44 47 55 |
| C-248 | Mult. - Eternit | -22872, 12435 | 44X55 (3x) | 8 10 12 14 17.2 21 33 47 57 |
| C-257 | Sponning 17x48 | -22482, 12435 | 44X89; 44X86 (2x) | 12 17 27 34 48 52 86 |
| C-303 | Buitendraaiende deur | -30672, 11871 | Premax BU; O.K. Stijl; Manchet | 6 8 17 38 42 67 |
| C-307 | Buitendraaiende deur | -30282, 11871 | BUVA 8034; 67x90 | 6 8 12 14 17 19 30.8 31 34.9 38 66.8 67 |
| 308 | Buitendraaiende deur | -29892, 11871 |  | 8 17 19 67 |
| C-308 | Buitendraaiende deur | -29502, 11871 | Kader 5500-S | 8 17 19 67 |
| C-310 | Buitendraaiende deuren | -29112, 11871 | Kader 5500-S in combinatie met 5109-S; BUVA 8034; 67x90; O.K. Stijl; Manchet; Premax BU | 8 10 14 17 19 22 30 30.8 34.9 43.9 54 66.8 67 |
| C-311 | Buitensponning 17x51 | -28722, 11871 | . . . .x114; CA 402; CA 476; TONGSTIJL; BUVA 8034; 67x90; Kader 5500-S in combi met 5109-S | 0 3 8 9 10 12 14 17 19 22 30.8 32 33.9 51 54 66.8 |
| C-311 | Binnendraaiende deuren | -28332, 11871 | . . . .x114; CA 402; CA 476; TONGSTIJL; BUVA 8034; 67x90; Kader 715-S in combi met 5109-S | 0 3 8 9 10 12 14 17 19 22 30.8 32 33.9 51 54 66.8 |
| 313 | Binnendr deur Premax | -27942, 11871 | Premax - BI; CA 402; O.K. stijl; Kader 5500-S | 10 17 28 32 41 51 |
| C-314 | Binnenbeglazing 17x51 | -27552, 11871 | . . . .x114; CA 402; Kader 5500-S | 5 10 17 41 51 |
| C-323 | Bu-dr. deuren - Holonite | -26772, 11871 | O.K. Stijl; Manchet; Premax BU | 4.2 7.5 8 9 10 17 19 29 32 41.9 52 67 |
| C-324 | Binnendr-deur | -26382, 11871 | O.K. Stijl; 32- Peil; Manchet; 20+ Peil; 0+ Peil | 17 41.9 51 84 |
| C-333 | Binnendr-deur | -25992, 11871 | HOLLODEEN; 67 x 114 | 5 11.6 12 17 30 41.6 57 66.6 96.6 |
| C-335 | Binnendr-deur | -25602, 11871 | O.K. Stijl; 32- Peil; Manchet; 20+ Peil; 0+ Peil | 17 41.9 57 84 |
| C-336 | Bu-dr. deuren - DTS | -25212, 11871 |  | 8 17 19 39.7 57 67 97 114 |
| C-349 | Binnendraaiende deur | -24822, 11871 | . . . .x114; CA 402; CA 476; TONGSTIJL; BUVA 8012; 67x90; Kader 5500-S in combi met 5109-S | 3 8 9 10 12 14 17 19 22 30.8 32 34.9 51 54 66.8 |
| C-350 | Binnenkozijn 17x48 | -24432, 11871 | 67x114 (2x) | 10 17 48 |
| 352 | Binnenkozijn 25x48 | -24042, 11871 |  | 10 25 48 |
| 353 | Binnenkozijn 17x48 | -23652, 11871 | Rubber profiel 6699-S | 4 6 7 17 20 48 |
| 353 H90 | Binnenkozijn 17x48 | -23262, 11871 | Rubber profiel 6699-S | 4 6 7 15 17 48 |
| C-354 | Binnenkozijn 25x48 | -22872, 11871 | Rubber profiel 5467-S De brandwerendheid zal door de, volgens het bestek voorgeschreven, deuren behaald moeten worden. | 4 7 9 12 25 48 |
| 354 H90 | Binnenkozijn 25x48 | -22482, 11871 | Rubber profiel 5467-S De brandwerendheid zal door de, volgens het bestek voorgeschreven, deuren behaald moeten worden. | 4 7 9 10 12 25 48 |
| C-364 | Binnenkozijnen 25x67 | -22092, 11871 |  | 11 25 67 |
| C-365 | Binnenkozijn 17x48 | -21702, 11871 | 67x114 (2x) | 10 17 48 |
| C-367 | Binnenkozijn 15x25 opdek | -21312, 11871 | 67x114 (2x) | 15 25 |
| C-368 | Binnenkozijn 25x48 | -20922, 11871 | 67x114 (2x) | 10 25 48 |
| C-369 | Binnenkozijn 17x48 | -20532, 11871 | Rubber profiel 6615-S | 4 6 7 17 20 48 |
| 353 H90 | Binnenkozijn 17x48 | -20142, 11871 | Rubber profiel 6699-S | 4 5.5 7 7.5 15 17 48 |
| C-370 | Binnenkozijn 17x48 | -19752, 11871 | Rubber profiel 6615-S | 4 6 7 17 20 48 |
| 353 H90 | Binnenkozijn 17x48 | -19362, 11871 | Rubber profiel 6699-S | 4 5.5 7 7.5 15 17 48 |
| C-420 | Parallelschuif-vouwbeslag | -29682, 11029 |  |  |
| C-501 | Schuifraamdetail | -30227, 10466 | Deze dorpel contramallen, en aan het bovenraam bevestigen voor het spuiten; 15x17; 90x139; 56x78; Detail 3 | 5(4.1) 17 47 56 77.7 77.8 78 |
| 01-001 | 01-001 | -30667, 8862 |  |  |
| 01-002 | 01-002 | -30277, 8862 | NEUSLAT (2x) | 15 17 32 44.9 67 |
| 01-003 | 01-003 | -29887, 8862 | NEUSLAT (2x) | 15 17 38 44.9 73 |
| 01-004 | 01-004 | -29497, 8862 | NEUSLAT (2x) | 15 17 44.9 51 67 |
| 11-001 | 11-001 | -26533, 8862 |  |  |
| 11-002 | 11-002 | -26143, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 11-003 | 11-003 | -25753, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 11-004 | 11-004 | -25363, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 11-005 | 11-005 | -24973, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 11-006 | 11-006 | -24583, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 11-007 | 11-007 | -24193, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 11-008 | 11-008 | -23803, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 11-009 | 11-009 | -23413, 8862 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 11-010 | 11-010 | -23023, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 11-011 | 11-011 | -22633, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 11-012 | 11-012 | -22243, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 11-013 | 11-013 | -21853, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 11-014 | 11-014 | -21463, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 11-015 | 11-015 | -21073, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 11-016 | 11-016 | -20683, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 11-017 | 11-017 | -20293, 8862 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 11-018 | 11-018 | -19903, 8862 | Kader SPV 15 (F); 67x90 (4x) | 15 17 67 |
| 11-019 | 11-019 | -19513, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 11-020 | 11-020 | -19123, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 11-021 | 11-021 | -18733, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 11-022 | 11-022 | -18343, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 11-023 | 11-023 | -17953, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 11-024 | 11-024 | -17563, 8862 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 02-001 | 02-001 | -30667, 8298 |  |  |
| 02-002 | 02-002 | -30277, 8298 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 15 17 42.6 57 |
| 02-003 | 02-003 | -29887, 8298 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 15 17 36.6 51 |
| 02-004 | 02-004 | -29497, 8298 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 15 17 52.6 67 |
| 02-005 | 02-005 | -29107, 8298 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 15 17 25.6 40 |
| 12-001 | 12-001 | -26533, 8298 |  |  |
| 12-002 | 12-002 | -26143, 8298 | Deze detailering is specifiek voor Timmerbedrijf de Waal Veen BV; 67x90 (3x); Kader SPV 12 (F) Kader S4050 | 15 17 25 73 |
| 12-003 | 12-003 | -25753, 8298 | Deze detailering is specifiek voor Timmerbedrijf de Waal Veen BV; 67x90 (3x); Kader SPV 12 (F) Kader S4050 | 15 17 25 73 |
| 12-004 | 12-004 | -25363, 8298 | Deze detailering is specifiek voor Timmerbedrijf de Waal Veen BV; 67x90 (3x); Kader SPV 12 (F) Kader S4050 | 15 17 25 73 |
| 03-001 | 03-001 | -30667, 7735 |  |  |
| 03-002 | 03-002 | -30277, 7735 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 25.6 40 |
| 03-003 | 03-003 | -29887, 7735 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 25.6 40 |
| 03-004 | 03-004 | -29497, 7735 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 25.6 40 |
| 13-001 | 13-001 | -26533, 7735 |  |  |
| 13-002 | 13-002 | -26143, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 13-003 | 13-003 | -25753, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 13-004 | 13-004 | -25363, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 13-005 | 13-005 | -24973, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 13-006 | 13-006 | -24583, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 67 |
| 13-007 | 13-007 | -24193, 7735 | Kader SPV 15 (F); 56x78 (2x); 56x90 | 15 17 73 |
| 13-008 | 13-008 | -23803, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 13-009 | 13-009 | -23413, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 13-010 | 13-010 | -23023, 7735 | Kader SPV 15 (F); 56x78 (3x) | 15 17 73 |
| 13-011 | 13-011 | -22633, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 13-012 | 13-012 | -22243, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 13-013 | 13-013 | -21853, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 13-014 | 13-014 | -21463, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 13-015 | 13-015 | -21073, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 67 |
| 13-016 | 13-016 | -20683, 7735 | Kader SPV 15 (F); 67x90; 67x78 (2x) | 15 17 73 |
| 13-017 | 13-017 | -20293, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 13-018 | 13-018 | -19903, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 13-019 | 13-019 | -19513, 7735 | Kader SPV 15 (F); 67x78 (3x) | 15 17 73 |
| 13-020 | 13-020 | -19123, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 13-021 | 13-021 | -18733, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 13-022 | 13-022 | -18343, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 13-023 | 13-023 | -17953, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 13-024 | 13-024 | -17563, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 67 |
| 13-025 | 13-025 | -17173, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 13-026 | 13-026 | -16783, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 13-027 | 13-027 | -16393, 7735 | Kader SPV 15 (F); 67x90 (3x) | 15 17 73 |
| 04-001 | 04-001 | -30667, 7171 |  |  |
| 04-002 | 04-002 | -30277, 7171 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 36.6 51 |
| 04-003 | 04-003 | -29887, 7171 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 36.6 51 |
| 04-004 | 04-004 | -29497, 7171 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 18 36.6 51 |
| 14-001 | 14-001 | -26533, 7171 |  |  |
| 14-002 | 14-002 | -26143, 7171 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 14-003 | 14-003 | -25753, 7171 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 14-004 | 14-004 | -25363, 7171 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 14-005 | 14-005 | -24973, 7171 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 14-006 | 14-006 | -24583, 7171 | Luvema (2x); Lu-V3 (2x); Kader SPV 12 (F); Luvema V3.30 aanslagprofiel technisch geanodiseerd; 56x78 (3x) | 15 17 29 57 |
| 14-007 | 14-007 | -24193, 7171 |  |  |
| 14-008 | 14-008 | -23803, 7171 | Luvema (2x); Lu-B3 (2x); 67x78 (3x); Kader SPV 12 (F); Luvema B3.30 aanslagprofiel technisch geanodiseerd | 15 17 29 67 |
| 14-009 | 14-009 | -23413, 7171 | Luvema (2x); Lu-B3 (2x); 67x90 (3x); Kader SPV 12 (F); Luvema B3.30 aanslagprofiel technisch geanodiseerd | 15 17 29 67 |
| 05-001 | 05-001 | -30667, 6608 |  |  |
| 05-002 | 05-002 | -30277, 6608 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 42.6 57 |
| 05-003 | 05-003 | -29887, 6608 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 42.6 57 |
| 05-004 | 05-004 | -29497, 6608 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 42.6 57 |
| 15-001 | 15-001 | -26533, 6608 |  |  |
| 15-002 | 15-002 | -26143, 6608 | Luvema (2x); Lu-V3 (2x); Kader SPV 12 (F); Luvema V3.30 aanslagprofiel technisch geanodiseerd; 56x78 (3x) | 15 17 29 57 |
| 15-003 | 15-003 | -25753, 6608 | Luvema (2x); Lu-B3 (2x); 67x78 (3x); Kader SPV 12 (F); Luvema B3.30 aanslagprofiel technisch geanodiseerd | 15 17 29 67 |
| 15-004 | 15-004 | -25363, 6608 |  |  |
| 06-001 | 06-001 | -30667, 6044 |  |  |
| 06-002 | 06-002 | -30277, 6044 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 52.6 67 |
| 06-003 | 06-003 | -29887, 6044 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 52.6 67 |
| 06-004 | 06-004 | -29497, 6044 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 12 15 17 35 52.6 67 |
| 16-001 | 16-001 | -26533, 6044 |  |  |
| 16-002 | 16-002 | -26143, 6044 | Luvema (2x); Lu-N2 (2x); Luvema N2.30 aanslagprofiel technisch geanodiseerd; Kader SPV 12 (F) Kader S4050; 67x78 (3x) | 15 17 |
| 16-003 | 16-003 | -25753, 6044 | Luvema (2x); Lu-N2 (2x); Luvema N2.30 aanslagprofiel technisch geanodiseerd; Kader SPV 12 (F) Kader S4050; 67x90 (3x) | 15 17 |
| 16-004 | 16-004 | -25363, 6044 |  |  |
| 07-001 | 07-001 | -30667, 5481 |  |  |
| 07-002 | 07-002 | -30277, 5481 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 7 8 15 16 17 24 34 41 52.6 67 |
| 07-003 | 07-003 | -29887, 5481 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 7 8 10 15 16 17 18 24 34 35 41 42 52.6 67 |
| 07-004 | 07-004 | -29497, 5481 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 7 8 15 16 17 24 34 41 52.6 67 |
| 17-001 | 17-001 | -26533, 5481 |  |  |
| 17-002 | 17-002 | -26143, 5481 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 17-003 | 17-003 | -25753, 5481 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 17-004 | 17-004 | -25363, 5481 | Luvema (2x); Lu-V3 (2x); Kader SPV 12 (F); Luvema V3.30 aanslagprofiel technisch geanodiseerd; 56x78 (3x) | 15 17 29 57 |
| 17-005 | 17-005 | -24973, 5481 | Luvema (2x); Lu-B3 (2x); 67x78 (3x); Kader SPV 12 (F); Luvema B3.30 aanslagprofiel technisch geanodiseerd | 15 17 29 67 |
| 17-006 | 17-006 | -24583, 5481 |  |  |
| 08-001 | 08-001 | -30667, 4917 |  |  |
| 08-002 | 08-002 | -30277, 4917 | Luvema G5 beglazingsprofiel technisch geanodiseerd | 15 17 21 42.6 57 |
| 18-001 | 18-001 | -26533, 4917 |  |  |
| 18-002 | 18-002 | -26143, 4917 | Kader SPV 15; 56x78 (3x) | 15 17 67 |
| 18-003 | 18-003 | -25753, 4917 | Kader SPV 15; 67x78 (3x) | 15 17 67 |
| 18-004 | 18-004 | -25363, 4917 | Kader SPV 15; 67x90 (3x) | 15 17 67 |
| 18-005 | 18-005 | -24973, 4917 | Kader SPV 15; 56x78 (3x) | 15 17 73 |
| 18-006 | 18-006 | -24583, 4917 | Kader SPV 15; 67x78 (3x) | 15 17 73 |
| 18-007 | 18-007 | -24193, 4917 | Kader SPV 15; 67x90 (3x) | 15 17 73 |
| 18-008 | 18-008 | -23803, 4917 | Luvema (2x); Lu-N2 (2x); Kader SPV 12; 56x78 (3x); Luvema N2.30 aanslagprofiel technisch geanodiseerd | 15 17 21 57 |
| 18-009 | 18-009 | -23413, 4917 | Luvema (2x); Lu-V3 (2x); Kader SPV 12; Luvema V3.30 aanslagprofiel technisch geanodiseerd; 56x78 (3x) | 15 17 29 57 |
| 18-010 | 18-010 | -23023, 4917 |  |  |
| 18-011 | 18-011 | -22633, 4917 |  |  |
| 18-012 | 18-012 | -22243, 4917 | Luvema (2x); Lu-N2 (2x); Luvema N2.30 aanslagprofiel technisch geanodiseerd; Kader SPV 12 Kader S4050; 67x78 (3x) | 15 17 |
| 18-013 | 18-013 | -21853, 4917 | Luvema (2x); Lu-N2 (2x); Luvema N2.30 aanslagprofiel technisch geanodiseerd; Kader SPV 12 Kader S4050; 67x90 (3x) | 15 17 |
| 09-001 | 09-001 | -30667, 4354 |  |  |
| 09-002 | 09-002 | -30277, 4354 |  | 17 28 48 |
| 09-003 | 09-003 | -29887, 4354 |  | 17 28 36 67 |
| 09-004 | 09-004 | -29497, 4354 | Glaslatten voorboren max. 250mm H.O.H. | 20 25 48 |
| 19-001 | 19-001 | -26533, 4354 |  |  |
| 19-002 | 19-002 | -26143, 4354 | STOLPDETAIL; 56x78 (5x); Kader SPV 15 (F) | 1 9 10 11 12 15 17 19 20 23 24 30 47 50 67 |
| 19-003 | 19-003 | -25753, 4354 | STOLPDETAIL; 56x78 (5x); Kader SPV 15 (F) | 1 4 9 13.8 15 17 23 24.1 25 34 38 40 67 |
| 19-004 | 19-004 | -25363, 4354 | STOLPDETAIL; 56x78 (5x); Kader SPV 15 (F) | 1 4 9 13.8 15 17 23 24.1 31 38 40 67 |
| 19-005 | 19-005 | -24973, 4354 | STOLPDETAIL; 56x78 (5x); Kader SPV 15 (F) | 1 4 9 13.8 15 17 23 24.1 31 38 40 67 |
| 19-006 | 19-006 | -24583, 4354 | Kader SPV 15 (F); 56x78 (5x); STOLPDETAIL | 1 9 10 11 12 15 17 19 20 23 24 30 47 50 73 |
| 19-007 | 19-007 | -24193, 4354 | Kader SPV 15 (F); 56x78 (5x); STOLPDETAIL | 1 4 9 13.8 15 17 23 24.1 25 34 38 40 73 |
| 19-008 | 19-008 | -23803, 4354 | Kader SPV 15 (F); 56x78 (5x); STOLPDETAIL | 1 4 9 13.8 15 17 23 24.1 31 38 40 73 |
| 19-009 | 19-009 | -23413, 4354 | Kader SPV 15 (F); 56x78 (5x); STOLPDETAIL | 1 4 9 13.8 15 17 23 24.1 31 38 40 73 |
| 19-010 | 19-010 | -23023, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 1 9 10 11 12 15 17 19 23 24 28 47 67 |
| 19-011 | 19-011 | -22633, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 25 34 40 67 |
| 19-012 | 19-012 | -22243, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 67 |
| 19-013 | 19-013 | -21853, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 67 |
| 19-014 | 19-014 | -21463, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 1 9 10 11 12 15 17 19 23 24 28 47 73 |
| 19-015 | 19-015 | -21073, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 25 34 40 73 |
| 19-016 | 19-016 | -20683, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 73 |
| 19-017 | 19-017 | -20293, 4354 | Kader SPV 15 (F); 67x78 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 73 |
| 19-018 | 19-018 | -19903, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 1 9 10 11 12 15 17 19 23 24 28 47 67 |
| 19-019 | 19-019 | -19513, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 4 9 15 17 23 25 34 40 67 |
| 19-020 | 19-020 | -19123, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 67 |
| 19-021 | 19-021 | -18733, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 67 |
| 19-022 | 19-022 | -18343, 4354 | Kader SPV 15 (F); STOLPDETAIL; 67x90 (5x) | 1 9 10 11 12 15 17 19 23 24 28 47 73 |
| 19-023 | 19-023 | -17953, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 4 9 15 17 23 25 34 40 73 |
| 19-024 | 19-024 | -17563, 4354 | Kader SPV 15 (F); 67x90 (5x); STOLPDETAIL | 4 9 15 17 23 31 40 73 |
| 10-001 | 10-001 | -30667, 3791 |  |  |
| 10-002 | 10-002 | -30277, 3791 |  | 17 28 48 |
| 10-003 | 10-003 | -29887, 3791 |  | 17 20 28 51 |
| 10-004 | 10-004 | -29497, 3791 |  | 17 26 28 57 |
| 10-005 | 10-005 | -29107, 3791 |  | 17 28 36 67 |
| 10-006 | 10-006 | -28717, 3791 | Glaslatten voorboren max. 250mm H.O.H. | 20 25 48 |
| 10-007 | 10-007 | -28327, 3791 | Glaslatten voorboren max. 250mm H.O.H. | 23 25 51 |
| 10-008 | 10-008 | -27937, 3791 | Glaslatten voorboren max. 250mm H.O.H. | 25 29 57 |
| 20-001 | 20-001 | -26533, 3791 |  |  |
| 20-002 | 20-002 | -26143, 3791 | Luvema (2x); Lu-V3 (2x); Kader SPV 12 (F); 56x78 (5x); STOLPDETAIL | 5.2 14.8 15 17 29 57 |
| 20-003 | 20-003 | -25753, 3791 | Luvema (2x); Lu-B3 (2x); 67x78 (4x); Kader SPV 12 (F); 68x78; STOLPDETAIL | 15 17 29 67 |
| 20-004 | 20-004 | -25363, 3791 |  |  |
| 20-005 | 20-005 | -24973, 3791 |  |  |
| 20-006 | 20-006 | -24583, 3791 |  |  |
| 20-007 | 20-007 | -24193, 3791 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (5x); STOLPDETAIL | 4 15 17 21 57 |
| 20-008 | 20-008 | -23803, 3791 |  |  |
| 20-009 | 20-009 | -23413, 3791 | Luvema (2x); Lu-N2 (2x); Kader SPV 12 (F); 56x78 (5x); STOLPDETAIL | 4 15 17 21 57 |
| 39-003 | 41-003 | -30068, 2357 |  |  |
| 39-003 | 41-003 | -30068, 1794 |  |  |
| 41-002 | 41-002 | -30483, 1230 |  |  |
| 41-001 | 41-001 | -30068, 1230 | Manchet | 8 10 16.7 17 19 27.3 67 90 67 114 |
| 41-001 | 44-001 | -29571, 1230 | Manchet | 8 10 16.7 17 19 27.3 67 |
| 52-005 | 52-005 | -30060, 437 |  |  |
| 50-001 | 50-001 | -30126, -1117 |  |  |
| 51-006 | 51-006 | -30119, -1787 |  |  |
