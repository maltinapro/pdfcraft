// Flyer "Rechnung vorne, XML hinten" for digitalrechnung.jetzt
// Format: DIN A4 (210 x 297 mm), 2 pages (front/back), bleed per print shop.
// The front follows DIN 5008 Form B like a real invoice (address field,
// info block, fold and punch marks), the back shows the matching XML.
// Build: see README.md in this folder.

#import "@preview/rustycure:0.2.0": qr-code

// ---------------------------------------------------------------- setup
#let bleed = eval(sys.inputs.at("bleed", default: "3mm"))
#let trim-w = 210mm
#let trim-h = 297mm
#let safe = 8mm
// DIN 5008 margins (as in the product's own layout.typ)
#let ml = 25mm
#let mr = 20mm
#let cw = trim-w - ml - mr
#let url = "https://digitalrechnung.jetzt/"

// Brand colours as CMYK for print (navy #241259, orange #F25D39, violet #4A2FB0).
#let navy = cmyk(60%, 80%, 0%, 65%)
#let navy-2 = cmyk(55%, 72%, 0%, 52%)
#let orange = cmyk(0%, 62%, 76%, 5%)
#let violet = cmyk(58%, 73%, 0%, 31%)
#let ink = cmyk(0%, 0%, 0%, 90%)
#let muted = cmyk(0%, 0%, 0%, 55%)
#let hair = cmyk(0%, 0%, 0%, 15%)
#let zebra = cmyk(4%, 5%, 0%, 0%)
#let paper = cmyk(0%, 0%, 0%, 0%)

#let sans = ("Inter",)
#let display = ("Inter Display", "Inter")
#let mono = ("JetBrains Mono",)
#let hand = ("Kalam",)

#set document(
  title: "digitalrechnung.jetzt – Flyer",
  author: "maltina.pro UG (haftungsbeschränkt)",
  date: datetime(year: 2026, month: 12, day: 1),
)
#set text(font: sans, size: 10pt, fill: ink, lang: "de", hyphenate: false)
#set par(leading: 0.5em, spacing: 0.9em)

// Places content at trim coordinates (x/y measured from the trimmed edge).
#let at(x, y, body) = place(top + left, dx: bleed + x, dy: bleed + y, body)

// mascot.svg = the waving document from logo.svg without sticker outline
// and wordmark; on dark ground its navy outline is drawn white instead.
#let mascot-svg = read("mascot.svg")
#let mascot(width, outline: none) = {
  let svg = if outline == none { mascot-svg } else {
    mascot-svg.replace("id=\"outline\" fill=\"#241259\"", "id=\"outline\" fill=\"" + outline + "\"")
  }
  image(bytes(svg), format: "svg", width: width, alt: "digitalrechnung.jetzt mascot")
}

#let qr(size, dark: navy) = qr-code(url, width: size, dark-color: rgb("#241259"), alt: url)

#let note(body, size: 18pt, fill: orange, angle: -4deg) = rotate(angle, reflow: false,
  text(font: hand, weight: "bold", size: size, fill: fill, body))

#let euro(v) = [#v~€]

// ---------------------------------------------------------------- FRONT
#set page(
  width: trim-w + 2 * bleed,
  height: trim-h + 2 * bleed,
  margin: 0mm,
  fill: paper,
)

// orange letterhead strip (runs into the bleed)
#place(top + left, rect(width: 100%, height: bleed + 5mm, fill: orange))

// DIN 5008 fold marks (105 / 210 mm) and punch mark (148.5 mm)
#for (y, l) in ((105mm, 5mm), (148.5mm, 8mm), (210mm, 5mm)) {
  at(0mm, y, line(length: l, stroke: 0.5pt + muted))
}

// letterhead: mascot + wordmark, contact column on the right
#at(ml - 1mm, 14.5mm, mascot(27mm))
#at(ml + 30mm, 17.5mm, block(width: 100mm)[
  #text(font: display, weight: "black", size: 25pt, fill: navy, tracking: -0.4pt)[digitalrechnung#text(fill: orange)[.]jetzt]
  #v(-2.6mm)
  #text(size: 11pt, fill: muted)[E-Rechnungen schreiben, ohne Kopfschmerzen.]
])
#at(trim-w - mr - 40mm, 16.5mm, block(width: 40mm, align(right, {
  set text(size: 7.5pt, fill: muted)
  set par(leading: 0.5em)
  [maltina.pro UG\ (haftungsbeschränkt)\ Erkrather Str. 401\ 40231 Düsseldorf\ hello\@maltina.pro]
})))

// address field (45 mm from the top, 85 x 45 mm)
#at(ml, 47mm, block(width: 85mm, {
  set text(size: 7.5pt, weight: "bold", fill: orange, tracking: 0.8pt)
  [PERSÖNLICH · LESEN LOHNT SICH]
}))
#at(ml, 57mm, block(width: 85mm)[
  #text(size: 6.6pt, fill: muted)[#underline(offset: 1.5pt, stroke: 0.3pt + muted)[maltina.pro UG (haftungsbeschränkt) · Erkrather Str. 401 · 40231 Düsseldorf]]
  #v(1.2mm)
  #set par(leading: 0.5em)
  #text(size: 12pt, weight: "semibold")[Dich]\
  #text(fill: muted)[(ja, genau dich)]\
  Schreibtisch, neben dem Papierstapel\
  00000 Überall
])

// info block (125 mm from the left, 50 mm from the top)
#at(125mm, 50mm, block(width: trim-w - mr - 125mm, {
  set text(size: 9pt)
  grid(columns: (auto, 1fr), column-gutter: 3mm, row-gutter: 2.4mm,
    text(fill: muted)[Rechnungsnummer], align(right, text(weight: "semibold")[2027-0001]),
    text(fill: muted)[Rechnungsdatum], align(right, text(weight: "semibold")[01.01.2027\*]),
    text(fill: muted)[Kundennummer], align(right, text(weight: "semibold")[neugierig]),
    text(fill: muted)[Leistungszeitraum], align(right, text(weight: "semibold")[ab sofort]),
    text(fill: muted)[Ihr Zeichen], align(right, text(weight: "semibold")[Papierstapel]),
    text(fill: muted)[Bearbeitet von], align(right, text(weight: "semibold")[deinem Browser]),
  )
}))

// title on the reference line
#at(ml - 1mm, 94mm, text(font: display, weight: "black", size: 58pt, fill: navy, tracking: -1.2pt)[Rechnung])
#at(124mm, 92mm, note(size: 21pt, angle: -8deg)[mit XML\ im Bauch!])

#at(ml, 121mm, block(width: cw, text(size: 11pt)[
  Hallo du, für deine nächste Rechnung berechnen wir dir folgende Leistungen:
]))

// items table
#let items = (
  ([Direkt auf dem Papier ausfüllen], [Ins PDF klicken, tippen, fertig. Mit Live-Vorschau.]),
  ([ZUGFeRD & XRechnung inklusive], [Das XML nach EN 16931 wird automatisch eingebettet.]),
  ([Kein Konto, keine Installation], [Läuft einfach im Browser, auch am Handy.]),
  ([Deine Daten bleiben bei dir], [Gespeichert nur in deinem Browser, nicht bei uns.]),
  ([Rechnung, Angebot & Co.], [6 Dokumentarten, DIN 5008, dein Logo, Deutsch und Englisch.]),
  ([Open Source], [Offen, nachvollziehbar, gehostet in Deutschland.]),
)
#at(ml, 130mm, block(width: cw, {
  set text(size: 10pt)
  table(
    columns: (13mm, 1fr, 18mm, 24mm),
    inset: (x: 2mm, y: 2.3mm),
    stroke: none,
    fill: (_, y) => if y > 0 and calc.even(y) { zebra },
    align: (x, _) => if x >= 2 { right + horizon } else { left + horizon },
    table.header(
      ..([Pos.], [Leistung], [Menge], [Betrag]).map(h => text(size: 8pt, weight: "bold", fill: navy, tracking: 0.5pt, upper(h))),
    ),
    table.hline(stroke: 0.8pt + navy),
    ..items.enumerate().map(((i, (t, d))) => (
      text(fill: muted)[#(i + 1)],
      [#text(weight: "semibold", size: 11pt)[#t]\ #v(-1.4mm)#text(size: 9pt, fill: muted)[#d]],
      text(fill: muted)[1 Stk.],
      [0,00~€],
    )).flatten(),
    table.hline(stroke: 0.5pt + hair),
  )
}))

// stamp
#at(ml + 6mm, 213mm, rotate(-10deg, box(
  stroke: 1.8pt + orange, radius: 3mm, inset: (x: 3.4mm, y: 2.2mm),
  box(stroke: 0.6pt + orange, radius: 2mm, inset: (x: 2.6mm, y: 2mm),
  text(fill: orange, weight: "black", tracking: 1.2pt, stack(dir: ttb, spacing: 1.8mm,
    align(center, text(size: 15pt)[E-RECHNUNG]),
    align(center, text(size: 8pt, weight: "bold")[ZUGFeRD · XRECHNUNG]),
    align(center, text(size: 8pt, weight: "bold")[EN 16931 ✓]),
  ))),
)))

// totals
#at(118mm, 206mm, block(width: trim-w - mr - 118mm, {
  set text(size: 10pt)
  grid(columns: (1fr, auto), row-gutter: 2.2mm, inset: (x: 2mm),
    text(fill: muted)[Netto], [0,00~€],
    text(fill: muted)[USt. 19~%], [0,00~€],
  )
  v(1mm)
  box(width: 100%, fill: navy, radius: 1.6mm, inset: (x: 3mm, y: 3mm),
    grid(columns: (1fr, auto), align: horizon,
      text(fill: paper, weight: "bold", size: 12pt)[Gesamt],
      text(fill: paper, weight: "black", size: 16pt)[0,00~€],
    ))
}))
#at(88mm, 231mm, note(size: 17pt, angle: -3deg)[Ausprobieren kostet dich keinen Cent.\*\*])

// payment block + turn-over hint
#at(ml, 241mm, block(width: cw, {
  line(length: 100%, stroke: 0.5pt + hair)
  v(3mm)
  grid(columns: (26mm, 1fr, 62mm), column-gutter: 5mm, align: horizon,
    qr(26mm),
    {
      text(size: 8pt, weight: "bold", fill: navy, tracking: 0.9pt)[ZAHLUNGSART: NEUGIER]
      v(-1mm)
      text(size: 10pt)[Scannen statt überweisen:]
      v(-1mm)
      text(font: display, weight: "black", size: 17pt, fill: orange, tracking: -0.3pt)[digitalrechnung.jetzt]
      v(-2mm)
      text(size: 8.5pt, fill: muted)[Verwendungszweck: deine erste E-Rechnung]
    },
    align(center, rotate(-4deg, reflow: false, {
      text(font: hand, weight: "bold", size: 19pt, fill: violet)[Dreh mich um!~↻]
      linebreak()
      v(-2.4mm)
      text(font: hand, size: 11.5pt, fill: violet)[Hinten steht, wie Maschinen\ diese Rechnung lesen.]
    })),
  )
}))

// footnotes
#at(ml, 279mm, block(width: cw, {
  set text(size: 6.8pt, fill: muted)
  set par(leading: 0.45em)
  [\* E-Rechnungspflicht (B2B, Inland): ab 1.1.2027 für Unternehmen mit mehr als 800.000~€ Vorjahresumsatz, ab 1.1.2028 für alle. \
   \*\* Testen ist kostenlos, die PDFs tragen dann das Wasserzeichen „Entwurf“. Ohne Wasserzeichen mit gekauftem Zugang.]
}))

// ---------------------------------------------------------------- BACK
#pagebreak()
#set page(fill: navy)

#at(ml - 4mm, 12mm, note(size: 26pt, angle: -3deg)[Umgedreht?])
#at(ml - 4mm, 24.5mm, block(width: 135mm, text(fill: paper, weight: "bold", size: 21pt, font: display, tracking: -0.3pt)[
  Gleiche Rechnung. Diesmal so, wie Buchhaltungs-Software sie liest.
]))
#at(trim-w - mr - 30mm, 12mm, rotate(8deg, mascot(29mm, outline: "#FFFFFF")))

// code window
#let xml = read("factur-x-excerpt.xml").trim()
#let code-top = 50mm
#let code-h = 175mm
#let code-x = 15mm
#at(code-x, code-top, block(
  width: trim-w - 2 * code-x, height: code-h,
  fill: navy-2, radius: 4mm, clip: true, {
    set block(spacing: 0pt)
    // title bar
    block(width: 100%, fill: cmyk(55%, 70%, 0%, 60%), inset: (x: 4mm, y: 3mm), {
      grid(columns: (auto, 1fr, auto), column-gutter: 2mm, align: horizon,
        stack(dir: ltr, spacing: 1.8mm,
          circle(radius: 1.5mm, fill: orange),
          circle(radius: 1.5mm, fill: cmyk(0%, 20%, 80%, 0%)),
          circle(radius: 1.5mm, fill: cmyk(45%, 0%, 40%, 0%))),
        align(center, text(font: mono, size: 9pt, fill: cmyk(20%, 25%, 0%, 10%))[factur-x.xml]),
        text(font: mono, size: 7.5pt, fill: cmyk(30%, 35%, 0%, 20%))[UTF-8],
      )
    })
    pad(x: 3mm, y: 3mm, {
      // raw defaults to DejaVu Sans Mono at 0.8em; override both
      // no programming ligatures: "<!--" must stay "<!--"
      show raw: set text(font: mono, size: 7.7pt, weight: "medium", fill: paper,
        ligatures: false, features: ("calt": 0))
      set par(leading: 0.42em, spacing: 0.42em)
      // hand-written margin notes next to single XML lines
      // (Kalam has no arrow glyph, so the arrow comes from Inter)
      let arrow = text(font: sans, weight: "bold", size: 11pt, baseline: -0.5pt)[←]
      let notes-by-text = (
        ("<ram:ID>2027-0001", [#arrow steht vorne auch!]),
        ("<ram:Name>ZUGFeRD", [#arrow Position 2 von vorne]),
        ("<ram:Name>Dich<", [#arrow das bist du!]),
        ("<ram:DuePayableAmount>", [#arrow echt jetzt!]),
      )
      let margin-notes = (:)
      for (i, l) in xml.split("\n").enumerate() {
        for (needle, n) in notes-by-text {
          if l.contains(needle) { margin-notes.insert(str(i + 1), n) }
        }
      }
      show raw.line: it => {
        box(width: 6mm, align(right, text(fill: cmyk(35%, 45%, 0%, 35%), str(it.number))))
        h(3mm)
        it.body
        let n = margin-notes.at(str(it.number), default: none)
        if n != none {
          h(4mm)
          // bottom of the empty box = baseline of the code line
          box(place(bottom + left, dy: 0.4mm,
            text(font: hand, weight: "bold", size: 14pt, fill: orange, style: "normal", n)))
        }
      }
      raw(xml, lang: "xml", block: true, theme: "xml.tmTheme")
    })
  },
))

// bottom CTA
#at(ml - 4mm, code-top + code-h + 7mm, block(width: trim-w - ml - mr + 4mm, {
  grid(columns: (1fr, 38mm), column-gutter: 6mm, align: horizon,
    {
      text(fill: paper, weight: "bold", size: 17pt, font: display, tracking: -0.2pt)[Vorne PDF. Hinten XML.\ Zusammen: E-Rechnung.]
      v(-1mm)
      text(fill: cmyk(15%, 20%, 0%, 5%), size: 10.5pt)[Du füllst vorne aus, den Rest schreiben wir. Kostenlos testen:]
      v(-1.2mm)
      text(font: display, weight: "black", size: 25pt, fill: orange, tracking: -0.4pt)[digitalrechnung.jetzt]
      v(0mm)
      set text(size: 8pt, fill: paper, weight: "semibold")
      stack(dir: ltr, spacing: 1.6mm,
        ..("ohne Konto", "Daten bleiben im Browser", "Open Source", "DIN 5008").map(t =>
          box(stroke: 0.7pt + orange, radius: 2.2mm, inset: (x: 2.2mm, y: 1.4mm), t)))
    },
    box(fill: paper, radius: 2.5mm, inset: 2mm, qr(34mm)),
  )
}))

#at(ml - 4mm, 286.5mm, block(width: trim-w - ml - mr + 4mm, text(size: 7pt, fill: cmyk(25%, 30%, 0%, 25%))[
  maltina.pro UG (haftungsbeschränkt) · Erkrather Str. 401 · 40231 Düsseldorf · hello\@maltina.pro
]))
