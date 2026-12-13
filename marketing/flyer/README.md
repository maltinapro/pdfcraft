# Print flyer (DIN A4) and cover letter

A two-sided flyer for https://digitalrechnung.jetzt/, written in Typst like the product's own PDFs, plus a one-page cover letter (`anschreiben.typ`) that goes into a window envelope together with the flyer, e.g. for hand-delivering it to local businesses in Düsseldorf.

- **Front:** a parody of an invoice, laid out like a real one after DIN 5008 Form B: letterhead, address field from 45 mm, info block at 125/50 mm, fold marks at 105/210 mm and a punch mark at 148.5 mm. The line items are the product's benefits, each at 0,00 €. It also has a stamp and a QR code with the payment method "Neugier".
- **Back:** "Umgedreht?" The same invoice as an e-invoice. A code-editor window shows an annotated excerpt of the real ZUGFeRD/Factur-X XML, with a call to action, the URL and a QR code.

| File | Purpose |
|---|---|
| `flyer-a4-druck.pdf` | Print file: 216 × 303 mm = DIN A4 210 × 297 mm + 3 mm bleed on every side, 2 pages (front, back) |
| `flyer-a4-vorschau.pdf` | Same pages at trim size, without bleed (for screens) |
| `flyer.typ` | Source |
| `maltina-logo.svg` | maltina.pro company logo, unchanged copy of `assets/logo.svg` from the private repository `maltinapro/homepage`; `anschreiben.typ` drops its dark corner paths (only visible on the website's dark background) |
| `mascot.svg` | Mascot from `frontend/public/logo.svg` without sticker outline and wordmark (group `mascot`); `flyer.typ` draws its outline white on the dark back |
| `factur-x-excerpt.xml` | XML shown on the back (shortened, comments added) |
| `invoice-request.json` | Request that produced the original XML (`POST /v1/invoices`) |
| `xml.tmTheme` | Syntax colours for the XML |
| `anschreiben-a4.pdf` | Cover letter, DIN A4, 1 page, generic address ("An die Chefin oder den Chef … gleich hier um die Ecke") |
| `anschreiben.typ` | Source of the cover letter |
| `empfaenger.beispiel.csv` | Example recipient list for personalised letters (fictitious data) |
| `build.sh` | Downloads the fonts once into `fonts/` (ignored by Git) and builds the flyer PDFs and the cover letter |

## Build

```bash
marketing/flyer/build.sh                       # needs the Typst CLI (0.15) on PATH
TYPST=/path/to/typst BLEED=1mm marketing/flyer/build.sh   # other binary / other bleed
```

Cover letter options (environment variables of `build.sh`):

```bash
SIGNER="Maltina Muster" marketing/flyer/build.sh          # name in the signature (default "Ihr maltina.pro-Team")
LETTER_DATE=2027-01-15 marketing/flyer/build.sh           # letter date (default: today)
RECIPIENTS=marketing/flyer/empfaenger.csv marketing/flyer/build.sh   # also writes anschreiben-a4-serie.pdf
```

Fonts (all SIL Open Font License): Inter 4.1, JetBrains Mono 2.304 and Kalam. The QR code uses the vendored `@preview/rustycure` package from `backend/vendor/typst-packages`.

## Printing

- Format: DIN A4, 210 × 297 mm, portrait, printed on both sides (4/4). A4 because invoices are A4: the front should look and feel like a real invoice. Page 1 is the front and page 2 is the back.
- Bleed is 3 mm by default. If the print shop asks for a different bleed (for example 1 mm or 2 mm), rebuild with `BLEED=1mm`. Text stays at least 8 mm inside the trim edge.
- The back is navy all the way to the edge, so the bleed matters there.
- Paper: 170–250 g/m² matte or silk (lighter paper feels more like a real invoice, heavier paper feels more like a flyer). The flyer has no crop marks and is not exported as PDF/X. The brand colours are defined in CMYK; the syntax colours of the XML are RGB, and the print shop converts them.
- Check the QR codes on a print proof (both point to `https://digitalrechnung.jetzt/`).

## Cover letter

`anschreiben.typ` is a maltina.pro letter (company logo and wordmark in the letterhead, coloured in the logo palette: plum `#5B1F55`, pink `#F062A8`) that introduces maltina.pro as a small start-up from Düsseldorf and its product digitalrechnung.jetzt (the product name; PDFCraft is only the GitHub project, see `AGENTS.md`), whose mascot waves from the call-to-action box: e-invoices (ZUGFeRD, XRechnung) first, then the other features (editing on the paper, other document types, reading received e-invoices, customers and articles, ZIP/REST API) and the values (data stays in the browser, open source, from Düsseldorf, fair). It uses the formal "Sie"; its PS jokes that the flyer says "du".

- **Layout:** DIN 5008 Form B like the product's PDFs: address field 45 mm from the top and 25 mm from the left (return line, a "KEINE RECHNUNG · VERSPROCHEN" note in the endorsement zone, then the address), info block at 125/50 mm, fold marks at 105/210 mm and a punch mark at 148.5 mm. Nothing runs to the paper edge, so any office printer works (colour recommended, 80–100 g/m²).
- **Personalised letters:** copy `empfaenger.beispiel.csv` to `empfaenger.csv` (ignored by Git, like `anschreiben-a4-serie.pdf`), one row per business, `;`-separated (the Excel default for German locales), saved as UTF-8. Columns: `firma` (bold first line), `zusatz` (e.g. `z. Hd. Frau …`, may be empty), `strasse`, `ort`, `anrede` (e.g. `Guten Tag Frau Schmitz,`; empty = `Guten Tag aus der Nachbarschaft,`). The file must be inside the repository because Typst only reads files below its root.

### Envelope and packing

- **DL window envelope (110 × 220 mm, window on the left):** fold the letter in a Z-fold (letterfold) at the fold marks so the address field faces outward, and fold the flyer the same way behind it. A flyer on 170 g/m² or heavier should be creased by the print shop first (it has the same fold marks).
- **C4 window envelope (229 × 324 mm):** letter and flyer go in unfolded; the address sits in the window as well. This is the better choice for a heavy flyer and looks more valuable.
- Put the letter in front (address towards the window) and the flyer behind it, front side (the invoice) facing the letter, so the reader sees the joke invoice first.
- Hand delivery needs no stamp. Do not put advertising into mailboxes marked "Keine Werbung" (or similar); that is not allowed in Germany.

The legal statements in the letter (deadlines, exceptions) follow the landing page and `/e-rechnungspflicht/`; update the letter when they change. Unlike the imprint, the letter names the company without "i. G." (on purpose). It has not been reviewed by a lawyer.

## Updating the XML

The excerpt comes from a real backend render: start the backend with a service token, send `invoice-request.json` to `POST /v1/invoices` and extract `factur-x.xml` from the PDF. Then shorten it by hand. The margin notes on the back attach to the lines that contain `<ram:ID>2027-0001`, `<ram:Name>Dich<` and `<ram:DuePayableAmount>`. The excerpt has to fit the code window (about 51 lines; lines up to about 90 characters).

## Content

The claims follow the landing page (free test with the "Entwurf" watermark, no account, data in the browser, open source, DIN 5008, six document types, DE/EN, hosting in Germany) and the e-invoicing deadlines on `/e-rechnungspflicht/`. Update the flyer when these change. The legal wording (footnotes, imprint line) has not been reviewed by a lawyer.
