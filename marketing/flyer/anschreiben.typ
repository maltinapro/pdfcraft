// Cover letter that goes into a window envelope together with the flyer.
// Format: DIN A4, DIN 5008 Form B (address field 45 mm from the top, so it
// shows through the window of a DL or C4 envelope), one page per recipient.
// Printable on an office printer: nothing runs to the paper edge.
// Build: see README.md in this folder.
//
// Inputs (all optional, `typst compile --input key=value`):
//   recipients  path of a CSV file (`;`-separated, header row
//               firma;zusatz;strasse;ort;anrede), relative to this file or
//               absolute from the project root; without it one letter with a
//               generic address ("the boss next door") is produced
//   signer      name in the signature (default: "Ihr maltina.pro-Team")
//   date        letter date as YYYY-MM-DD (default: today)

#import "@preview/rustycure:0.2.0": qr-code

// ---------------------------------------------------------------- setup
#let page-w = 210mm
#let page-h = 297mm
// DIN 5008 margins (as in the product's own layout.typ)
#let ml = 25mm
#let mr = 20mm
#let cw = page-w - ml - mr
#let url = "https://digitalrechnung.jetzt/"

// Brand colours (navy #241259, orange #F25D39, violet #4A2FB0)
#let navy = rgb("#241259")
#let orange = rgb("#F25D39")
#let violet = rgb("#4A2FB0")
#let ink = luma(26)
#let muted = luma(110)
#let hair = luma(215)
#let tint = rgb("#F6F4FB")
#let peach = rgb("#FFF1EC")
// maltina.pro company colours: the palette of the logo (plum, pink, lavender)
#let mp-plum = rgb("#5B1F55")
#let mp-pink = rgb("#F062A8")
#let mp-lavender = rgb("#B9A4E8")

#let sans = ("Inter",)
#let display = ("Inter Display", "Inter")
#let hand = ("Kalam",)

#let months = ("Januar", "Februar", "März", "April", "Mai", "Juni", "Juli",
  "August", "September", "Oktober", "November", "Dezember")
#let letter-date = {
  let d = sys.inputs.at("date", default: none)
  if d == none { datetime.today() } else {
    let (y, m, day) = d.split("-").map(int)
    datetime(year: y, month: m, day: day)
  }
}
#let date-text = [#letter-date.day().~#months.at(letter-date.month() - 1) #letter-date.year()]
#let signer = sys.inputs.at("signer", default: "Ihr maltina.pro-Team")

#let recipients = {
  let path = sys.inputs.at("recipients", default: none)
  if path == none { (none,) } else {
    let rows = csv(path, delimiter: ";", row-type: dictionary)
    assert(rows.len() > 0, message: "the recipients file has no rows")
    rows.map(r => {
      let get(k) = r.at(k, default: "").trim()
      (firma: get("firma"), zusatz: get("zusatz"), strasse: get("strasse"),
       ort: get("ort"), anrede: get("anrede"))
    })
  }
}

#set document(
  title: "digitalrechnung.jetzt – Anschreiben",
  author: "maltina.pro UG (haftungsbeschränkt)",
  date: letter-date,
)
#set page(width: page-w, height: page-h, margin: 0mm)
#set text(font: sans, size: 9.6pt, fill: ink, lang: "de", hyphenate: false)
#set par(leading: 0.52em, spacing: 0.95em, justify: false)

// Places content at page coordinates.
#let at(x, y, body) = place(top + left, dx: x, dy: y, body)

#let mascot(width) = image(read("mascot.svg", encoding: none), format: "svg",
  width: width, alt: "digitalrechnung.jetzt mascot")

// maltina.pro company logo (unchanged copy of maltinapro/homepage assets/logo.svg).
// Its dark #292525 paths only fill the corners outside the circular clip (dark
// website background); on paper their anti-aliased edge shows as a grey ring,
// so they are dropped here.
#let company-logo(width) = image(
  bytes(read("maltina-logo.svg").replace(regex("<path fill=\"#292525\"[^>]*/>"), "")),
  format: "svg", width: width, alt: "maltina.pro logo")

#let note(body, size: 15pt, fill: orange, angle: -4deg) = rotate(angle, reflow: false,
  text(font: hand, weight: "bold", size: size, fill: fill, body))

#let check = text(fill: orange, weight: "black")[✓]

// ---------------------------------------------------------------- content
#let features = (
  ([ZUGFeRD & XRechnung],
   [PDF/A-3 mit XML nach EN 16931. Fehlende Angaben meldet die App,
    bevor Ihr Kunde es tut.]),
  ([Direkt auf dem Papier],
   [Ins Dokument klicken und tippen, mit Live-Vorschau. Ohne Konto und
    Installation, auch am Handy.]),
  ([Mehr als Rechnungen],
   [Angebot, Auftragsbestätigung, Lieferschein, Storno, Brief. DIN 5008,
    Ihr Logo, Deutsch oder Englisch.]),
  ([E-Rechnungen lesen],
   [Empfangene ZUGFeRD- und XRechnung-Dateien lesbar anzeigen und auf
    Plausibilität prüfen.]),
  ([Kunden & Artikel],
   [Stammkunden und Standardleistungen einmal anlegen, immer wieder
    auswählen.]),
  ([Viele auf einmal],
   [Mehrere Belege als ZIP. Per REST-API schreibt auch Ihre Software
    Rechnungen.]),
)

#let values = (
  ([Ihre Daten bleiben bei Ihnen.],
   [Kunden und Belege liegen nur in Ihrem Browser. Unser Server baut das PDF
    und vergisst danach alles. Wir wollen Ihre Daten gar nicht haben.]),
  ([Offen.], [Quelloffen (MIT-Lizenz): Jede Zeile steht auf GitHub.]),
  ([Von hier.], [Entwickelt in Düsseldorf, betrieben in Deutschland.]),
  ([Fair.], [Testen kostet nichts, Abos kündigen Sie jederzeit selbst.]),
)

#let letter(r) = {
  // ------------------------------------------------ letterhead
  at(ml - 1.5mm, 11.5mm, company-logo(23mm))
  at(ml + 24mm, 9mm, note(size: 13pt, angle: -6deg, fill: mp-plum)[Hallo, Nachbar!])
  at(ml + 25mm, 16mm, block(width: 100mm)[
    #text(font: display, weight: "black", size: 25pt, fill: mp-plum, tracking: -0.5pt)[maltina#text(fill: mp-pink)[.pro]]
    #v(-2.8mm)
    #text(size: 9.5pt, fill: muted)[Kleines Software-Start-up aus Düsseldorf.\ Wir machen E-Rechnungen leicht: #text(fill: mp-plum, weight: "semibold")[digitalrechnung.jetzt]]
  ])
  at(page-w - mr - 48mm, 14mm, block(width: 48mm, align(right, {
    set text(size: 7.5pt, fill: muted)
    set par(leading: 0.5em)
    [maltina.pro UG\ (haftungsbeschränkt)\ Erkrather Str. 401\ 40231 Düsseldorf\ hello\@maltina.pro\ maltina.pro]
  })))
  at(ml, 37mm, line(length: cw, stroke: 0.8pt + mp-pink))

  // DIN 5008 fold marks (105 / 210 mm) and punch mark (148.5 mm)
  for (y, l) in ((105mm, 5mm), (148.5mm, 8mm), (210mm, 5mm)) {
    at(6mm, y, line(length: l, stroke: 0.5pt + muted))
  }

  // ------------------------------------------------ address field (45 mm, 85 x 45 mm)
  at(ml, 47mm, block(width: 85mm, {
    set text(size: 7.5pt, weight: "bold", fill: orange, tracking: 0.8pt)
    [KEINE RECHNUNG · VERSPROCHEN]
  }))
  at(ml, 57mm, block(width: 85mm, {
    text(size: 6.1pt, fill: muted, underline(offset: 1.5pt, stroke: 0.3pt + muted)[maltina.pro UG (haftungsbeschränkt) · Erkrather Str. 401 · 40231 Düsseldorf])
    v(1.2mm)
    set par(leading: 0.5em)
    set text(size: 10.5pt)
    if r == none {
      text(weight: "semibold")[An die Chefin oder den Chef]
      linebreak()
      text(fill: muted)[(oder wer hier die Rechnungen schreibt)]
      linebreak()
      [Gleich hier um die Ecke]
      linebreak()
      [Düsseldorf]
    } else {
      let lines = (r.firma, r.zusatz, r.strasse, r.ort).filter(l => l != "")
      lines.enumerate().map(((i, l)) => if i == 0 { text(weight: "semibold", l) } else { l }).join(linebreak())
    }
  }))

  // ------------------------------------------------ info block (125 mm from the left, 50 mm from the top)
  at(125mm, 50mm, block(width: page-w - mr - 125mm, {
    set text(size: 8.6pt)
    grid(columns: (auto, 1fr), column-gutter: 3mm, row-gutter: 2.3mm,
      text(fill: muted)[Ihr Zeichen], align(right, text(weight: "semibold")[noch keins]),
      text(fill: muted)[Unser Zeichen], align(right, text(weight: "semibold")[Nachbarschaft]),
      text(fill: muted)[Zustellung], align(right, text(weight: "semibold")[von Hand]),
      text(fill: muted)[Porto], align(right, text(weight: "semibold")[0,00~€]),
      text(fill: muted)[Datum], align(right, text(weight: "semibold", date-text)),
    )
  }))
  at(129mm, 79mm, note(size: 11.5pt, angle: -4deg, fill: violet)[Auch dieser Brief folgt DIN 5008.\ Darum sitzt die Adresse\ so schön im Fenster.])

  // ------------------------------------------------ body (from the reference line at 98.5 mm)
  at(ml, 97mm, block(width: cw, {
    text(weight: "bold", size: 11pt)[Anbei: eine Rechnung über 0,00~€]
    h(4mm)
    box(note(size: 14pt, angle: -3deg)[kein Witz.])
    v(3.2mm)

    if r != none and r.anrede != "" [#r.anrede] else [Guten Tag aus der Nachbarschaft,]
    parbreak()
    [keine Sorge: Die Rechnung im Umschlag müssen Sie nicht bezahlen. Sie kommt von uns,
     einem kleinen Start-up hier aus Düsseldorf, und zeigt, wie eine Rechnung bald aussehen
     muss: vorne ein ganz normales PDF, innen drin ein XML, das Buchhaltungs-Software lesen kann.]
    parbreak()
    [Denn die E-Rechnung kommt: Empfangen müssen Unternehmen sie schon seit 2025. Ab 2027
     müssen Firmen mit mehr als 800.000~€ Vorjahresumsatz sie auch verschicken, ab 2028
     alle.\* Damit daraus keine Zusatzschicht wird, haben wir *digitalrechnung.jetzt* gebaut:]

    v(1.6mm)
    // feature tiles, 2 x 3
    grid(columns: (1fr, 1fr), column-gutter: 4mm, row-gutter: 2.6mm,
      ..features.map(((t, d)) => block(width: 100%, inset: (left: 3mm, y: 0.6mm),
        stroke: (left: 1.6pt + orange), {
          set par(leading: 0.42em)
          text(weight: "bold", fill: navy, size: 9.8pt, t)
          v(-1.6mm)
          text(size: 8.4pt, fill: luma(60), d)
        })),
    )

    v(3mm)
    // values
    block(width: 100%, fill: tint, radius: 2mm, inset: (x: 4mm, y: 3mm), {
      set par(leading: 0.42em)
      text(size: 7.5pt, weight: "bold", fill: violet, tracking: 0.9pt)[WAS UNS WICHTIG IST]
      v(-1.2mm)
      set text(size: 8.6pt)
      values.map(((t, d)) => [#check #text(weight: "bold", fill: navy, t) #d]).join(h(2mm))
    })

    v(2.6mm)
    // call to action
    block(width: 100%, fill: peach, radius: 2mm, inset: (x: 4mm, y: 3mm), {
      // the product's mascot waves from the top right corner
      place(top + right, dx: 1mm, dy: -10mm, rotate(8deg, mascot(17mm)))
      grid(columns: (22mm, 1fr), column-gutter: 5mm, align: horizon,
        box(fill: white, radius: 1.5mm, inset: 1.5mm, qr-code(url, width: 20mm, dark-color: navy, alt: url)),
        {
          set par(leading: 0.45em)
          [Probieren Sie es aus. Dauert ungefähr so lange wie ein Kaffee:]
          v(-1.6mm)
          text(font: display, weight: "black", size: 19pt, fill: orange, tracking: -0.3pt)[digitalrechnung.jetzt]
          v(-2mm)
          text(size: 8.4pt, fill: luma(60))[Kostenlos testen, ohne Konto und ohne Kreditkarte (die Test-PDFs tragen das
            Wasserzeichen „Entwurf“). Eigene Vorlage oder Anbindung an Ihre Software gewünscht?
            Wir sind um die Ecke: #text(weight: "bold", fill: navy)[hello\@maltina.pro]]
        },
      )
    })

    v(2.8mm)
    [Herzliche Grüße aus Düsseldorf]
    v(-0.6mm)
    text(font: hand, weight: "bold", size: 17pt, fill: navy, signer)

    v(0.6mm)
    set text(size: 8.6pt)
    [*PS:* Der beiliegende Flyer duzt Sie. Er ist noch jung. Drehen Sie ihn trotzdem um: Hinten
     steht, wie Maschinen eine E-Rechnung lesen.]
  }))

  // ------------------------------------------------ footer
  at(ml, 280mm, block(width: cw, {
    set text(size: 6.6pt, fill: muted)
    set par(leading: 0.45em)
    line(length: 100%, stroke: 0.4pt + hair)
    v(-0.6mm)
    [\* Zwischen Unternehmen im Inland, mit Ausnahmen (z.~B. Kleinunternehmer, Rechnungen bis 250~€): digitalrechnung.jetzt/e-rechnungspflicht \
      maltina.pro UG (haftungsbeschränkt) · Erkrather Str. 401 · 40231 Düsseldorf · hello\@maltina.pro \
      Sitz: Düsseldorf · Amtsgericht Düsseldorf, HRB 115580 · Geschäftsführung: Maltina Basse ·
     Quellcode: github.com/maltinapro/pdfcraft]
  }))
}

#for (i, r) in recipients.enumerate() {
  if i > 0 { pagebreak() }
  letter(r)
}
