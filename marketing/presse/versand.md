# Versand der Pressemitteilung 1.0.0

## Vor dem Versand

- [ ] Alle Stellen mit `⟦…⟧` in `pressemitteilung-1.0.0.md` ausfüllen oder löschen.
- [ ] Beide Zitate von Maltina Basse freigeben oder umformulieren. Sie sind Vorschläge auf Basis der Stichpunkte, keine echten Aussagen.
- [ ] Position 1 konkreter machen: Was genau hat an den vorhandenen Lösungen gestört? Ein echtes Erlebnis in ein bis zwei Sätzen ist der stärkste Teil der Geschichte.
- [ ] Prüfen, ob „Jeden Schritt hat sie selbst getestet, geprüft und im Code-Review abgenommen“ so stimmt. Danach wird die Fachpresse fragen.
- [ ] Preis ergänzen, wenn er live so gilt: „Der Zugang kostet ab 2,90 Euro im Monat oder 24 Euro im Jahr.“ Die Werte stammen aus der Projektdokumentation, nicht aus dem Live-Shop.
- [ ] Zeitpunkt: möglichst vor dem 1. Januar 2027. Danach den ersten Satz ändern in: „Seit dem 1. Januar 2027 ist es für viele Unternehmen ernst“.
- [ ] Text direkt in die E-Mail kopieren, Bilder klein anhängen oder verlinken. Jede Redaktion einzeln anschreiben.

## Was wir nicht behaupten

| Nicht schreiben | Grund |
| --- | --- |
| „Local-First“ | Die Daten liegen zwar im Browser, das PDF entsteht aber auf dem Server. Technikredaktionen merken das. |
| „Daten verlassen nie den Browser“ | Gleicher Grund. Richtig: „Der Server speichert keine Rechnungsdaten.“ |
| „zertifiziert“, „rechtssicher“, „GoBD-konform“ | Es gibt kein Zertifikat, und das Belegarchiv im Browser ist kein GoBD-Archiv. |
| „alle Rechnungen mit Mustang geprüft“ | Automatisch geprüft wird ein fester Satz von Beispielrechnungen. |
| „10 ms pro PDF“ ohne Zusatz | Das ist der Benchmark der reinen Erzeugung. Auf dem Server dauert es insgesamt rund 100 ms. |

## Kontakte

| Medium | Adresse | Quelle |
| --- | --- | --- |
| heise online / c't | newstips@heise.de | heisegroup.de, Kontakt: „Ihre Pressemitteilung für unsere Redaktionen“ |
| Golem.de | press@golem.de | Impressum: „Pressemitteilungen“ |
| t3n | redaktion@t3n.de | t3n.de/presse: „Themenvorschläge, Artikelideen“ |
| Rheinische Post | redaktionssekretariat@rheinische-post.de | rheinischepostmediengruppe.de, Kontakt der Redaktion |
| DATEV magazin, Gründer-Newsletter | nicht geprüft | vor dem Versand im jeweiligen Impressum nachsehen |

## Anschreiben

### heise online / c't

**Betreff:** Open Source: E-Rechnungen mit Rust und Typst, digitalrechnung.jetzt 1.0.0

Guten Tag,

ab dem 1. Januar müssen die ersten Unternehmen E-Rechnungen ausstellen. Mit digitalrechnung.jetzt 1.0.0 gibt es dafür eine freie Lösung zum Selbsthosten (MIT-Lizenz).

Technisch interessant für Ihre Leserschaft: Ein Rust-Backend erzeugt das PDF/A-3 mit Typst und bettet das XML nach EN 16931 ein. Rechnungsdaten speichert der Server nicht, Belege und Kunden liegen im Browser. Eine REST-API mit OpenAPI-Beschreibung gibt es ebenfalls.

Die Pressemitteilung steht unten. Für technische Fragen oder einen Testzugang ohne Wasserzeichen melden Sie sich gern direkt bei mir.

Viele Grüße
Maltina Basse

### Golem.de

**Betreff:** Mit KI gebaut, von Hand geprüft: freie E-Rechnungs-Software erscheint in Version 1.0.0

Guten Tag,

in neun Monaten vom ersten Commit zur Version 1.0.0, mit KI und ohne Blindflug: So ist digitalrechnung.jetzt entstanden, eine freie Web-App für ZUGFeRD- und XRechnung-Dateien.

Der Weg ist öffentlich nachvollziehbar: Anforderungen, Architektur, Fahrplan und Code liegen auf GitHub. Gern erzähle ich, was bei der Arbeit mit KI funktioniert hat und wo ich eingreifen musste.

Die Pressemitteilung steht unten.

Viele Grüße
Maltina Basse

### t3n

**Betreff:** Themenvorschlag: Wie KI eine Entwicklerin zur Gründerin machte

Guten Tag,

ich war mit den vorhandenen Lösungen für digitale Rechnungen unzufrieden und habe mit Hilfe von KI eine eigene gebaut. Daraus ist ein Unternehmen geworden, die maltina.pro UG in Düsseldorf.

Mein Themenvorschlag: Was braucht es, damit aus KI-gestütztem Programmieren ein Produkt wird, für das man geradesteht? Bei mir waren es Dokumentation vor Code, kleine Schritte und eigene Prüfung. Ich berichte gern im Interview oder als Gastbeitrag.

Die Pressemitteilung steht unten.

Viele Grüße
Maltina Basse

### Rheinische Post

**Betreff:** Düsseldorfer Gründerin bringt Software für die E-Rechnungspflicht heraus

Guten Tag,

ab dem 1. Januar müssen die ersten Betriebe ihren Geschäftskunden elektronische Rechnungen ausstellen, ab 2028 grundsätzlich auch die kleineren. Aus Düsseldorf kommt dafür jetzt eine einfache Lösung: digitalrechnung.jetzt läuft im Browser, braucht kein Benutzerkonto und speichert keine Rechnungsdaten auf dem Server.

Entwickelt habe ich die Software selbst und dafür in Düsseldorf die maltina.pro UG gegründet. Gern zeige ich Ihnen vor Ort, wie eine E-Rechnung entsteht, und erkläre, was sich für Handwerk, Läden und Selbstständige ändert.

Die Pressemitteilung steht unten.

Viele Grüße
Maltina Basse

### Fachportale für Steuern, Buchhaltung und KMU

**Betreff:** E-Rechnungspflicht 2027: freie Software für ZUGFeRD und XRechnung

Guten Tag,

ab dem 1. Januar 2027 gilt die Ausstellungspflicht für Unternehmen mit mehr als 800.000 Euro Vorjahresumsatz, ab 2028 grundsätzlich auch für kleinere. Für Betriebe ohne eigenes Rechnungsprogramm gibt es jetzt digitalrechnung.jetzt: Rechnung im Browser ausfüllen, ZUGFeRD- oder XRechnung-Datei herunterladen.

Empfangene E-Rechnungen lassen sich dort ebenfalls lesbar anzeigen. Die Datei bleibt dabei im Browser.

Die Pressemitteilung steht unten.

Viele Grüße
Maltina Basse

## Fragen für die zweite Stimme

Geeignet sind Menschen, die die App wirklich benutzt haben, zum Beispiel Selbstständige, ein Handwerksbetrieb oder jemand aus einer Steuerkanzlei. Zwei bis drei Antworten reichen für ein Zitat:

1. Wie haben Sie Ihre Rechnungen bisher geschrieben, und was hat daran genervt?
2. Was war beim ersten Ausprobieren anders als erwartet?
3. Wem würden Sie digitalrechnung.jetzt empfehlen und warum?

Das fertige Zitat mit Name, Beruf und Firma schriftlich freigeben lassen. Wer mit maltina.pro verbunden ist, sollte im Text so vorgestellt werden.

## Rust- und Typst-Communitys

Dort besser einen kurzen persönlichen Beitrag schreiben als die Pressemitteilung schicken. Bei Awesome-Listen zuerst die Beitragsregeln der Liste lesen und dann einen Pull Request stellen.

> **PDFCraft 1.0: e-invoices with Rust and Typst (MIT)**
>
> I was unhappy with the existing tools for digital invoices, so I built my own. PDFCraft renders business documents with Axum, minijinja and Typst and embeds the EN 16931 XML (ZUGFeRD/Factur-X, XRechnung) in a PDF/A-3 file. A three-item invoice takes about 10 ms to render in our benchmark. The server stores no invoice data, and you can host it yourself.
>
> I built it with the help of AI: documentation first, then small steps that I tested and reviewed myself. Feedback on the Typst templates and the Rust code is very welcome.
>
> Code: https://github.com/maltinapro/pdfcraft · Live: https://digitalrechnung.jetzt/
