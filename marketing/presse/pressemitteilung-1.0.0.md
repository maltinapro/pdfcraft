**PRESSEMITTEILUNG**
Zur sofortigen Veröffentlichung · Düsseldorf, ⟦Versanddatum⟧

# Rechnung über eine Unzufriedenheit: digitalrechnung.jetzt erscheint in Version 1.0.0

**Freie Software aus Düsseldorf erstellt E-Rechnungen ohne Benutzerkonto und speichert keine Rechnungsdaten auf dem Server – pünktlich zur nächsten Stufe der E-Rechnungspflicht**

Düsseldorf. Zum 1. Januar 2027 wird es für viele Unternehmen ernst: Wer im Vorjahr mehr als 800.000 Euro umgesetzt hat, muss inländischen Geschäftskunden in der Regel elektronische Rechnungen ausstellen. Ein Jahr später gilt das grundsätzlich auch für kleinere Betriebe. Neun Tage vor dem Stichtag hat die Düsseldorfer maltina.pro UG (haftungsbeschränkt) Version 1.0.0 von digitalrechnung.jetzt veröffentlicht. Die Web-App erstellt E-Rechnungen in den Formaten ZUGFeRD und XRechnung. Sie ist Open Source und lässt sich sofort im Browser nutzen oder auf dem eigenen Server betreiben.

Wie es dazu kam, erzählt sich am besten in der Form, um die es geht: als Rechnung.

## Position 1: eine Unzufriedenheit

Maltina Basse suchte eine Lösung für digitale Rechnungen und war mit den vorhandenen Angeboten unzufrieden. Also begann die Software-Entwicklerin im März 2026, selbst eine zu bauen. Neun Monate später ist daraus ein fertiges Produkt geworden und aus der Entwicklerin eine Unternehmerin.

⟦ZITATVORSCHLAG, bitte freigeben oder ändern:⟧
„Jedes Unternehmen muss Rechnungen schreiben. Dafür sollte niemand seine Kundendaten aus der Hand geben müssen“, sagt Maltina Basse, Gründerin von maltina.pro. „Für elektronische Rechnungen brauchen wir digital souveräne Lösungen: Software, die man prüfen, mitnehmen und selbst betreiben kann.“

## Position 2: ein Server, der vergisst

digitalrechnung.jetzt kennt keine Benutzerkonten und setzt keine Tracking-Dienste ein. Kundenliste, Artikel und Belege liegen im Browser der Nutzerinnen und Nutzer. Der Server erhält die Rechnungsdaten nur, um daraus das PDF zu erzeugen, und speichert sie nicht.

Sparsam ist auch die Technik: Das Backend ist in Rust geschrieben, das Layout übernimmt das Satzsystem Typst. Eine Rechnung mit drei Positionen braucht im Benchmark des Projekts rund zehn Millisekunden Rechenzeit.

Bedient wird die App dort, wo man es erwartet: auf dem Papier. Ein Klick in die Vorschau öffnet die passenden Felder, fehlende Pflichtangaben meldet die App beim Ausfüllen. Neben Rechnungen entstehen so auch Stornorechnungen, Angebote, Auftragsbestätigungen, Lieferscheine und Briefe.

## Position 3: künstliche Intelligenz, menschlich geprüft

Entstanden ist die Software mit Hilfe von KI, allerdings nach festen Regeln. Am Anfang standen dokumentierte Anforderungen, Spezifikation und Architektur. Danach teilte Basse das Projekt in Phasen und kleine Arbeitsschritte auf. Jeden Schritt hat sie selbst getestet, geprüft und im Code-Review abgenommen. Zusätzlich laufen bei jeder Änderung automatische Tests, darunter die Prüfung von Beispielrechnungen mit dem Open-Source-Validator Mustang. Der Fahrplan und der gesamte Quellcode sind öffentlich auf GitHub nachzulesen.

⟦ZITATVORSCHLAG, bitte freigeben oder ändern:⟧
„Die KI schreibt schnell. Was gebaut wird und ob es gut genug ist, entscheide ich“, sagt Basse. „So macht mir Softwareentwicklung wieder richtig viel Spaß. So viel, dass ich ein Unternehmen gegründet habe.“

⟦PLATZHALTER ZWEITE STIMME: echtes Zitat mit Name, Beruf/Firma und schriftlicher Freigabe einsetzen, sonst diesen Absatz löschen.⟧

## Zahlbar: sofort oder gar nicht

Ausprobieren ist kostenlos, die PDFs tragen dann das Wasserzeichen „Entwurf“. Für den echten Einsatz genügt ein Zugangsschlüssel, der online gekauft wird und ohne Registrierung funktioniert. Wer lieber unabhängig bleibt, betreibt die Software selbst: Sie steht unter der MIT-Lizenz und lässt sich mit Docker auf eigenen Servern installieren.

## Nächste Rechnung: die Buchhaltung

Das nächste Projekt ist bereits in Arbeit. FediFinance soll eine Buchhaltungssoftware werden, bei der jedes Unternehmen seinen eigenen Server betreibt. Belege wandern über das offene Protokoll ActivityPub direkt von Firma zu Firma, dezentral wie beim sozialen Netzwerk Mastodon. Die Software ist noch nicht verfügbar, ihre Entwicklung lässt sich ebenfalls auf GitHub verfolgen.

## Über maltina.pro

Die maltina.pro UG (haftungsbeschränkt) ist ein Software-Unternehmen aus Düsseldorf, gegründet von der Software-Entwicklerin Maltina Basse. Seine Mission: freie Software für die digitale Unabhängigkeit. Das erste Produkt ist digitalrechnung.jetzt, dessen Quellcode unter dem Projektnamen PDFCraft veröffentlicht wird. Mit FediFinance entsteht eine föderierte Buchhaltungssoftware.

**Links**
- Produkt: https://digitalrechnung.jetzt/
- Unternehmen: https://maltina.pro/
- Quellcode: https://github.com/maltinapro/pdfcraft
- FediFinance: https://github.com/maltinapro/fedi-finance

**Pressekontakt**
Maltina Basse
maltina.pro UG (haftungsbeschränkt)
Erkrather Str. 401, 40231 Düsseldorf
hello@maltina.pro · ⟦Telefonnummer für Rückfragen⟧

Bildmaterial: ⟦Porträt, Screenshot der App, Logo – Anhang oder Download-Link⟧
