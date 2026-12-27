// Confirmation of receipt of a withdrawal (§ 356a BGB). The page shows the same texts, which come
// from `backend/src/withdrawal.rs`.
#let title = t("Eingangsbestätigung deines Widerrufs", "Confirmation of receipt of your withdrawal")
#set document(title: title + " " + "{{ doc.withdrawal.reference }}")

#header()
#v(8mm)
#text(tokens.title-size + 3pt, weight: "bold", fill: tokens.title-fill, title)
#v(6mm)
#facts-grid((
  (t("Eingegangen am", "Received on"), "{{ doc.withdrawal.received }}"),
  (t("Zahlungs-ID bzw. Token", "Payment ID or token"), "{{ doc.withdrawal.reference }}"),
), columns: 2)
#v(8mm)
*#t("Deine Erklärung", "Your declaration")*

#"{{ doc.withdrawal.declaration }}"
#v(4mm)
*#t("Bearbeitung", "What happens now")*

#"{{ doc.withdrawal.status }}"

#t[Fragen zu deinem Widerruf: hello\@maltina.pro][Questions about your withdrawal: hello\@maltina.pro]
