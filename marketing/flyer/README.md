# Print flyer (DIN A4)

A two-sided flyer for https://digitalrechnung.jetzt/, written in Typst like the product's own PDFs.

- **Front:** a parody of an invoice, laid out like a real one after DIN 5008 Form B: letterhead, address field from 45 mm, info block at 125/50 mm, fold marks at 105/210 mm and a punch mark at 148.5 mm. The line items are the product's benefits, each at 0,00 €. It also has a stamp and a QR code with the payment method "Neugier".
- **Back:** "Umgedreht?" The same invoice as an e-invoice. A code-editor window shows an annotated excerpt of the real ZUGFeRD/Factur-X XML, with a call to action, the URL and a QR code.

| File | Purpose |
|---|---|
| `flyer-a4-druck.pdf` | Print file: 216 × 303 mm = DIN A4 210 × 297 mm + 3 mm bleed on every side, 2 pages (front, back) |
| `flyer-a4-vorschau.pdf` | Same pages at trim size, without bleed (for screens) |
| `flyer.typ` | Source |
| `mascot.svg` | Mascot from `frontend/public/logo.svg` without sticker outline and wordmark (paths 5–14); `flyer.typ` draws its outline white on the dark back |
| `factur-x-excerpt.xml` | XML shown on the back (shortened, comments added) |
| `invoice-request.json` | Request that produced the original XML (`POST /v1/invoices`) |
| `xml.tmTheme` | Syntax colours for the XML |
| `build.sh` | Downloads the fonts once into `fonts/` (ignored by Git) and builds both PDFs |

## Build

```bash
marketing/flyer/build.sh                       # needs the Typst CLI (0.15) on PATH
TYPST=/path/to/typst BLEED=1mm marketing/flyer/build.sh   # other binary / other bleed
```

Fonts (all SIL Open Font License): Inter 4.1, JetBrains Mono 2.304 and Kalam. The QR code uses the vendored `@preview/rustycure` package from `backend/vendor/typst-packages`.

## Printing

- Format: DIN A4, 210 × 297 mm, portrait, printed on both sides (4/4). A4 because invoices are A4: the front should look and feel like a real invoice. Page 1 is the front and page 2 is the back.
- Bleed is 3 mm by default. If the print shop asks for a different bleed (for example 1 mm or 2 mm), rebuild with `BLEED=1mm`. Text stays at least 8 mm inside the trim edge.
- The back is navy all the way to the edge, so the bleed matters there.
- Paper: 170–250 g/m² matte or silk (lighter paper feels more like a real invoice, heavier paper feels more like a flyer). The flyer has no crop marks and is not exported as PDF/X. The brand colours are defined in CMYK; the syntax colours of the XML are RGB, and the print shop converts them.
- Check the QR codes on a print proof (both point to `https://digitalrechnung.jetzt/`).

## Updating the XML

The excerpt comes from a real backend render: start the backend with a service token, send `invoice-request.json` to `POST /v1/invoices` and extract `factur-x.xml` from the PDF. Then shorten it by hand. The margin notes on the back attach to the lines that contain `<ram:ID>2027-0001`, `<ram:Name>Dich<` and `<ram:DuePayableAmount>`. The excerpt has to fit the code window (about 51 lines; lines up to about 90 characters).

## Content

The claims follow the landing page (free test with the "Entwurf" watermark, no account, data in the browser, open source, DIN 5008, six document types, DE/EN, hosting in Germany) and the e-invoicing deadlines on `/e-rechnungspflicht/`. Update the flyer when these change. The legal wording (footnotes, imprint line) has not been reviewed by a lawyer.
