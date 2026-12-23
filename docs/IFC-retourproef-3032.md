# Retourproef met drie houten binnenkozijnen

Het Revit-bronmodel is lokaal gebleven. Gebruik voor dezelfde proef een lege uitvoermap. Het Rust-voorbeeld verwacht het specifieke 3032-model met de drie Revit-merken 2224271, 2242252 en 2309118. De invoer is IFC4X3_ADD2 in millimeters. De selectie in het voorbeeld bestaat uit IfcDoor-objecten met Pset_DoorCommon.IsExternal op false.

```powershell
$bron = "D:/Project/3032_model R25.ifc"
$map = Join-Path $env:TEMP ("ofs-retour-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $map
cargo run --locked -p ofs-core --example ifc_return -- $bron $map
cargo run --locked -p ofs-core --example ifc_model_return -- $bron "$map/3032-proef.ifcx" "$map/gebouw-retour.ifc"
cargo run --locked -p ofs-core --example shape_exports -- "$map/Vormproef"
```

## Gebouwkopie vanuit de desktopapp

Open het gewijzigde project, kies **IFC-selectie → Naar export**, vink de geïmporteerde kozijnen aan en kies **Terugplaatsen in gebouwkopie**. Open de oorspronkelijke IFC en geef de kopie een nieuwe bestandsnaam. Herhaal deze stap steeds vanuit de oorspronkelijke IFC. De desktopapp en het voorbeeld ifc_model_return gebruiken dezelfde Rust-functie.

De functie verwerkt IFC4 en IFC4X3 in mm met per deur of raam één uniek type, een eigen Body in faceted Brep en een identieke lokale mapping zonder schaal of rotatie. De plaatsing van het kozijn in de wand mag wel gedraaid zijn. Gedeelde typen vereisen eerst een afzonderlijk type in Revit. De geometrie wordt horizontaal en in de diepte gecentreerd met behoud van de onderkant. De buitenmaten mogen het oorspronkelijke buitenwerk in breedte en hoogte niet overschrijden.

In de 3032-proef zijn drie IfcDoor-records en drie gekoppelde Body-records aangepast. De overige 620.800 oorspronkelijke records bleven gelijk. Nieuwe extrusies en OFS_Retour zijn toegevoegd. IfcOpenShell controleerde het schema, de maatvoering, de plaatsingen, de drie IfcRelDefinesByType-relaties, de typemappen, de wanden en de openingen.

De bestaande familienaam, typeparameters en hoeveelheden blijven brongegevens. Controleer ze vóór gebruik voor bestellingen of calculatie. De nieuwe buitenmaten staan op het exemplaar en in OFS_Retour. De gebouwkopie dient voor coördinatie. De functie schrijft geen RVT of RFA en toetst geen vrije doorgang, veiligheidsglas, brandwerendheid of maakbaarheid.

## Profielstudies

In de profieleditor openen de knoppen in Eigenschappen de betreffende pagina. Losse profielsets zijn te maken met een tijdelijk proefkozijn. Het voorbeeld gebruikt de materiaal- en sponningmaten uit de onderstaande bronnen. De contouren van de proefartikelen zijn schematisch. Met name afrondingen, afschuining, ventilatieopeningen, aanslag en beslag moeten vóór productie worden getoetst aan een vrijgegeven detail.

- [Renoraam buitendraaiend 57 mm](https://www.renoraam.nl/nl/buitendraaiend-raam-57-mm/g-3)
- [Renoraam draaikiep](https://www.renoraam.nl/index.php/nl/draaikiep-raam/g-5)
- [Belned glaslatten, blad 1](https://www.belned.nl/wp-content/uploads/2025/03/Belned-glaslatten-brochure.pdf)
- [KVT katern 12, met name 12.3 en 12.7](https://kvt-online.nl/het-eindproduct/12-beglazen-glasplaatsen-randvoorwaarden-en-aansluitingen/)

De modeluitvoer gebruikt benaderde contouren met rechte segmenten en extrusies. Ornamenten gebruiken bemonsterde lijnen uit de frontend. De onderdelenexport en typebibliotheek zijn bewust beperkter dan de modeluitvoer.
