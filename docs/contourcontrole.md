# Contourcontrole in Open Frame Studio

Via **Project → Contourcontrole** kies je een merk en een horizontale of verticale snede. In het buitenaanzicht staat de snijlijn in oranje. De maten zijn in mm. De geometrie komt uit de Rust-berekening voor de contouren van het IFC-onderdelenmodel. De rechthoekige standaardexport kan de onderdelen anders opdelen.

## Profielen en ontwerp

- Kies een rand om de doorsnede uit de catalogus te bekijken. Controleer of de catalogusmaat overeenkomt met de toegepaste profielset.
- In de **Profieleditor** laadt **Profiel uit DXF / DWG** één gesloten vlakke polylijn van 3 tot 129 hoekpunten zonder boogsegmenten. Controleer laag, eenheid, oriëntatie en maat. Geef bij ontbrekende eenheden de factor in mm op. Een tekening in cm krijgt factor 10. De bewerking opent een nieuw houtprofiel. Controleer en vul zelf de functie, sponning en thermische gegevens in. Binnenkamers en bevestigingsdetails worden niet afgeleid uit de buitenlijn.
- Gebruik **Vorm** voor houten rasterkozijnen met vast glas zonder roeden en ornamenten. Stel de schouders van een vrije boog afzonderlijk in. De editor benadert de Bézierboog met 64 lijnsegmenten. Een cirkel vereist gelijke buitenmaten. De vormwijziging geldt voor alle exemplaren van het merk.

## Werkblad en revisie

- Selecteer een onderdeel voor een geïsoleerd aanzicht. De afdruk bevat het volledige aanzicht, de gekozen doorsnede en een loodrechte middensnede indien deze materiaal raken. Kies A3 of A4 en druk af op 100%. De contourdoorsnede toont materiaalvolumes zonder lokale sponningen, rubbers of freesdetails.
- Open in de desktopapp bij **IFC-revisie** achtereenvolgens het oorspronkelijke en het herziene IFC-bestand. De vergelijking gebruikt de selecteerbare samenstellingen en hun GlobalId. Nieuwe ID's verschijnen als nieuwe exemplaren. De controle gebruikt afgeronde maten, componentkenmerken, vakken, type, materiaal en plaatsing. De tolerantie voor verplaatsingen is 0,5 mm per as, voor verdraaiing 0,01 graad. Onmeetbare objecten blijven ter beoordeling zichtbaar. De controle vergelijkt geen afzonderlijke meshdriehoeken. Wijzigingen worden niet automatisch overgenomen.

## Artikelen en uitvoering

- Download het CSV-sjabloon. Vul per rol één artikel en leverancier in. Gebruik m² voor netto aanzicht, m voor alle randen inclusief gaten of st voor het aantal onderdelen. Open de CSV opnieuw na verlaten van het scherm. De projectexport groepeert op leverancier en telt herhaalde exemplaren mee. Bedragen zijn gebaseerd op ongeronde hoeveelheden. Dit is een materiaalraming zonder snijverlies, arbeid of btw.
- Zoek bij **Werkvloer** een merk, een unieke zaagstukcode of een IFC-GUID. Controleer het exemplaar voordat je minuten en bevindingen registreert. Sla daarna het project op. Na een ontwerpwijziging blijven eerdere registraties herkenbaar. Controleer bij een gewijzigde merkverdeling de toewijzing van exemplaren.
- Onder **Controle** staan contourafwijkingen, overlap op de gekozen snede en bestaande productie- en sponningcontroles. Overlap kan ook een bedoelde verbinding zijn. Er volgt geen automatische CNC-vrijgave of verklaring van conformiteit.

## Live API en MCP

Bij een actieve desktopkoppeling geeft `frame_controle` alleen-lezen informatie voor één kozijn-ID. Gebruik de ID uit `frame_kozijnen`. De optionele as x meet vanaf links en y vanaf boven. Zonder afstand wordt de middensnede gebruikt.

```json
{"name":"frame_controle","arguments":{"id":"<kozijn-id>","axis":"x","offsetMm":350}}
```

De uitvoer bevat maximaal 60 snijvlakken, 30 overlapparen en 30 contourmeldingen. Controleer de volledige tekening in de app. De tool geeft geen machinecommando's door.
