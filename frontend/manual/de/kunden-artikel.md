---
title: Kunden und Artikel
description: Kunden und Artikel speichern, in Belege einfügen und aus bereits erstellten Belegen übernehmen.
slug: kunden-artikel
counterpart: customers-articles
order: 8
updated: 2026-12-14
---

Schreiben Sie oft an dieselben Kunden? Verkaufen Sie oft dieselben Leistungen? Dann speichern Sie sie einmal. Danach fügen Sie sie in jeden Beleg mit einem Klick ein.

## Die Seite „Kunden & Artikel“ {#customers-articles-page}

Tippen Sie unten in der Navigation auf „Kunden“. Die Seite heißt „Kunden & Artikel“. Oben wechseln Sie zwischen „Kunden“ und „Artikel“. Die Zahl in Klammern zeigt, wie viele Einträge gespeichert sind.

Über jeder Liste steht ein Suchfeld. Damit finden Sie einen Eintrag schnell wieder.

Sie können bis zu 1.000 Kunden und 1.000 Artikel speichern.

## Kunden {#customers-articles-customers}

Ein Kunde ist ein gespeicherter Empfänger. Er enthält dieselben Angaben wie der Schritt „Empfänger“ im Editor.

### Einen neuen Kunden anlegen {#customers-articles-new-customer}

1. Wählen Sie oben „Kunden“.
2. Tippen Sie auf „Neuer Kunde“.
3. Füllen Sie die Felder aus. Nur der „Name“ ist Pflicht.
4. Tippen Sie auf „Speichern“.

Diese Felder gibt es:

- „Name“
- „Straße / Hausnummer“
- „PLZ / Ort“
- „Land“
- „E-Mail“
- „USt-IdNr.“: die Umsatzsteuer-Identifikationsnummer Ihres Kunden, nur bei Geschäftskunden. Mehr dazu im Abschnitt [USt-IdNr. des Kunden](topic:customer-vat-id).
- „Leitweg-ID / Käuferreferenz“: nur bei Behörden nötig. Mehr dazu im Abschnitt [Leitweg-ID](topic:leitweg-id).

### Einen Kunden im Beleg einfügen {#customers-articles-choose-recipient}

1. Öffnen Sie im Editor den Schritt „Empfänger“.
2. Tippen Sie auf „Gespeicherten Empfänger wählen …“.
3. Suchen Sie den Kunden und tippen Sie ihn an.

Die App ersetzt dann alle Felder des Empfängers durch die gespeicherten Angaben. Die Auswahl zeigt höchstens 30 Treffer. Bei mehr Kunden grenzen Sie die Suche ein.

### Einen Empfänger direkt speichern {#customers-articles-save-recipient}

Sie können einen Kunden auch direkt im Editor speichern. Tragen Sie den Empfänger ein und tippen Sie auf „Empfänger speichern“.

Die App erkennt einen Kunden an Name, Straße und Ort. Gibt es schon einen Kunden mit genau diesen drei Angaben, aktualisiert die App ihn. Sie meldet dann „Empfänger aktualisiert.“. Sonst legt sie einen neuen Kunden an und meldet „Empfänger gespeichert.“.

## Artikel {#customers-articles-articles}

Ein Artikel ist eine gespeicherte Position. Das kann eine Ware sein oder eine Leistung, zum Beispiel „Beratung“ pro Stunde.

### Einen neuen Artikel anlegen {#customers-articles-new-article}

1. Wählen Sie oben „Artikel“.
2. Tippen Sie auf „Neuer Artikel“.
3. Füllen Sie die Felder aus.
4. Tippen Sie auf „Speichern“.

Diese Felder gibt es:

- „Beschreibung“: Pflicht
- „Einheit“: zum Beispiel Stück, Stunden, Tage, Monate, Jahre, Pauschal, kg, m, km, m² oder Liter
- „Einzelpreis (netto)“: der Preis ohne Umsatzsteuer
- „USt.“: 19 %, 7 % oder „0 % (steuerbefreit)“

Welcher Steuersatz passt, erklärt der Abschnitt [Steuersätze](topic:vat-per-item).

### Einen Artikel im Beleg einfügen {#customers-articles-pick-article}

1. Öffnen Sie im Editor den Schritt „Positionen“.
2. Tippen Sie auf „+ Artikel aus Liste“.
3. Suchen Sie den Artikel und tippen Sie ihn an.

Die App hängt eine neue Position an. Bestehende Positionen überschreibt sie nie. Die Menge ist zuerst 1. Passen Sie sie danach an.

Im Lieferschein übernimmt die App nur Beschreibung und Einheit. Ein Lieferschein hat keine Preise.

Ein Artikel merkt sich nur den Steuersatz. Bei 0 % gibt es im Beleg mehrere Möglichkeiten, zum Beispiel steuerfrei oder Reverse Charge. Prüfen Sie deshalb nach dem Einfügen die Auswahl bei „USt.“. Mehr dazu im Kapitel [Umsatzsteuer](chapter:umsatzsteuer).

### Eine Position als Artikel speichern {#customers-articles-save-article}

Unter jeder Position mit Preis steht „Als Artikel speichern“. Tippen Sie darauf. Die App speichert die Position als Artikel.

Die App erkennt einen Artikel an Beschreibung, Einheit und Steuersatz. Gibt es schon einen Artikel mit genau diesen drei Angaben, aktualisiert die App seinen Preis.

Beispiel: Sie haben den Artikel „Beratung“, Stunden, 19 %, 80,00 €. Ab Juli verlangen Sie 90,00 €. Tragen Sie in einer Position „Beratung“, Stunden, 19 % und 90,00 € ein. Tippen Sie auf „Als Artikel speichern“. Der Artikel kostet ab jetzt 90,00 €.

## Bearbeiten und löschen {#customers-articles-edit}

Jeder Eintrag hat ein Menü mit „Bearbeiten“ und „Löschen“.

Ändern oder löschen Sie einen Kunden oder Artikel, bleiben Ihre fertigen Belege unverändert. Auch ein offener Entwurf ändert sich nicht. Die App nutzt die neuen Angaben erst, wenn Sie den Eintrag wieder einfügen.

## Aus fertigen Belegen übernehmen {#customers-articles-import}

Haben Sie schon Belege erstellt? Dann können Sie Kunden und Artikel daraus übernehmen. Tippen Sie auf der Seite „Kunden & Artikel“ auf „Aus … Belegen übernehmen“. Statt der Punkte steht dort die Zahl Ihrer Belege.

Das macht die App:

- Sie übernimmt die Empfänger aller Belege als Kunden.
- Sie übernimmt Positionen als Artikel, aber nur aus Belegen mit Preisen. Lieferscheine und Briefe zählen nicht.
- Kommt ein Artikel mehrmals vor, nimmt sie den Preis aus dem neuesten Beleg.
- Bereits gespeicherte Kunden und Artikel bleiben, wie sie sind. Die App ergänzt nur, was fehlt.

Am Ende meldet die App, wie viele Empfänger und Artikel sie übernommen hat. Sie können die Übernahme gefahrlos wiederholen. Findet die App nichts Neues, meldet sie „Keine neuen Empfänger oder Artikel in den Belegen gefunden.“.

## Wo die Daten liegen {#customers-articles-storage}

Kunden und Artikel liegen nur in diesem Browser. Unsere Server speichern sie nicht.

Kunden und Artikel sind Teil der Sicherung. Spielen Sie eine Sicherung wieder ein, ergänzt die App fehlende Kunden und Artikel. Bereits vorhandene Einträge bleiben dabei, wie sie sind. Mehr dazu im Kapitel [Sicherung und Aufbewahrung](chapter:sicherung-aufbewahrung).
