# Open Frame Studio koppelen aan een lokale client

Ga in de desktopapp naar **Bestand → API / MCP**. Standaard staat de server bij het starten uit. Kies een vrije poort en klik op **Koppeling starten**. Standaard kun je alleen lezen. Met de extra optie voor bediening kan een client ook een bestaand kozijn selecteren en in 2D of 3D tonen.

Kies **MCP** voor een JSON-configuratie met Streamable HTTP, **Codex** voor een TOML-fragment of **PowerShell** voor een directe projectcontrole. Klik op **Configuratie kopiëren**. Bij een tijdelijke koppeling bevat de configuratie de sleutel voor deze sessie. Bewaar deze buiten versiebeheer en deel hem alleen met een vertrouwde lokale client. Sluit het dialoogvenster om verder te werken. De indicator in de titelbalk opent het venster opnieuw.

De client ziet ook niet-opgeslagen wijzigingen. Bij wisselen van project of afsluiten vervalt de toegang. Bij een tijdelijke koppeling moet je na **Koppeling stoppen** en opnieuw starten de sleutel in de client vernieuwen. Je kunt **Kozijnen aanmaken en wijzigen** en **IFC opslaan** afzonderlijk inschakelen. Een gekoppelde client voert toegestane opdrachten direct uit zodra het venster is gesloten. Laat bewerken uit bij onbetrouwbare clients. De wijzigingen komen in het actieve project. Sla het project zelf op als je ze wilt behouden. De client kan geen ander project openen en geen projectbestand overschrijven.

## Automatisch opnieuw verbinden met Codex op Windows

1. Sla het project lokaal op als `.ofs`. Kies onder **Bestand → API / MCP** de gewenste rechten en **Dit project en de gekozen rechten onthouden voor Codex**. Start de koppeling.
2. Kies **Codex** en vervang de bestaande registratie van `open_frame_studio` eenmalig door de getoonde configuratie. Deze gebruikt het pad van de app en `--codex-mcp`. Herstart de Codex-client om de gewijzigde configuratie in te lezen.
3. Bij een volgende start opent de desktopapp het onthouden bestand. Alleen bij hetzelfde pad en project-ID krijgt Codex de gekozen rechten terug. Bij verplaatsen van de app moet ook het pad in Codex worden bijgewerkt.

Windows beveiligt het profiel en de wisselende sessiesleutel met DPAPI voor de huidige gebruiker. Lokale processen onder hetzelfde account kunnen die gegevens ontsleutelen. De Codex-configuratie bevat geen sleutel. Gewone HTTP-clients hebben na een herstart een nieuwe sleutel nodig. Bij een gesloten app zijn projectopdrachten niet beschikbaar. Gebruik **Stoppen en koppeling vergeten** om de automatische start uit te schakelen en het profiel te wissen.

## HTTP gebruiken

De standaardbasis is `http://127.0.0.1:19762`. Gebruik bij elke aanvraag de header `Authorization: Bearer <sessiesleutel>`. Alleen verkeer via de lokale computer wordt geaccepteerd. Aanvragen met een Origin-header worden geweigerd. Gebruik een lokale applicatie of script.

- `GET /api/tools` geeft de toegestane functies en hun JSON-schema’s.
- `POST /api/<functienaam>` verwacht een JSON-object met de argumenten. Stuur voor een functie zonder argumenten een leeg object.
- `POST /mcp` accepteert stateless JSON-RPC voor initialize, ping, tools/list en tools/call. Notificaties krijgen HTTP 202. Er is geen SSE-abonnement.

| Functie | Argumenten | Resultaat |
|---|---|---|
| frame_stand | Geen | Actief project, selectie, wijzigingsstatus, aantallen merken en exemplaren |
| frame_kozijnen | Optioneel query, offset, limit (1–50) | Merken, ID's, aantallen en maten |
| frame_kozijn | Optioneel id | Profiel, raster en vakgegevens van het merk of de selectie |
| frame_oppervlakte | Optioneel id | Bruto rechthoekige oppervlakte per ontwerp en totaal inclusief exemplaren |
| frame_plaatsingen | Optioneel id, offset | Maximaal 50 IFC-plaatsingen, coördinaten in mm en oriëntatie in graden |
| frame_toon | id en optioneel view (2d of 3d) | Alleen bij ingeschakelde bediening, sluit eerst dialoogvensters |
| frame_aanmaken | mark, widthMm, heightMm en optionele eigenschappen | Nieuw merk met ID |
| frame_wijzigen | id en gewijzigde eigenschappen | Wijzigt dit merk. Bij meerdere exemplaren is ook applyToAll nodig |
| frame_export_ifc | Optioneel ids met merk-ID’s | Nieuw IFC-onderdelenbestand in Downloads/Open Frame Studio, pad en aantallen |

### Voorbeeld met PowerShell

Klik op **Sleutel kopiëren** en voer in PowerShell de volgende regels uit. Pas de poort aan als je een andere hebt ingesteld.

```powershell
$api = 'http://127.0.0.1:19762/api'
$headers = @{ Authorization = "Bearer $(Get-Clipboard -Raw)" }
Invoke-RestMethod -Uri "$api/tools" -Headers $headers
$merken = Invoke-RestMethod -Method Post -Uri "$api/frame_kozijnen" -Headers $headers -ContentType application/json -Body '{}'
$merken.items
if ($merken.items.Count) {
    $body = @{ id = $merken.items[0].id } | ConvertTo-Json
    Invoke-RestMethod -Method Post -Uri "$api/frame_plaatsingen" -Headers $headers -ContentType application/json -Body $body
}
```

De [aparte stdio-server](../packaging/mcp/README.md) blijft beschikbaar voor clients die alleen een opgeslagen project willen lezen.

### Een kozijn aanmaken, wijzigen en exporteren

Gebruik de variabelen uit het vorige voorbeeld en zet bewerken en IFC-export aan bij het starten. Dezelfde argumenten werken in MCP via tools/call. De maten zijn hele millimeters. De positie is in mm, de rotatie in graden. Zonder plaatsing krijgt het kozijn de oorsprong als positie.

```powershell
function Invoke-FrameTool($Tool, $Arguments) {
    Invoke-RestMethod -Method Post -Uri "$api/$Tool" -Headers $headers -ContentType application/json -Body ($Arguments | ConvertTo-Json -Depth 8)
}
$nieuw = Invoke-FrameTool frame_aanmaken @{
    mark = 'API-01'
    template = 'single_turn_tilt'
    widthMm = 1150
    heightMm = 1500
    placement = @{ xMm = 15000; yMm = 3500; zMm = 900; orientationDegrees = 90 }
}
Invoke-FrameTool frame_wijzigen @{
    id = $nieuw.id
    widthMm = 1250
    colorInside = 'RAL9016'
    cells = @(@{ index = 0; panelType = 'turn_tilt'; openingDirection = 'left' })
}
Invoke-FrameTool frame_export_ifc @{ ids = @($nieuw.id) }
Invoke-FrameTool frame_export_ifc @{}
```

Via `frame_wijzigen` kun je merk, naam, afmetingen, binnen- of buitenkozijn, kleuren en rastervakken wijzigen. Vaknummers beginnen bij nul. Vrije vakindelingen bewerk je in de editor. Bij een gedeeld merk geldt de wijziging voor alle exemplaren en vereist de opdracht `applyToAll = $true`. Koppel voor een individuele aanpassing eerst het bewuste exemplaar los in IFC-selectie.

Een lege selectie wordt geweigerd. Laat het veld `ids` weg voor het volledige kozijnproject. Een selectie omvat alle plaatsingen van de gekozen merken. Er wordt altijd een nieuw bestand aangemaakt, zonder het gebouwmodel. Bij een time-out controleer je eerst het project of de uitvoermap voordat je een opdracht herhaalt.
