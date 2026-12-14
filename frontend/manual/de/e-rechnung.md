---
title: E-Rechnung
description: Was eine E-Rechnung ist, wer sie ab wann ausstellen muss, ZUGFeRD oder XRechnung, Leitweg-ID und wie Sie empfangene E-Rechnungen prüfen.
slug: e-rechnung
counterpart: e-invoice
order: 5
updated: 2026-12-14
legal: true
review: true
---

Eine E-Rechnung ist mehr als ein PDF. Sie enthält die Rechnungsdaten in einem festen Datenformat. Ein Computer kann sie lesen, ohne dass jemand etwas abtippt. Dieses Kapitel erklärt, was das bedeutet, wer E-Rechnungen ausstellen muss und wie Sie sie mit digitalrechnung.jetzt erstellen und prüfen.

Die Finanzverwaltung erklärt die Regeln ausführlich im [BMF-Schreiben vom 15. Oktober 2025 zur Einführung der obligatorischen E-Rechnung](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/Umsatzsteuer-Anwendungserlass/2025-10-15-einfuehrung-obligatorische-e-rechnung.html). Dieses Kapitel fasst nur das Wichtigste zusammen.

## Was ist eine E-Rechnung? {#e-invoice-what-is}

#### Kurz gesagt

Eine E-Rechnung ist eine Rechnung in einem **strukturierten** Datenformat. Ein normales PDF, ein Foto oder ein Scan ist keine E-Rechnung, auch wenn Sie es per E-Mail schicken.

#### Das steht im Gesetz

> „Eine elektronische Rechnung ist eine Rechnung, die in einem strukturierten elektronischen Format ausgestellt, übermittelt und empfangen wird und eine elektronische Verarbeitung ermöglicht. Eine sonstige Rechnung ist eine Rechnung, die in einem anderen elektronischen Format oder auf Papier übermittelt wird.“
>
> <cite>[§ 14 Abs. 1 Satz 3 und 4 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), abgerufen am 14.12.2026</cite>

> „Das strukturierte elektronische Format einer elektronischen Rechnung
>
> 1\. muss der europäischen Norm für die elektronische Rechnungsstellung und der Liste der entsprechenden Syntaxen gemäß der Richtlinie 2014/55/EU des Europäischen Parlaments und des Rates vom 16. April 2014 über die elektronische Rechnungsstellung bei öffentlichen Aufträgen (ABl. L 133 vom 6.5.2014, S. 1) entsprechen oder
>
> 2\. kann zwischen Rechnungsaussteller und Rechnungsempfänger vereinbart werden. […]“
>
> <cite>[§ 14 Abs. 1 Satz 6 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Das Gesetz kennt zwei Arten von Rechnungen:

- **Elektronische Rechnung (E-Rechnung):** Die Daten stehen in einem festen Format. Jede Angabe hat ihren festen Platz, zum Beispiel „Rechnungsnummer“ oder „Nettobetrag“. Ein Buchhaltungsprogramm kann die Rechnung direkt einlesen.
- **Sonstige Rechnung:** alles andere. Dazu gehören Papierrechnungen und einfache PDF-Dateien.

Die „europäische Norm“ im Gesetz heißt **EN 16931**. Sie legt fest, welche Angaben eine E-Rechnung enthält und wie diese im Datenformat heißen. Sie können sich die Norm wie ein Formular vorstellen, das in ganz Europa gleich ist. Formate, die diese Norm erfüllen, sind zum Beispiel **ZUGFeRD** (auch **Factur-X** genannt) und **XRechnung**.

Ein Format wird in der Fachsprache „Syntax“ genannt. Die Daten selbst stehen in einer **XML-Datei**. XML ist ein Textformat für Computer. Menschen können es lesen, aber nur mühsam.

#### So geht es in digitalrechnung.jetzt

digitalrechnung.jetzt erstellt immer ein PDF zum Lesen. Auf Wunsch legt die App zusätzlich die XML-Datei in das PDF. Dann ist das PDF eine E-Rechnung nach EN 16931.

So schalten Sie das ein:

1. Öffnen Sie im Editor den Schritt „Absender & Aussehen“.
2. Öffnen Sie den Bereich „Logo & Aussehen“.
3. Setzen Sie unter „E-Rechnung“ den Haken bei „E-Rechnung (ZUGFeRD / Factur-X) einbetten“.
4. Wählen Sie das „Profil“. Mehr dazu unter [ZUGFeRD oder XRechnung](topic:einvoice-profile).

Die Einstellung gilt für Rechnungen und Stornorechnungen. Angebote, Lieferscheine und Briefe sind keine Rechnungen und bekommen keine XML-Datei.

In der Vorschau erscheint dann der Knopf „ZUGFeRD XML“. Damit sehen Sie die XML-Datei, die im PDF steckt.

#### Beispiel

Sie schicken eine Rechnung über 1.000,00 € netto zuzüglich 190,00 € Umsatzsteuer, also 1.190,00 €. Ihr Kunde öffnet das PDF und sieht eine ganz normale Rechnung. Sein Buchhaltungsprogramm liest dagegen die XML-Datei im PDF. Es übernimmt Rechnungsnummer, Datum, Beträge und Ihre Bankverbindung, ohne dass jemand tippt.

## Wer muss E-Rechnungen ausstellen und empfangen? {#e-invoice-obligation}

#### Kurz gesagt

Seit dem 1. Januar 2025 müssen alle Unternehmen in Deutschland E-Rechnungen **empfangen** können. Für das **Ausstellen** gibt es Übergangsfristen bis Ende 2026 und Ende 2027. Die Pflicht gilt nur für Rechnungen zwischen Unternehmen im Inland.

#### Das steht im Gesetz

> „In den folgenden Fällen ist er zur Ausstellung einer Rechnung innerhalb von sechs Monaten nach Ausführung der Leistung verpflichtet, wenn der Umsatz nicht nach § 4 Nummer 8 bis 29 steuerfrei ist:
>
> 1\. für eine Leistung an einen anderen Unternehmer für dessen Unternehmen; die Rechnung ist als elektronische Rechnung nach Absatz 1 Satz 3 und 6 auszustellen, wenn der leistende Unternehmer und der Leistungsempfänger im Inland oder in einem der in § 1 Absatz 3 bezeichneten Gebiete ansässig sind;
>
> […]“
>
> <cite>[§ 14 Abs. 2 Satz 2 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), abgerufen am 14.12.2026</cite>

> „(38) Abweichend von § 14 Absatz 1 und 2 kann eine Rechnung
>
> 1\. bis zum 31. Dezember 2026 für einen nach dem 31. Dezember 2024 und vor dem 1. Januar 2027 ausgeführten Umsatz auf Papier oder vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, übermittelt werden;
>
> 2\. bis zum 31. Dezember 2027 für einen nach dem 31. Dezember 2026 und vor dem 1. Januar 2028 ausgeführten Umsatz auf Papier oder vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, übermittelt werden, wenn der Gesamtumsatz (§ 19 Absatz 2) des die Rechnung ausstellenden Unternehmers im vorangegangenen Kalenderjahr nicht mehr als 800 000 Euro betragen hat;
>
> 3\. bis zum 31. Dezember 2027 für einen nach dem 31. Dezember 2026 und vor dem 1. Januar 2028 ausgeführten Umsatz vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, ausgestellt werden, wenn diese mittels elektronischem Datenaustausch (EDI) nach Artikel 2 der Empfehlung 94/820/EG der Kommission vom 19. Oktober 1994 über die rechtlichen Aspekte des elektronischen Datenaustausches (ABl. L 338 vom 28.12.1994, S. 98) übermittelt wird.
>
> […]“
>
> <cite>[§ 27 Abs. 38 UStG](https://www.gesetze-im-internet.de/ustg_1980/__27.html), abgerufen am 14.12.2026</cite>

> „Eine Rechnung nach Satz 1 kann abweichend von § 14 Absatz 2 Satz 2 des Gesetzes immer als sonstige Rechnung im Sinne von § 14 Absatz 1 Satz 4 des Gesetzes übermittelt werden.“
>
> <cite>[§ 33 Satz 4 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__33.html) (Kleinbetragsrechnungen) und gleichlautend [§ 34a UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__34a.html) (Kleinunternehmer), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

**Empfangen:** Seit dem 1. Januar 2025 müssen Sie E-Rechnungen annehmen können. Dafür genügt zum Beispiel ein E-Mail-Postfach. So erklärt es das BMF-Schreiben vom 15. Oktober 2025. Das gilt für alle Unternehmen, auch für Kleinunternehmer.

**Ausstellen:** Die Pflicht gilt, wenn **beide** Seiten Unternehmen mit Sitz in Deutschland sind. Für die Umstellung gibt es Fristen:

| Leistung ausgeführt | Was gilt |
| --- | --- |
| 2025 und 2026 | Papier oder einfaches PDF ist noch erlaubt. Ein PDF nur, wenn Ihr Kunde zustimmt. Sie müssen die Rechnung bis 31.12.2026 verschicken. |
| 2027 | Papier oder PDF nur noch, wenn Ihr Gesamtumsatz 2026 höchstens 800.000 € war. Verschicken bis 31.12.2027. Bestehende EDI-Verfahren sind noch erlaubt. |
| ab 2028 | E-Rechnung für alle Rechnungen an Unternehmen im Inland. |

Achtung: Die erste Frist endet am **31. Dezember 2026**. Es zählt, wann Sie die Rechnung übermitteln. Eine Leistung aus dem Dezember 2026, die Sie erst im Januar 2027 abrechnen, fällt nicht mehr unter Nummer 1. Fragen Sie Ihre Steuerberatung, wenn Sie das betrifft.

**Keine E-Rechnung nötig** ist in diesen Fällen:

- Ihr Kunde ist eine Privatperson.
- Ihr Kunde sitzt im Ausland.
- Der Gesamtbetrag der Rechnung ist höchstens 250 € (Kleinbetragsrechnung).
- Sie sind Kleinunternehmer nach § 19 UStG. Mehr dazu unter [Kleinunternehmer](topic:small-business).
- Die Leistung ist nach § 4 Nummer 8 bis 29 UStG steuerfrei, zum Beispiel viele Heilbehandlungen.

Eine E-Rechnung dürfen Sie in diesen Fällen trotzdem schicken. Eine elektronische Rechnung ohne Pflicht braucht aber die Zustimmung des Empfängers (§ 14 Abs. 1 Satz 5 UStG). Privatpersonen können ein ZUGFeRD-PDF wie ein normales PDF öffnen.

#### So geht es in digitalrechnung.jetzt

Schalten Sie „E-Rechnung (ZUGFeRD / Factur-X) einbetten“ ein. Dann ist Ihre Rechnung eine E-Rechnung, die Sie schon heute verschicken können. Sie müssen nicht bis 2027 oder 2028 warten.

digitalrechnung.jetzt **verschickt** keine Rechnungen. Sie laden das PDF herunter und schicken es selbst, zum Beispiel per E-Mail.

Empfangene E-Rechnungen können Sie mit „E-Rechnung prüfen“ lesen. Mehr dazu unter [Empfangene E-Rechnungen prüfen](topic:e-invoice-check).

#### Beispiel

Sie sind Grafikerin in Köln. Ihr Umsatz 2026 war 60.000 €. Sie sind keine Kleinunternehmerin. Ihre Kunden sind Firmen in Deutschland.

- Für Aufträge aus 2026 dürfen Sie noch ein normales PDF schicken, wenn der Kunde zustimmt. Die Rechnung muss bis 31.12.2026 raus.
- Für Aufträge aus 2027 dürfen Sie das auch noch, weil Ihr Umsatz 2026 unter 800.000 € lag.
- Für Aufträge ab 2028 müssen Sie E-Rechnungen schicken.

Wenn Sie die E-Rechnung schon jetzt einschalten, sind Sie für alle drei Fälle fertig.

#### Wann Sie nachfragen sollten

- Sie wissen nicht, ob Ihr Gesamtumsatz über 800.000 € lag.
- Sie rechnen eine Leistung aus 2026 erst 2027 ab.
- Sie oder Ihr Kunde haben einen Sitz oder eine Niederlassung im Ausland.
- Sie nutzen mit einem Kunden ein EDI-Verfahren.

## ZUGFeRD oder XRechnung? {#einvoice-profile}

#### Kurz gesagt

Wählen Sie im Zweifel **ZUGFeRD**. Das passt für Rechnungen an Unternehmen. Wählen Sie **XRechnung** nur, wenn Ihr Kunde eine Behörde ist oder ausdrücklich eine XRechnung verlangt.

#### Das steht im Gesetz

Das Umsatzsteuergesetz verlangt nur, dass die E-Rechnung der europäischen Norm entspricht (siehe [Was ist eine E-Rechnung?](topic:e-invoice-what-is)). Für Rechnungen an Behörden des Bundes gilt zusätzlich die E-Rechnungsverordnung:

> „Für die Ausstellung von elektronischen Rechnungen haben Rechnungssteller und Rechnungssender grundsätzlich den Datenaustauschstandard XRechnung vom 29. September 2017 (BAnz AT 10.10.2017 B1) in der jeweils aktuellen Fassung zu verwenden. Es kann auch ein anderer Datenaustauschstandard verwendet werden, wenn er den Anforderungen der europäischen Norm für die elektronische Rechnungsstellung entspricht.“
>
> <cite>[§ 4 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__4.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Beide Formate folgen der europäischen Norm **EN 16931**. Diese Norm beschreibt den Inhalt einer Rechnung, also welche Angaben dazugehören. Die Formate unterscheiden sich so:

- **ZUGFeRD (Factur-X):** Ein PDF zum Lesen mit einer XML-Datei darin. Menschen lesen das PDF, Programme lesen die XML-Datei. Die XML-Datei heißt `factur-x.xml`. Das Format ist in Deutschland und Frankreich verbreitet. digitalrechnung.jetzt nutzt das Profil „EN 16931“. Ein Profil legt fest, wie viele Angaben die XML-Datei enthält. Das Profil EN 16931 enthält alle Angaben der Norm.
- **XRechnung:** Das deutsche Format für Rechnungen an Behörden. Es folgt ebenfalls der EN 16931, verlangt aber ein paar Angaben mehr: eine Ansprechperson mit Telefonnummer und E-Mail-Adresse und die [Leitweg-ID](topic:leitweg-id) der Behörde.

Für Unternehmen sind beide Formate erlaubt. Behörden des Bundes verlangen in der Regel die XRechnung. Bundesländer und Gemeinden haben eigene Regeln.

#### So geht es in digitalrechnung.jetzt

1. Öffnen Sie im Schritt „Absender & Aussehen“ den Bereich „Logo & Aussehen“.
2. Setzen Sie unter „E-Rechnung“ den Haken bei „E-Rechnung (ZUGFeRD / Factur-X) einbetten“.
3. Wählen Sie bei „Profil“:
   - „ZUGFeRD / Factur-X (EN 16931, Unternehmen)“ für Firmenkunden, oder
   - „XRechnung (Behörden)“ für Behörden.

Bei „ZUGFeRD“ enthält das PDF die Datei `factur-x.xml`. Bei „XRechnung“ enthält das PDF die Datei `xrechnung.xml`. In beiden Fällen ist das PDF ein PDF/A-3. Das ist eine PDF-Art für die lange Aufbewahrung, die eingebettete Dateien erlaubt.

Für XRechnung braucht die App zusätzliche Angaben. Welche das sind, steht unter [Ansprechperson und Telefon für die XRechnung](topic:xrechnung-contact). Fehlt etwas, zeigt die App einen Hinweis. Tippen Sie auf den Hinweis, springt die App zum passenden Feld.

Manche Rechnungsportale von Behörden erwarten nur die XML-Datei und kein PDF. digitalrechnung.jetzt hat keinen eigenen Knopf, um die XML-Datei einzeln zu speichern. Viele PDF-Programme zeigen eingebettete Dateien aber als Anhang an. Dort können Sie `xrechnung.xml` speichern. Fragen Sie die Behörde, welchen Weg sie annimmt.

#### Beispiel

- Sie liefern Büromaterial an eine Steuerkanzlei. Wählen Sie „ZUGFeRD / Factur-X (EN 16931, Unternehmen)“.
- Sie reparieren die Heizung in einem Gebäude des Bundes. Die Behörde nennt Ihnen eine Leitweg-ID. Wählen Sie „XRechnung (Behörden)“ und tragen Sie die Leitweg-ID ein.

#### Wann Sie nachfragen sollten

- Ihr Kunde verlangt ein anderes Format oder eine andere Version.
- Ihr Kunde ist eine Behörde eines Landes oder einer Gemeinde. Fragen Sie die Behörde, welches Format und welchen Übertragungsweg sie annimmt.

## Leitweg-ID für Behörden {#leitweg-id}

#### Kurz gesagt

Die Leitweg-ID ist die „Postanschrift“ für Rechnungen an eine Behörde. Sie bekommen sie von der Behörde, meist mit dem Auftrag. Ohne Leitweg-ID kann die Behörde Ihre XRechnung nicht zuordnen.

#### Das steht im Gesetz

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> 1\. eine Leitweg-Identifikationsnummer,
>
> 2\. die Bankverbindungsdaten,
>
> 3\. die Zahlungsbedingungen und
>
> 4\. die De-Mail-Adresse oder eine E-Mail-Adresse des Rechnungsstellers.
>
> (2) Die elektronische Rechnung hat zusätzlich zu den Angaben nach Absatz 1 folgende Angaben zu enthalten, wenn diese dem Rechnungssteller bereits bei Beauftragung übermittelt wurden:
>
> 1\. die Lieferantennummer,
>
> 2\. eine Bestellnummer.“
>
> <cite>[§ 5 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Die E-Rechnungsverordnung gilt für Rechnungen an Behörden **des Bundes**. Dort sind neben den normalen Rechnungsangaben vier Dinge Pflicht:

1. die Leitweg-ID der Behörde,
2. Ihre Bankverbindung,
3. Ihre Zahlungsbedingungen, zum Beispiel „zahlbar innerhalb von 14 Tagen“,
4. Ihre E-Mail-Adresse.

Die Leitweg-ID ist eine Kombination aus Ziffern und Buchstaben mit Bindestrichen. Sie sagt dem Rechnungsportal, welche Stelle die Rechnung bekommt. Denken Sie sich keine Leitweg-ID aus. Fragen Sie die Behörde danach.

Hat Ihnen die Behörde eine Lieferantennummer oder eine Bestellnummer genannt, gehört auch sie in die Rechnung.

Bundesländer und Gemeinden haben eigene Regeln. Viele verlangen ebenfalls eine Leitweg-ID.

#### So geht es in digitalrechnung.jetzt

1. Wählen Sie das Profil „XRechnung (Behörden)“ (siehe [ZUGFeRD oder XRechnung?](topic:einvoice-profile)).
2. Öffnen Sie den Schritt „Empfänger“.
3. Tragen Sie die Nummer in das Feld „Leitweg-ID / Käuferreferenz“ ein.

Im PDF steht die Nummer als „Käuferreferenz“. In der XML-Datei steht sie im Feld für die Käuferreferenz. Bei Rechnungen an Unternehmen lassen Sie das Feld leer.

Die übrigen Pflichtangaben tragen Sie im Schritt „Absender & Aussehen“ ein:

- Bankverbindung und Zahlungsziel: siehe [Zahlungsbedingungen](topic:payment-terms).
- E-Mail-Adresse, Ansprechperson und Telefon: siehe [Ansprechperson und Telefon für die XRechnung](topic:xrechnung-contact).

digitalrechnung.jetzt hat **kein eigenes Feld** für eine Lieferantennummer oder eine Bestellnummer. Diese Nummern stehen deshalb nicht in der XML-Datei. Hat Ihnen die Behörde eine solche Nummer genannt, fragen Sie dort nach, ob die Rechnung so angenommen wird.

digitalrechnung.jetzt schickt die Rechnung nicht an die Behörde. Für Behörden des Bundes laden Sie die Rechnung selbst in deren Rechnungsportal hoch. Dafür brauchen Sie dort ein Benutzerkonto. Informationen gibt es auf [e-rechnung-bund.de](https://www.e-rechnung-bund.de/).

#### Beispiel

Ein Bundesamt bestellt bei Ihnen eine Schulung für 2.000,00 € netto. Mit dem Auftrag bekommen Sie die Leitweg-ID der Behörde.

1. Sie wählen „XRechnung (Behörden)“.
2. Sie tragen die Leitweg-ID unter „Leitweg-ID / Käuferreferenz“ ein.
3. Sie prüfen Bankverbindung, Zahlungsziel, E-Mail, Ansprechperson und Telefon.
4. Die Rechnung lautet auf 2.000,00 € + 380,00 € Umsatzsteuer = 2.380,00 €.
5. Sie laden das PDF herunter und reichen die Rechnung über das Portal ein.

#### Wann Sie nachfragen sollten

- Sie haben keine Leitweg-ID bekommen. Fragen Sie die Behörde.
- Die Behörde hat Ihnen eine Lieferanten- oder Bestellnummer genannt.
- Die Behörde lehnt Ihre Rechnung ab. Die Ablehnung nennt meist den Grund.

## Warum heißt die Datei „invoice-draft.xml“? {#e-invoice-draft-xml}

Manchmal fehlen Angaben, die eine E-Rechnung braucht. Dann legt digitalrechnung.jetzt die XML-Datei unter dem Namen `invoice-draft.xml` in das PDF. „Draft“ heißt Entwurf.

Wichtig: **Ein PDF mit `invoice-draft.xml` ist keine gültige E-Rechnung.** Es ist eine normale PDF-Rechnung mit einem Datenentwurf darin. Ein Programm auf der Empfängerseite erkennt die Datei nicht als E-Rechnung. Im PDF selbst sehen Sie davon nichts.

Typische Gründe:

- Es fehlen Steuernummer und USt-IdNr. Eine von beiden ist nötig. Siehe [Steuernummer und USt-IdNr.](topic:tax-number-vat-id).
- Eine Position ist steuerfrei, aber der Grund für die Steuerbefreiung fehlt.
- Bei Reverse Charge fehlt Ihre USt-IdNr. oder die Ihres Kunden. Siehe [Reverse Charge](topic:reverse-charge) und [USt-IdNr. des Kunden](topic:customer-vat-id).
- Die IBAN oder die BIC ist ungültig.
- Ein Einzelpreis ist negativ.
- Nur bei XRechnung: Es fehlen IBAN, Ansprechperson, Telefon, Ihre E-Mail-Adresse, die Leitweg-ID, die E-Mail-Adresse oder USt-IdNr. des Kunden oder eine Postleitzahl.

So vermeiden Sie das:

1. Achten Sie im Editor auf die Liste oben mit den Hinweisen, zum Beispiel „2 Hinweise“.
2. Tippen Sie auf einen Hinweis. Die App springt zum passenden Feld.
3. Ergänzen oder korrigieren Sie die Angabe.
4. Erstellen Sie das PDF erst, wenn keine Hinweise zur E-Rechnung mehr offen sind.

Diese Hinweise halten Sie nicht vom PDF ab. Die App erstellt das PDF trotzdem. Sie müssen also selbst darauf achten.

Ob ein PDF eine richtige E-Rechnung enthält, können Sie prüfen: Öffnen Sie das PDF unter „E-Rechnung prüfen“. Die App zeigt, aus welchem Anhang sie gelesen hat, zum Beispiel `factur-x.xml`. Steht dort `invoice-draft.xml`, korrigieren Sie die Angaben und erstellen Sie die Rechnung neu.

Haben Sie eine solche Rechnung schon verschickt, erstellen Sie keine zweite Rechnung mit einer neuen Nummer. Fragen Sie Ihre Steuerberatung, wie Sie die Rechnung berichtigen. Siehe auch [Stornieren und korrigieren](chapter:stornieren).

## Empfangene E-Rechnungen prüfen {#e-invoice-check}

Mit „E-Rechnung prüfen“ lesen Sie E-Rechnungen, die Sie bekommen haben. Die App zeigt die XML-Daten als gut lesbare Rechnung an.

So finden Sie die Funktion:

- in der App auf der Startseite unter „E-Rechnung prüfen“,
- in der App unter „Mehr“ → „E-Rechnung prüfen“,
- ohne App unter [/zugferd-xrechnung-pruefen/](/zugferd-xrechnung-pruefen/).

So geht es:

1. Ziehen Sie die Datei in das Feld oder tippen Sie auf „Datei auswählen …“.
2. Erlaubt sind PDF-Dateien bis 20 MB (ZUGFeRD, Factur-X, XRechnung) und XML-Dateien bis 5 MB (XRechnung als CII oder UBL).
3. Wechseln Sie zwischen den Ansichten „Rechnung“, „Prüfung“ und „XML“.
4. Mit „Drucken“ drucken Sie die lesbare Rechnung aus.

**Ihre Datei bleibt bei Ihnen.** Die App liest die Datei nur in Ihrem Browser. Sie wird nicht hochgeladen.

Die Ansicht „Prüfung“ zeigt einfache Kontrollen. Jede Kontrolle hat einen Status: „keine Auffälligkeit“, „Hinweis“, „Auffälligkeit“ oder „nicht geprüft“. Die App prüft zum Beispiel, ob die Summen zusammenpassen und ob die IBAN eine gültige Prüfziffer hat. Sie prüft auch eine Auswahl von Regeln der EN 16931 und der XRechnung.

Das kann die Prüfung **nicht**:

- Sie ist keine vollständige Prüfung gegen die offiziellen Regeln. Das sind die XML-Schemas (XSD) und die Regelwerke der Norm (Schematron). Die App prüft davon nur eine Auswahl.
- Sie prüft nicht, ob das PDF ein korrektes PDF/A-3 ist und ob PDF und XML denselben Inhalt haben.
- Sie prüft nicht, ob die Rechnung echt ist, ob die USt-IdNr. stimmt, ob der Steuersatz passt oder ob die Bankverbindung dem Absender gehört.
- Ältere Dateien im Format ZUGFeRD 1.x kann sie nicht lesen.

Die App schreibt deshalb: „Das ist keine Gültigkeitsprüfung der Rechnung.“ Für eine vollständige Prüfung nennt sie offizielle Prüfprogramme: das KoSIT-Prüftool für XRechnung und Mustang für ZUGFeRD.

Steckt in einem PDF keine XML-Datei, meldet die App: Es ist eine normale PDF-Rechnung und keine E-Rechnung.

Prüfen Sie Rechnungen, die Sie bekommen, auch inhaltlich: Stimmen Leistung, Betrag und Bankverbindung? Bei Zweifeln fragen Sie beim Absender nach, bevor Sie zahlen.
