# Prompt: feedbackknop zonder GitHub-account in een andere OpenAEC-app

Geef onderstaande prompt aan een tool of Claude-sessie die in een andere app de feedbackknop moet
inbouwen. Hij is afgeleid van de implementatie in Open Frame Studio (v2026.48.5/.6) en van Open BIM
Suite. Open Frame Studio is zelf de Svelte-referentie.

Let op bij gebruik: de lijst met geregistreerde app-id's komt uit het script van de website
(`shared/feedback.js`) en kan achterlopen op wat er in Open Feedback Studio staat. De prompt zegt
daarom dat een ontbrekend id eerst geregistreerd moet worden.

````text
Bouw in deze app een in-app feedbackknop die NIET naar github.com/.../issues/new linkt, maar
rechtstreeks verstuurt via Open Feedback Studio, de centrale OpenAEC-feedbackservice. De gebruiker
heeft dan geen GitHub-account nodig: de service maakt zelf het GitHub-issue aan.

## Contract van de service
POST https://open-feedback-studio.pages.dev/api/feedback   (Content-Type: application/json)
{
  "app": "<app-id>",              // verplicht, moet in de service geregistreerd zijn
  "category": "bug|feature|general",
  "message": "<10 t/m 5000 tekens>",
  "appVersion": "<versie van deze app>",
  "email": "...",                 // optioneel, komt NIET in het openbare issue
  "fullname": "...",              // optioneel
  "sentiment": "Frustrated|Neutral|Happy"   // optioneel
}
Antwoord 200 { "success": true, "githubIssueUrl": "https://github.com/..." }  (link kan ontbreken)
Fouten: 400 afgewezen (bijv. tekst te kort), 409 dubbele melding, 429 te veel meldingen (uurlimiet).
Privé-apps ("team"/"private") gebruiken /api/private-feedback i.p.v. /api/feedback.
De service staat CORS toe (allow-origin *), een rechtstreekse fetch vanuit de app volstaat; een eigen
proxy of backend is niet nodig.

## Eerst doen
1. Controleer of het app-id al geregistreerd is in Open Feedback Studio (tabel app_repos: app-id ->
   GitHub-repo + zichtbaarheid public/team/private). Bekende ids: open-frame-studio, open-pdf-studio,
   open-planner-studio, open-calc-studio, open-geotechniek-studio, monty-ifc-viewer, open-3d-viewer
   (team), enz. Volledige lijst: OpenAEC-Foundation/website, bestand shared/feedback.js (APPS). Staat
   jouw app er niet in, laat dat dan eerst registreren (de GitHub-app van de service heeft
   issue-rechten op de repo nodig). Verzin nooit zelf een app-id.
2. Bepaal of de repo publiek is. Dan wordt de melding een OPENBAAR issue en moet het dialoog dat vooraf
   zeggen. Bij een privé-repo/team-app zeg je dat het naar het team gaat en niet openbaar is.

## Wat het dialoog moet doen
- Knop met icoon + "Feedback" in de titelbalk/menu die het dialoog opent (niet meer de GitHub-link).
- Velden: soort melding (fout / idee / vraag of opmerking), tekst (teller, 10-5000 tekens), optioneel
  e-mailadres ("alleen als je een reactie wilt"), optioneel naam, optioneel "Hoe bevalt het?"
  (Frustrated/Neutral/Happy).
- Toon vooraf wat er meegaat: alleen wat de gebruiker invult + appversie (+ eventueel platform/taal).
  Stuur nooit projectdata, bestandsinhoud, paden of gebruikersnamen mee. Zeg dat expliciet in het dialoog.
- Zeg bij een publieke repo: "Je melding wordt een openbaar issue op GitHub in <repo>. Zet er niets in dat
  je niet wilt delen. Je e-mailadres komt niet in het issue. Je hebt geen GitHub-account nodig." Beweer
  niets over de zichtbaarheid van de naam, want dat is niet geverifieerd: schrijf "kan bij de melding
  getoond worden".
- Valideer client-side (lengte, e-mailnotatie als ingevuld), knop uit tot geldig, voorkom dubbel klikken.
- Na succes: bedankt-scherm; toon "Bekijk op GitHub" ALLEEN als de teruggegeven URL met
  https://github.com/ begint, anders de melding "de makers zien je melding in hun overzicht".
- Eigen, duidelijke foutmelding per status (429/409/400/netwerk); de ingevulde tekst blijft staan.
- Dialoog sluit met Esc, is toetsenbord- en schermlezerbruikbaar (role/aria, focus), volgt thema
  (incl. high-contrast) en is vertaald in alle talen die de app al heeft.

## Technische punten
- Desktop-apps met strikte CSP (Tauri e.d.): voeg https://open-feedback-studio.pages.dev toe aan
  connect-src. Zonder dit faalt de fetch stil.
- Web-/SuperCloud-/platformbuilds met `default-src 'none'`: laat de knop daar weg of voeg het domein
  bewust toe; beslis dat expliciet.
- Houd de logica (validatie, payload bouwen, verzenden, statusmapping) los van de UI in een kleine
  module zonder UI-afhankelijkheden, zodat die met unit-tests te dekken is. De functie mag nooit
  throwen; geef { ok, issueUrl } of { ok:false, reason }.
- Voor Rust-apps (iced/egui): gebruik een blocking HTTP-client op een thread (zoals Open BIM Suite met
  ureq), 20 s timeout, user-agent met appnaam+versie.

## Referentie-implementaties (lees ze, kopieer niet blind)
- Open Frame Studio (Svelte): ui/src/lib/feedback.js, ui/src/lib/feedback.test.js,
  ui/src/components/shell/FeedbackDialog.svelte
- Open BIM Suite (Rust/iced): src/shell.rs, zoek op FEEDBACK_URL / send_feedback
- Website (vanilla JS): shared/feedback.js, docs/feedback.md
- NIET kopiëren: de FeedbackDialog.tsx uit Open Baken Studio / OpenAEC-style-book. Die opent nog een
  vooringevulde github.com/issues/new in de browser en vereist dus wél een account.

## Testen
- Unit-tests voor validatie, payload (alleen ingevulde velden; e-mail nooit in de berichttekst),
  succes met en zonder issue-URL, een issue-URL buiten github.com, en 400/409/429/netwerkfout.
- In de browser/app: loop het dialoog door met een nagebootste fetch. Verstuur tijdens het testen GEEN
  echte melding, want bij een publieke repo ontstaat dan een echt openbaar issue. Doe één echte
  testmelding pas na akkoord van de eigenaar van de repo.
- Controleer dat er geen console-fouten zijn en dat de CSP de aanroep toelaat (desktopbuild).

Lever op: de wijzigingen, een korte lijst van wat je getest hebt en wat niet, en de vraag of er een
echte testmelding verstuurd mag worden.
````
