// Receipt of a token payment: small-amount invoice (§ 33 UStDV). The payment is already made, so
// there is no address field, payment request or EPC QR code. All texts and amounts come from
// `backend/src/receipt.rs`.
#let title = t("Rechnung", "Invoice")
#set document(title: title + " " + "{{ doc.receipt.reference }}")
#let rate = "{{ doc.receipt.vatRate }}" + "\u{a0}%"

#header()
#v(8mm)
#text(tokens.title-size + 3pt, weight: "bold", fill: tokens.title-fill, title) \
#t("Kleinbetragsrechnung nach § 33 UStDV", "Small-amount invoice under § 33 UStDV (German VAT)")
#v(6mm)
#facts-grid((
  (t("Ausstellungsdatum", "Date of issue"), date-text),
  (t("Zahlungsreferenz", "Payment reference"), "{{ doc.receipt.reference }}"),
  {% if doc.receipt.vatId %}(t("USt-IdNr.", "VAT ID"), "{{ doc.receipt.vatId }}"),
  {% endif %}{% if doc.receipt.taxNr %}(t("Steuernummer", "Tax number"), "{{ doc.receipt.taxNr }}"),
  {% endif %}))
#v(8mm)
#styled-table(
  (auto, 1fr, auto),
  (center + horizon, left + horizon, right + horizon),
  (table-head(t("Pos.", "Item")), align(left, table-head(t("Leistung", "Service"))), table-head(t("Betrag (brutto)", "Amount (gross)"))),
  ("1", "{{ doc.receipt.service }}", "{{ doc.receipt.gross }}"),
)
#v(4mm)
#sums-block(
  (t("Nettobetrag", "Net amount"), "{{ doc.receipt.net }}"),
  ((t("enthaltene USt. ", "VAT included ") + rate, "{{ doc.receipt.tax }}"),),
  t("Rechnungsbetrag", "Total"),
  "{{ doc.receipt.gross }}",
)
#v(8mm)
#t[Der Rechnungsbetrag von #"{{ doc.receipt.gross }}" enthält #rate USt.][The total of #"{{ doc.receipt.gross }}" includes #rate VAT.]

#t[Bezahlt am #date-text über Mollie. Es ist keine weitere Zahlung nötig.][Paid on #date-text via Mollie. No further payment is required.]
