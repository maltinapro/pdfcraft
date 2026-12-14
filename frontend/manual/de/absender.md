---
title: Absender & Aussehen
description: Firmendaten, Steuernummer, rechtliche Angaben, Bankverbindung, Zahlungsziel, Logo, Design und Dokumentsprache in digitalrechnung.jetzt einrichten.
slug: absender
counterpart: sender
order: 2
updated: 2026-12-14
legal: true
review: true
---

In diesem Kapitel richten Sie Ihre eigenen Daten ein. Das sind Name, Anschrift, Steuernummer und Bankverbindung. Dazu kommt das Aussehen Ihrer Dokumente: Logo, Design, Farbe und Schrift. Sie tragen alles nur einmal ein. digitalrechnung.jetzt nutzt die Daten dann für jedes Dokument.

Sie finden alles im Bereich „Absender & Aussehen“. Das ist der erste Bereich im Editor. Oben wechseln Sie zwischen „Firma & Bank“ und „Logo & Aussehen“. Auf der Startseite führt der Schritt „Firmendaten eintragen“ direkt dorthin.

Ihre Daten bleiben nur im Browser auf Ihrem Gerät. Es gibt kein Benutzerkonto. Sichern Sie Ihre Daten deshalb regelmäßig, siehe [Aufbewahrung und Sicherung](topic:backup-retention).

## Name und Anschrift {#sender-name-address}

Im Abschnitt „Firma“ tragen Sie Ihre Grunddaten ein:

- „Name“: der Name Ihres Unternehmens oder Ihr eigener Name.
- „Straße / Hausnummer“: zum Beispiel „Musterweg 12“.
- „PLZ / Ort“: zum Beispiel „40231 Düsseldorf“. Schreiben Sie die Postleitzahl zuerst.
- „E-Mail“: Ihre E-Mail-Adresse für Rückfragen.

Name, Straße und Ort sind Pflicht. Ohne sie erstellt die App kein PDF. Eine Rechnung muss den vollständigen Namen und die vollständige Anschrift des Absenders zeigen. Das steht in § 14 Abs. 4 Satz 1 Nr. 1 UStG. Den Wortlaut finden Sie in der [Checkliste für Rechnungen](topic:invoice-checklist).

Die App zeigt eine Warnung, solange noch das Beispiel „Muster GmbH“ eingetragen ist. Ersetzen Sie die Beispieldaten durch Ihre echten Daten.

## Steuernummer oder USt-IdNr. {#tax-number-vat-id}

#### Kurz gesagt

Auf jeder Rechnung muss Ihre Steuernummer oder Ihre Umsatzsteuer-Identifikationsnummer stehen. Eine von beiden genügt.

#### Das steht im Gesetz

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 2\. die dem leistenden Unternehmer vom Finanzamt erteilte Steuernummer oder die ihm vom Bundeszentralamt für Steuern erteilte Umsatzsteuer-Identifikationsnummer,
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 2 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Die Steuernummer bekommen Sie vom Finanzamt. Sie sieht zum Beispiel so aus: 133/5678/1234.

Die Umsatzsteuer-Identifikationsnummer (kurz USt-IdNr.) bekommen Sie vom Bundeszentralamt für Steuern. Sie beginnt in Deutschland mit „DE“ und hat danach neun Ziffern. Sie brauchen sie vor allem für Geschäfte mit Firmen in anderen EU-Ländern. Mehr dazu beim [Bundeszentralamt für Steuern](https://www.bzst.de/).

Für die Rechnung reicht eine der beiden Nummern. Viele nehmen lieber die USt-IdNr. Dann steht die Steuernummer nicht auf jedem Beleg.

Für die E-Rechnung gilt mehr. Die E-Rechnung ist die Rechnung als Datei mit maschinenlesbaren Daten. Prüfprogramme verlangen dort oft die USt-IdNr. Ohne sie stufen sie die Datei als fehlerhaft ein (Regel BR-CO-26). Mehr dazu im Abschnitt [E-Rechnungs-Profil](topic:einvoice-profile).

#### So geht es in digitalrechnung.jetzt

Tragen Sie im Abschnitt „Firma“ die „Steuernummer“, die „USt-IdNr.“ oder beide ein. Die App druckt jede ausgefüllte Nummer auf die Rechnung.

Die App prüft Folgendes:

- Fehlen beide Nummern, zeigt sie „Steuernummer oder USt-IdNr. angeben (E-Rechnung)“.
- Steht nur die Steuernummer da, warnt sie wegen der Regel BR-CO-26.

#### Beispiel

Frau Schmidt ist Grafikerin. Sie hat die Steuernummer 133/5678/1234 und keine USt-IdNr. Sie trägt nur die Steuernummer ein. Ihre Rechnung ist damit vollständig. Für die E-Rechnung zeigt die App aber einen Hinweis. Frau Schmidt beantragt deshalb eine USt-IdNr. beim Bundeszentralamt für Steuern.

#### Wann Sie nachfragen sollten

Fragen Sie Ihre Steuerberatung, wenn Sie gerade erst gegründet haben und noch keine Nummer besitzen. Fragen Sie auch, wenn Sie mehrere Firmen oder Betriebe haben.

## Ansprechpartner für XRechnung {#xrechnung-contact}

#### Kurz gesagt

Für Rechnungen an Behörden nutzen Sie meist das Format XRechnung. Dafür brauchen Sie einen Ansprechpartner, eine Telefonnummer und eine E-Mail-Adresse.

#### Das steht im Gesetz

Für Rechnungen an Stellen des Bundes gilt die E-Rechnungsverordnung (ERechV):

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> - 1\. eine Leitweg-Identifikationsnummer,
> - 2\. die Bankverbindungsdaten,
> - 3\. die Zahlungsbedingungen und
> - 4\. die De-Mail-Adresse oder eine E-Mail-Adresse des Rechnungsstellers.“
>
> <cite>[§ 5 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), abgerufen am 14.12.2026</cite>

Ansprechpartner und Telefon stehen nicht im Gesetz. Sie kommen aus den Regeln des Standards XRechnung. Diese Regeln heißen „BR-DE“ (Business Rules Deutschland).

#### Was das für Sie bedeutet

XRechnung ist ein deutsches Format für E-Rechnungen. Behörden verlangen es meist. Ein Prüfprogramm kontrolliert jede XRechnung. Fehlt eine Pflichtangabe, lehnt die Behörde die Rechnung ab.

Für XRechnung brauchen Sie:

- einen Namen als Ansprechpartner (Regel BR-DE-5),
- eine Telefonnummer (Regel BR-DE-6),
- Ihre E-Mail-Adresse,
- die Leitweg-ID der Behörde, siehe [Leitweg-ID](topic:leitweg-id),
- die E-Mail-Adresse der Behörde.

#### So geht es in digitalrechnung.jetzt

Tragen Sie im Abschnitt „Firma“ diese Felder ein: „Ansprechpartner“, „Telefon“ und „E-Mail“. Beim Ansprechpartner steht der Hinweis „Für XRechnung Pflicht (zusammen mit Telefon).“

Wählen Sie unter „Logo & Aussehen“ im Abschnitt „E-Rechnung“ das „Profil“ „XRechnung (Behörden)“. Dann prüft die App diese Felder. Fehlt etwas, zeigt sie einen Fehler. Die Telefonnummer muss mindestens drei Ziffern haben.

#### Beispiel

Herr Yilmaz repariert Fenster für ein Bundesamt. Er trägt ein: Ansprechpartner „Can Yilmaz“, Telefon „0211 123456“, E-Mail `info@yilmaz-fenster.de`. Dann wählt er das Profil XRechnung. Die Leitweg-ID trägt er beim Empfänger ein.

#### Wann Sie nachfragen sollten

Fragen Sie die Behörde, welches Format sie annimmt. Manche Länder und Kommunen haben eigene Regeln. Mehr Informationen bietet [e-rechnung-bund.de](https://www.e-rechnung-bund.de/).

## Rechtliche Angaben und Fußzeile {#legal-details}

#### Kurz gesagt

Firmen im Handelsregister müssen auf Geschäftsbriefen weitere Angaben machen. Rechnungen sind auch Geschäftsbriefe. Dazu gehören Rechtsform, Sitz, Registergericht und Registernummer. GmbH und AG nennen außerdem ihre Leitung.

#### Das steht im Gesetz

Für den eingetragenen Kaufmann (e. K.):

> „(1) Auf allen Geschäftsbriefen des Kaufmanns gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen seine Firma, die Bezeichnung nach § 19 Abs. 1 Nr. 1, der Ort seiner Handelsniederlassung, das Registergericht und die Nummer, unter der die Firma in das Handelsregister eingetragen ist, angegeben werden.“
>
> <cite>[§ 37a Abs. 1 HGB](https://www.gesetze-im-internet.de/hgb/__37a.html), abgerufen am 14.12.2026</cite>

Die „Bezeichnung nach § 19 Abs. 1 Nr. 1“ ist der Zusatz „eingetragener Kaufmann“ oder „e. K.“.

Für die OHG und die KG:

> „(1) Auf allen Geschäftsbriefen der Gesellschaft, gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Firma und der Sitz der Gesellschaft, das Registergericht und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, angegeben werden. […]“
>
> <cite>[§ 125 Abs. 1 Satz 1 HGB](https://www.gesetze-im-internet.de/hgb/__125.html), abgerufen am 14.12.2026</cite>

> „§ 125 gilt auch für die Gesellschaft, bei der ein Kommanditist eine natürliche Person ist.“
>
> <cite>[§ 177a Satz 1 HGB](https://www.gesetze-im-internet.de/hgb/__177a.html), abgerufen am 14.12.2026</cite>

Für die GmbH (auch die UG):

> „(1) Auf allen Geschäftsbriefen gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Rechtsform und der Sitz der Gesellschaft, das Registergericht des Sitzes der Gesellschaft und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, sowie alle Geschäftsführer und, sofern die Gesellschaft einen Aufsichtsrat gebildet und dieser einen Vorsitzenden hat, der Vorsitzende des Aufsichtsrats mit dem Familiennamen und mindestens einem ausgeschriebenen Vornamen angegeben werden. […]“
>
> <cite>[§ 35a Abs. 1 Satz 1 GmbHG](https://www.gesetze-im-internet.de/gmbhg/__35a.html), abgerufen am 14.12.2026</cite>

Für die Aktiengesellschaft (AG):

> „(1) Auf allen Geschäftsbriefen gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Rechtsform und der Sitz der Gesellschaft, das Registergericht des Sitzes der Gesellschaft und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, sowie alle Vorstandsmitglieder und der Vorsitzende des Aufsichtsrats mit dem Familiennamen und mindestens einem ausgeschriebenen Vornamen angegeben werden. Der Vorsitzende des Vorstands ist als solcher zu bezeichnen. […]“
>
> <cite>[§ 80 Abs. 1 Satz 1 und 2 AktG](https://www.gesetze-im-internet.de/aktg/__80.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Das Umsatzsteuergesetz verlangt diese Angaben nicht. Das Handels- und Gesellschaftsrecht verlangt sie aber auf Geschäftsbriefen. Eine Rechnung an einen bestimmten Kunden ist ein solcher Geschäftsbrief.

Was Sie angeben müssen, hängt von Ihrer Rechtsform ab:

| Rechtsform | Pflichtangaben |
| --- | --- |
| e. K. | Firma, „e. K.“, Ort, Registergericht, Registernummer |
| OHG, KG | Firma, Sitz, Registergericht, Registernummer |
| GmbH, UG | Rechtsform, Sitz, Registergericht, Registernummer, alle Geschäftsführer, ggf. Vorsitz des Aufsichtsrats |
| AG | Rechtsform, Sitz, Registergericht, Registernummer, alle Vorstandsmitglieder, Vorsitz des Aufsichtsrats |

Haben Sie keine Firma im Handelsregister? Das gilt zum Beispiel für viele Freiberufler und Kleingewerbe. Dann gelten diese Vorschriften für Sie meist nicht.

Hat eine OHG oder KG keine natürliche Person als vollhaftenden Gesellschafter, gelten weitere Angaben. Ein Beispiel ist die GmbH & Co. KG. Lesen Sie dazu § 125 Abs. 1 Satz 2 HGB oder fragen Sie Ihre Beratung.

#### So geht es in digitalrechnung.jetzt

Tragen Sie im Abschnitt „Rechtliche Angaben“ ein, was für Sie gilt:

- „Rechtsform“, zum Beispiel „GmbH“,
- „Sitz“, zum Beispiel „Düsseldorf“,
- „Registergericht“, zum Beispiel „Amtsgericht Düsseldorf“,
- „Registernummer“, zum Beispiel „HRB 12345“,
- „Geschäftsführung / Vorstand“,
- „Vorsitz des Aufsichtsrats“.

Diese Angaben erscheinen nur in der Fußzeile, wenn dort „Strukturiert“ gewählt ist. So stellen Sie das ein:

1. Wechseln Sie zu „Logo & Aussehen“.
2. Wählen Sie im Abschnitt „Texte“ bei „Fußzeile“ den Wert „Strukturiert“.
3. Die App setzt dann Kontakt, Rechtliches, Bank und Steuerdaten in Spalten.

Bei „Freier Text“ schreiben Sie die Fußzeile selbst in das Feld „Fußzeilentext“. Dann druckt die App die Felder unter „Rechtliche Angaben“ nicht. Schreiben Sie die Pflichtangaben in diesem Fall selbst in den Text.

Wichtig: Die App prüft nicht, welche Angaben für Ihre Rechtsform Pflicht sind. Sie druckt nur, was Sie eintragen.

#### Beispiel

Die Muster Bau GmbH trägt ein: Rechtsform „GmbH“, Sitz „Düsseldorf“, Registergericht „Amtsgericht Düsseldorf“, Registernummer „HRB 12345“, Geschäftsführung „Anna Muster, Ben Beispiel“. Einen Aufsichtsrat hat sie nicht. Sie wählt „Strukturiert“. Die mittlere Spalte der Fußzeile zeigt nun alle Angaben.

#### Wann Sie nachfragen sollten

Fragen Sie Ihre Steuerberatung oder eine Anwältin, wenn Sie eine GmbH & Co. KG, eine eingetragene GbR oder eine ausländische Rechtsform haben. Fragen Sie auch, wenn Sie unsicher sind, ob Sie im Handelsregister stehen müssen.

## Bankverbindung und QR-Code {#bank-details}

#### Kurz gesagt

Tragen Sie Ihre Bankverbindung ein. Die App druckt sie auf jede Rechnung. Dazu kommt ein QR-Code für die Überweisung per Banking-App.

#### Das steht im Gesetz

Das Umsatzsteuergesetz verlangt keine Bankverbindung auf der Rechnung. Für E-Rechnungen an Stellen des Bundes ist sie aber Pflicht:

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> […]
> - 2\. die Bankverbindungsdaten,
>
> […]“
>
> <cite>[§ 5 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Die IBAN ist Ihre internationale Kontonummer. Sie beginnt in Deutschland mit „DE“ und hat 22 Zeichen. Die BIC ist der Code Ihrer Bank. Bei Überweisungen in Euro ist sie meist nicht mehr nötig.

Mit Bankverbindung zahlt Ihr Kunde schneller und mit weniger Fehlern. Der QR-Code hilft dabei zusätzlich. Er heißt auch „GiroCode“ oder „EPC-QR-Code“. Ihr Kunde scannt ihn mit seiner Banking-App. Name, IBAN, Betrag und Rechnungsnummer sind dann schon ausgefüllt.

#### So geht es in digitalrechnung.jetzt

Tragen Sie im Abschnitt „Bankverbindung“ die Felder „Bank“, „IBAN“ und „BIC“ ein. Den Abschnitt gibt es bei Rechnungen.

Die App prüft die IBAN mit ihrer Prüfziffer. Ist sie falsch, zeigt sie „IBAN ist ungültig“. Bei eingeschalteter E-Rechnung muss eine IBAN da sein. Solange noch die Beispiel-IBAN eingetragen ist, warnt die App.

Auf der Rechnung steht unten ein Zahlungsblock. Er zeigt Kontoinhaber, Kreditinstitut, IBAN, BIC und Verwendungszweck. Kontoinhaber ist der Name aus „Firma“. Verwendungszweck ist die Rechnungsnummer. Daneben druckt die App den QR-Code. Sie druckt ihn nur, wenn die IBAN gültig ist.

Bei der Fußzeile „Strukturiert“ steht die Bankverbindung zusätzlich in der rechten Spalte.

#### Beispiel

Sie stellen eine Rechnung über 1.190,00 € mit der Nummer 2026-007. Ihr Kunde scannt den QR-Code. In seiner Banking-App stehen dann: Ihr Name, Ihre IBAN, 1.190,00 € und „2026-007“. Er muss nur noch bestätigen.

## Zahlungsziel und Verzug {#payment-terms}

#### Kurz gesagt

Das Zahlungsziel sagt, bis wann Ihr Kunde zahlen soll. Zahlt er zu spät, kommt er in Verzug. Spätestens 30 Tage nach Fälligkeit und Zugang der Rechnung tritt Verzug ein. Bei Verbrauchern gilt das nur mit einem Hinweis auf der Rechnung.

#### Das steht im Gesetz

> „(3) Der Schuldner einer Entgeltforderung kommt spätestens in Verzug, wenn er nicht innerhalb von 30 Tagen nach Fälligkeit und Zugang einer Rechnung oder gleichwertigen Zahlungsaufstellung leistet; dies gilt gegenüber einem Schuldner, der Verbraucher ist, nur, wenn auf diese Folgen in der Rechnung oder Zahlungsaufstellung besonders hingewiesen worden ist. […]“
>
> <cite>[§ 286 Abs. 3 Satz 1 BGB](https://www.gesetze-im-internet.de/bgb/__286.html), abgerufen am 14.12.2026</cite>

> „(1) Eine Geldschuld ist während des Verzugs zu verzinsen. Der Verzugszinssatz beträgt für das Jahr fünf Prozentpunkte über dem Basiszinssatz.
>
> (2) Bei Rechtsgeschäften, an denen ein Verbraucher nicht beteiligt ist, beträgt der Zinssatz für Entgeltforderungen neun Prozentpunkte über dem Basiszinssatz.
>
> […]
>
> (5) Der Gläubiger einer Entgeltforderung hat bei Verzug des Schuldners, wenn dieser kein Verbraucher ist, außerdem einen Anspruch auf Zahlung einer Pauschale in Höhe von 40 Euro. […]“
>
> <cite>[§ 288 Abs. 1, 2 und 5 BGB](https://www.gesetze-im-internet.de/bgb/__288.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

„Fälligkeit“ ist der Tag, ab dem Ihr Kunde zahlen muss. „Verzug“ heißt: Ihr Kunde zahlt zu spät, und das hat Folgen.

Im Verzug dürfen Sie Zinsen verlangen. Der „Basiszinssatz“ ist ein Zinssatz, den die Bundesbank zweimal im Jahr bekannt gibt. Auf ihn kommen Aufschläge:

- Verbraucher: 5 Prozentpunkte über dem Basiszinssatz.
- Geschäftskunden: 9 Prozentpunkte über dem Basiszinssatz. Dazu kommt eine Pauschale von 40 Euro.

Ein Verbraucher ist eine Privatperson, die nicht für ihren Beruf oder ihre Firma kauft. Die 30-Tage-Regel gilt bei ihm nur mit einem besonderen Hinweis auf der Rechnung.

Das Zahlungsziel ist eine Bitte um Zahlung bis zu einem Datum. Ob der Kunde schon mit dem Datum in Verzug kommt, hängt vom Einzelfall ab. Im Zweifel hilft eine Mahnung.

#### So geht es in digitalrechnung.jetzt

Das Zahlungsziel stellen Sie im Bereich „Details“ ein:

1. Öffnen Sie den Abschnitt „Zahlungsziel“.
2. Tragen Sie bei „Zahlungsziel (Tage)“ die Zahl der Tage ein. Vorgegeben sind 14 Tage.
3. Das „Fälligkeitsdatum“ rechnet die App aus: Rechnungsdatum plus Tage.

Sie können das „Fälligkeitsdatum“ auch selbst ändern. Dann erscheint die Schaltfläche „Zahlungsziel verwenden“. Damit gilt wieder das Zahlungsziel in Tagen. Das Fälligkeitsdatum darf nicht vor dem Rechnungsdatum liegen.

Auf der Rechnung steht dann zum Beispiel: „Bitte überweisen Sie den Gesamtbetrag in Höhe von 1.190,00 € innerhalb von 14 Tagen auf das unten angegebene Konto.“ Darunter steht „Zahlbar bis:“ mit dem Datum. Ohne IBAN fehlt der Teil „auf das unten angegebene Konto“. Bei 0 Tagen steht „sofort nach Erhalt“. Für die E-Rechnung muss das Zahlungsziel mindestens 1 Tag sein.

Die App druckt keinen Hinweis nach § 286 Abs. 3 BGB für Verbraucher. Wenn Sie einen wollen, schreiben Sie ihn in den „Schlusstext“. Er steht unter „Logo & Aussehen“ im Abschnitt „Texte“.

#### Beispiel

Sie schreiben am 1. März 2026 eine Rechnung über 1.190,00 €. Das Zahlungsziel ist 14 Tage. Die App druckt „Zahlbar bis: 15.03.2026“.

Ihr Kunde ist eine Privatperson. Sie ergänzen im Schlusstext: „Zahlen Sie nicht innerhalb von 30 Tagen nach Fälligkeit und Zugang dieser Rechnung, kommen Sie in Verzug.“ Lassen Sie diesen Text am besten prüfen.

#### Wann Sie nachfragen sollten

Fragen Sie eine Anwältin oder Ihre Beratung, bevor Sie Verzugszinsen oder die 40-Euro-Pauschale verlangen. Fragen Sie auch nach dem genauen Wortlaut für den Verbraucher-Hinweis.

## Logo {#sender-logo}

Ein Logo ist das Zeichen Ihrer Firma. Es erscheint oben auf jedem Dokument.

So laden Sie es hoch:

1. Wechseln Sie zu „Logo & Aussehen“.
2. Klicken Sie im Abschnitt „Logo“ auf „Logo auswählen …“.
3. Wählen Sie eine Datei im Format PNG, JPG oder SVG. Sie darf höchstens 300 KB groß sein.

Mit „Entfernen“ löschen Sie das Logo wieder. Das Logo wird nicht mit den ausgestellten Belegen gespeichert. Ein neues Logo erscheint deshalb auch, wenn Sie ein altes PDF neu erstellen.

## Unterschrift {#sender-signature}

Sie können ein Bild Ihrer Unterschrift hochladen. Die App druckt es unter den Schlusstext.

1. Wechseln Sie zu „Logo & Aussehen“.
2. Klicken Sie im Abschnitt „Unterschrift“ auf „Unterschrift auswählen …“.
3. Wählen Sie PNG, JPG, SVG oder PDF. Die Datei darf höchstens 300 KB groß sein.

Bei einem PDF nimmt die App die erste Seite. Sie schneidet den leeren Rand automatisch ab.

Wichtig: Das ist nur ein Bild. Es ist keine digitale Signatur. Eine Rechnung braucht keine Unterschrift.

## Design {#sender-design}

Das Design bestimmt, wie Ihre Dokumente aussehen. Die Positionen der Felder bleiben gleich. Das Anschriftfeld passt in jedem Design in ein Fensterkuvert.

Sie finden die Auswahl unter „Logo & Aussehen“ im Abschnitt „Design“ bei „Dokumentvorlage“. Es gibt drei Designs:

| Design | So sieht es aus |
| --- | --- |
| Klassisch | Tabelle mit Linien, zentrierte Fußzeile |
| Modern Minimal | Viel Weißraum, große Rechnungsnummer |
| Kontrast | Farbband, farbige Tabellenkopfzeile |

Zu jedem Design zeigt die App ein kleines Vorschaubild. Die Vorschau rechts zeigt sofort Ihr Dokument im neuen Design.

### Akzentfarbe und Schriftart {#sender-accent-font}

Die „Akzentfarbe“ färbt Überschriften, Linien und Flächen. Klicken Sie auf das Farbfeld und wählen Sie Ihre Farbe. Am besten nehmen Sie die Farbe aus Ihrem Logo.

Bei „Schriftart“ wählen Sie die Schrift für das Dokument. Zur Wahl stehen: Liberation Sans, Carlito, Open Sans, Roboto, Lato, DejaVu Sans, Liberation Serif, Libertinus Serif, New Computer Modern und DejaVu Sans Mono. Vorgegeben ist Liberation Sans.

### Einleitung, Schlusstext und Fußzeile {#sender-texts}

Im Abschnitt „Texte“ legen Sie feste Texte fest:

- „Einleitung“: steht über der Tabelle mit den Positionen.
- „Schlusstext“: steht am Ende, nach dem Zahlungsblock. Vorgegeben ist „Vielen Dank für Ihren Auftrag.“
- „Fußzeile“: „Freier Text“ oder „Strukturiert“. Mehr dazu unter [Rechtliche Angaben und Fußzeile](topic:legal-details).

## Dokumentsprache {#document-language}

#### Kurz gesagt

Ihre Dokumente können Deutsch oder Englisch sein. Die Dokumentsprache ist unabhängig von der Sprache der App.

#### Das steht im Gesetz

Das Umsatzsteuergesetz schreibt keine Sprache für Rechnungen vor. Das Finanzamt kann aber eine Übersetzung verlangen:

> „(2) Werden bei einer Finanzbehörde in einer fremden Sprache Anträge gestellt oder Eingaben, Belege, Urkunden oder sonstige Dokumente vorgelegt, kann die Finanzbehörde verlangen, dass unverzüglich eine Übersetzung vorgelegt wird. […]“
>
> <cite>[§ 87 Abs. 2 Satz 1 AO](https://www.gesetze-im-internet.de/ao_1977/__87.html), abgerufen am 14.12.2026</cite>

#### Was das für Sie bedeutet

Sie dürfen eine Rechnung auf Englisch schreiben. Das ist praktisch für Kunden im Ausland. Fragt das Finanzamt nach, müssen Sie eventuell eine Übersetzung liefern.

#### So geht es in digitalrechnung.jetzt

Die Auswahl heißt „Dokumentsprache / Document language“. Sie steht unter „Logo & Aussehen“ im Abschnitt „Design“. Sie wählen „Deutsch“ oder „English“.

Die Dokumentsprache ändert alle festen Wörter im PDF. Beispiele sind „Rechnung“, „Menge“ und „Gesamtbetrag“. Ihre eigenen Texte ändert sie nicht. Einleitung, Schlusstext und Positionen übersetzen Sie selbst.

Eine Ausnahme sind die Hinweise zur Umsatzsteuer. Ein Beispiel ist „Steuerfrei nach § 4 UStG“. Haben Sie diese Hinweise nicht geändert, wechselt die App sie mit in die neue Sprache. Eigene Hinweise bleiben, wie Sie sie geschrieben haben. Mehr dazu unter [Besteuerung](topic:vat-scheme).

Die Sprache der App selbst stellen Sie unter „Mehr“ bei „Sprache“ ein. Sie können also die App auf Deutsch nutzen und eine englische Rechnung schreiben.

#### Beispiel

Sie arbeiten für eine Firma in Irland. Sie stellen „English“ ein. Ihr PDF zeigt nun „Invoice“, „Qty“ und „Total amount“. Ihre Positionen schreiben Sie selbst auf Englisch, zum Beispiel „Logo design“.

#### Wann Sie nachfragen sollten

Fragen Sie Ihre Steuerberatung, wenn Sie Rechnungen in einer anderen Sprache als Deutsch oder Englisch brauchen.
