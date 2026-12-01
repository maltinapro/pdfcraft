// Flyer "Rechnung vorne, XML hinten" for digitalrechnung.jetzt
// Format: DIN lang (99 x 210 mm), 2 pages (front/back), bleed per print shop.
// Build: see README.md in this folder.

#import "@preview/rustycure:0.2.0": qr-code

// ---------------------------------------------------------------- setup
#let bleed = eval(sys.inputs.at("bleed", default: "3mm"))
#let trim-w = 99mm
#let trim-h = 210mm
#let safe = 6mm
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
  author: "maltina.pro UG (haftungsbeschränkt) i. G.",
  date: datetime(year: 2026, month: 12, day: 1),
)
#set text(font: sans, size: 7.5pt, fill: ink, lang: "de", hyphenate: false)
#set par(leading: 0.5em, spacing: 0.9em)

// Places content at trim coordinates (x/y measured from the trimmed edge).
#let at(x, y, body) = place(top + left, dx: bleed + x, dy: bleed + y, body)

#let mascot(width) = {
  // logo.svg is 1024 x 1024; the waving document sits in a box of
  // ~ 0.48 x 0.37 of the width, starting at (0.255, 0.172).
  let full = width / 0.48
  block(width: width, height: full * 0.37, clip: true,
    place(top + left, dx: -full * 0.255, dy: -full * 0.172,
      image("/frontend/public/logo.svg", width: full, height: full)))
}

#let qr(size, dark: navy) = qr-code(url, width: size, dark-color: rgb("#241259"), alt: url)

#let note(body, size: 11pt, fill: orange, angle: -4deg) = rotate(angle, reflow: false,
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
#place(top + left, rect(width: 100%, height: bleed + 3mm, fill: orange))

// DIN 5008 wink: fold and punch marks on the left edge
#for (y, l) in ((70mm, 3mm), (105mm, 5mm), (140mm, 3mm)) {
  at(0mm, y, line(length: l, stroke: 0.35pt + muted))
}

// header: mascot + wordmark
#at(safe - 1mm, 6.5mm, mascot(19mm))
#at(safe + 20mm, 9.5mm, block(width: 66mm)[
  #text(font: display, weight: "black", size: 14.5pt, fill: navy, tracking: -0.2pt)[digitalrechnung#text(fill: orange)[.]jetzt]
  #v(-1.6mm)
  #text(size: 6.8pt, fill: muted)[E-Rechnungen schreiben, ohne Kopfschmerzen.]
])

// sender line + address field
#at(safe, 25mm, block(width: 52mm)[
  #text(size: 5.2pt, fill: muted)[#underline(offset: 1.2pt, stroke: 0.3pt + muted)[digitalrechnung.jetzt · Erkrather Str. 401 · 40231 Düsseldorf]]
  #v(0.6mm)
  #set par(leading: 0.42em)
  #text(size: 8.5pt, weight: "semibold")[Dich]\
  #text(size: 7.5pt, fill: muted)[(ja, genau dich)]\
  #text(size: 7.5pt)[Schreibtisch, neben dem Papierstapel]\
  #text(size: 7.5pt)[00000 Überall]
])

// info block
#at(62mm, 27mm, block(width: 31mm, {
  set text(size: 6.3pt)
  grid(columns: (auto, 1fr), column-gutter: 1.5mm, row-gutter: 1.35mm,
    text(fill: muted)[Rechnung Nr.], align(right, text(weight: "semibold")[2027-0001]),
    text(fill: muted)[Datum], align(right, text(weight: "semibold")[01.01.2027\*]),
    text(fill: muted)[Kunden-Nr.], align(right, text(weight: "semibold")[neugierig]),
    text(fill: muted)[Leistung], align(right, text(weight: "semibold")[ab sofort]),
  )
}))

// title
#at(safe, 49mm, text(font: display, weight: "black", size: 31pt, fill: navy, tracking: -0.6pt)[Rechnung])
#at(60.5mm, 47mm, note(size: 10.5pt, angle: -8deg)[mit XML\ im Bauch!])

#at(safe, 63.5mm, block(width: trim-w - 2 * safe, text(size: 7pt)[
  Für deine nächste Rechnung berechnen wir dir folgende Leistungen:
]))

// items table
#let items = (
  ([Direkt auf dem Papier ausfüllen], [Ins PDF klicken, tippen, fertig. Live-Vorschau.]),
  ([ZUGFeRD & XRechnung inklusive], [XML nach EN 16931 wird automatisch eingebettet.]),
  ([Kein Konto, keine Installation], [Läuft einfach im Browser, auch am Handy.]),
  ([Deine Daten bleiben bei dir], [Gespeichert nur in deinem Browser, nicht bei uns.]),
  ([Rechnung, Angebot & Co.], [6 Dokumentarten, DIN 5008, Logo, Deutsch/Englisch.]),
  ([Open Source], [Offen, nachvollziehbar, gehostet in Deutschland.]),
)
#at(safe, 69mm, block(width: trim-w - 2 * safe, {
  set text(size: 6.8pt)
  table(
    columns: (7mm, 1fr, 13mm),
    inset: (x: 1.2mm, y: 1.45mm),
    stroke: none,
    fill: (_, y) => if y > 0 and calc.even(y) { zebra },
    align: (x, _) => if x == 2 { right + horizon } else { left + horizon },
    table.header(
      ..([Pos.], [Leistung], [Betrag]).map(h => text(size: 5.8pt, weight: "bold", fill: navy, upper(h))),
    ),
    table.hline(stroke: 0.6pt + navy),
    ..items.enumerate().map(((i, (t, d))) => (
      text(fill: muted)[#(i + 1)],
      [#text(weight: "semibold", size: 7.2pt)[#t]\ #v(-1.2mm)#text(size: 6pt, fill: muted)[#d]],
      [0,00~€],
    )).flatten(),
    table.hline(stroke: 0.4pt + hair),
  )
}))

// stamp
#at(safe + 4mm, 119mm, rotate(-10deg, box(
  stroke: 1.1pt + orange, radius: 2.2mm, inset: (x: 2.2mm, y: 1.4mm),
  box(stroke: 0.4pt + orange, radius: 1.4mm, inset: (x: 1.6mm, y: 1.2mm),
  text(fill: orange, weight: "black", tracking: 0.8pt, stack(dir: ttb, spacing: 1.1mm,
    align(center, text(size: 8.5pt)[E-RECHNUNG]),
    align(center, text(size: 5pt, weight: "bold")[ZUGFeRD · XRECHNUNG]),
    align(center, text(size: 5pt, weight: "bold")[EN 16931 ✓]),
  ))),
)))

// totals
#at(51mm, 118mm, block(width: trim-w - safe - 51mm, {
  set text(size: 6.6pt)
  grid(columns: (1fr, auto), row-gutter: 1.3mm,
    text(fill: muted)[Netto], [0,00~€],
    text(fill: muted)[USt. 19~%], [0,00~€],
  )
  v(0.4mm)
  box(width: 100%, fill: navy, radius: 1.2mm, inset: (x: 2mm, y: 2mm),
    grid(columns: (1fr, auto),
      text(fill: paper, weight: "bold", size: 7.5pt)[Gesamt],
      text(fill: paper, weight: "black", size: 9.5pt)[0,00~€],
    ))
}))
#at(31mm, 136.5mm, note(size: 10pt, angle: -3deg)[Ausprobieren kostet dich keinen Cent.\*\*])

// payment block
#at(safe, 147mm, block(width: trim-w - 2 * safe, {
  line(length: 100%, stroke: 0.4pt + hair)
  v(1.5mm)
  grid(columns: (23mm, 1fr), column-gutter: 3mm, align: horizon,
    qr(23mm),
    {
      text(size: 5.8pt, weight: "bold", fill: navy, tracking: 0.6pt)[ZAHLUNGSART: NEUGIER]
      v(-0.6mm)
      text(size: 6.8pt)[Scannen statt überweisen. Oder einfach eintippen:]
      v(-0.4mm)
      text(font: display, weight: "black", size: 12.3pt, fill: orange, tracking: -0.2pt)[digitalrechnung.jetzt]
      v(-1.2mm)
      text(size: 6pt, fill: muted)[Verwendungszweck: deine erste E-Rechnung]
    },
  )
}))

// turn-over hint
#at(safe, 176mm, block(width: trim-w - 2 * safe, align(center, rotate(-2deg, reflow: false, {
  text(font: hand, weight: "bold", size: 15pt, fill: violet)[Dreh mich um! ↻]
  linebreak()
  v(-1.2mm)
  text(font: hand, size: 9.5pt, fill: violet)[Hinten steht, wie Maschinen diese Rechnung lesen.]
}))))

// footnotes
#at(safe, 195mm, block(width: trim-w - 2 * safe, {
  set text(size: 5pt, fill: muted)
  set par(leading: 0.42em)
  [\* E-Rechnungspflicht (B2B, Inland): ab 1.1.2027 für Unternehmen mit mehr als 800.000~€ Vorjahresumsatz, ab 1.1.2028 für alle. \
   \*\* Testen ist kostenlos, die PDFs tragen dann das Wasserzeichen „Entwurf“. Ohne Wasserzeichen mit gekauftem Zugang.]
}))

// ---------------------------------------------------------------- BACK
#pagebreak()
#set page(fill: navy)

#at(safe, 7mm, note(size: 13pt, angle: -3deg)[Umgedreht?])
#at(safe, 14mm, block(width: trim-w - 2 * safe - 20mm, text(fill: paper, weight: "bold", size: 10.5pt, font: display)[
  Gleiche Rechnung. Diesmal so, wie Buchhaltungs-Software sie liest.
]))
#at(trim-w - safe - 17mm, 6mm, rotate(8deg, mascot(17mm)))

// code window
#let xml = read("factur-x-excerpt.xml").trim()
#let code-top = 29mm
#let code-h = 124mm
#at(safe - 2mm, code-top, block(
  width: trim-w - 2 * safe + 4mm, height: code-h,
  fill: navy-2, radius: 2.5mm, clip: true, {
    set block(spacing: 0pt)
    // title bar
    block(width: 100%, fill: cmyk(55%, 70%, 0%, 60%), inset: (x: 2.5mm, y: 1.8mm), {
      grid(columns: (auto, 1fr, auto), column-gutter: 1mm, align: horizon,
        stack(dir: ltr, spacing: 1.1mm,
          circle(radius: 0.9mm, fill: orange),
          circle(radius: 0.9mm, fill: cmyk(0%, 20%, 80%, 0%)),
          circle(radius: 0.9mm, fill: cmyk(45%, 0%, 40%, 0%))),
        align(center, text(font: mono, size: 6pt, fill: cmyk(20%, 25%, 0%, 10%))[factur-x.xml]),
        text(font: mono, size: 5pt, fill: cmyk(30%, 35%, 0%, 20%))[UTF-8],
      )
    })
    pad(x: 1.8mm, y: 1.6mm, {
      // raw defaults to DejaVu Sans Mono at 0.8em; override both
      // no programming ligatures: "<!--" must stay "<!--"
      show raw: set text(font: mono, size: 5.6pt, weight: "medium", fill: paper,
        ligatures: false, features: ("calt": 0))
      set par(leading: 0.4em, spacing: 0.4em)
      // hand-written margin notes next to single XML lines
      // (Kalam has no arrow glyph, so the arrow comes from Inter)
      let arrow = text(font: sans, weight: "bold", size: 7pt, baseline: -0.3pt)[←]
      let notes-by-text = (
        ("<ram:ID>2027-0001", [#arrow steht vorne auch!]),
        ("<ram:Name>Dich<", [#arrow das bist du!]),
        ("<ram:DuePayableAmount>", [#arrow echt!]),
      )
      let margin-notes = (:)
      for (i, l) in xml.split("\n").enumerate() {
        for (needle, n) in notes-by-text {
          if l.contains(needle) { margin-notes.insert(str(i + 1), n) }
        }
      }
      show raw.line: it => {
        box(width: 3.6mm, align(right, text(fill: cmyk(35%, 45%, 0%, 35%), str(it.number))))
        h(1.6mm)
        it.body
        let n = margin-notes.at(str(it.number), default: none)
        if n != none {
          h(2mm)
          box(place(horizon + left, dy: -0.4mm,
            text(font: hand, weight: "bold", size: 9pt, fill: orange, style: "normal", n)))
        }
      }
      raw(xml, lang: "xml", block: true, theme: "xml.tmTheme")
    })
  },
))

// bottom CTA
#at(safe, code-top + code-h + 5mm, block(width: trim-w - 2 * safe, {
  grid(columns: (1fr, 22mm), column-gutter: 3mm, align: horizon,
    {
      text(fill: paper, weight: "bold", size: 8.6pt, font: display)[Vorne PDF. Hinten XML.\ Zusammen: E-Rechnung.]
      v(-0.2mm)
      text(fill: cmyk(15%, 20%, 0%, 5%), size: 6.5pt)[Füll die Vorderseite aus, den Rest schreiben wir. Kostenlos testen unter:]
      v(-0.4mm)
      text(font: display, weight: "black", size: 12.3pt, fill: orange, tracking: -0.2pt)[digitalrechnung.jetzt]
    },
    box(fill: paper, radius: 1.8mm, inset: 1mm, qr(20mm)),
  )
}))

#at(safe, 194mm, block(width: trim-w - 2 * safe, {
  set text(size: 5.4pt, fill: paper, weight: "semibold")
  stack(dir: ltr, spacing: 1.2mm,
    ..("ohne Konto", "Daten bleiben im Browser", "Open Source", "DIN 5008").map(t =>
      box(stroke: 0.5pt + orange, radius: 1.5mm, inset: (x: 1.4mm, y: 0.9mm), t)))
}))
#at(safe, 201.5mm, block(width: trim-w - 2 * safe, text(size: 4.6pt, fill: cmyk(25%, 30%, 0%, 25%))[
  maltina.pro UG (haftungsbeschränkt) i. G. · Erkrather Str. 401 · 40231 Düsseldorf · hello\@maltina.pro
]))
