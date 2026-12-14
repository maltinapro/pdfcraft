---
title: Cancelling and correcting
description: How to correct an issued invoice with a credit note – and why "Gutschrift" means something else in German VAT law.
slug: corrections
counterpart: stornieren
order: 6
updated: 2026-12-14
legal: true
review: true
---

You sent an invoice, and then you spot a mistake. It happens to everyone. This chapter shows how to correct an invoice properly. It also explains why you cannot change issued documents in digitalrechnung.jetzt.

## Correcting an invoice with a credit note {#credit-note}

#### In short

You do not change an invoice after you sent it. You create a **credit note** (in German: Stornorechnung). It names the number and date of the original invoice and reverses its amounts. Then, if needed, you write a new, correct invoice.

#### What the law says

> „(5) Eine Rechnung kann berichtigt werden, wenn
>
> a) sie nicht alle Angaben nach § 14 Abs. 4 oder § 14a des Gesetzes enthält oder
>
> b) Angaben in der Rechnung unzutreffend sind.
>
> Es müssen nur die fehlenden oder unzutreffenden Angaben durch ein Dokument, das spezifisch und eindeutig auf die Rechnung bezogen ist, übermittelt werden. Es gelten die gleichen Anforderungen an Form und Inhalt wie in § 14 des Gesetzes.“
>
> <cite>[§ 31 Abs. 5 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__31.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(5) An invoice may be corrected if a) it does not contain all the details required by § 14 (4) or § 14a of the Act, or b) details in the invoice are incorrect. Only the missing or incorrect details have to be sent, in a document that refers specifically and unambiguously to the invoice. The same requirements as to form and content apply as in § 14 of the Act."

#### What this means for you

You may correct an invoice if a detail is missing or wrong. To do so, you send a new document. This document must refer **unambiguously** to the old invoice. The safest way is to state the number and date of the old invoice.

The document must have the same form as the invoice. If the invoice was an e-invoice, the correction must be an e-invoice too.

In practice there are two ways:

1. **Correct only the wrong detail.** You send a document that refers to the invoice and only supplies the missing or wrong detail.
2. **Cancel and reissue.** You reverse the old invoice completely with a credit note. Then you write a new invoice with a new number.

digitalrechnung.jetzt supports the second way. The app has no separate document that corrects only single details.

**Watch out, easy to mix up:** in everyday German, a cancellation invoice is often called a "Gutschrift". In German VAT law, however, a Gutschrift is something quite different: an invoice that your **customer** issues for your work (self-billing). More on this under ["Gutschrift" in German VAT law](topic:corrections-self-billing).

#### How to do it in digitalrechnung.jetzt

To cancel an invoice you created with digitalrechnung.jetzt:

1. Open "Documents".
2. Tap the menu next to the invoice, or open the invoice.
3. Choose "Issue credit note".

The app opens a new credit note. It already contains:

- the recipient,
- all items of the invoice,
- "Cancelled invoice (no.)" with the invoice number,
- "Date of the original invoice".

Check the details. Under "Reason for cancellation" you can enter a "Reason (optional)", for example "Wrong unit price". Then tap "Create PDF".

You also find "Issue credit note" in the success message right after you download an invoice.

You can also create a credit note without an existing invoice. Choose "Credit note" on the start page. Then enter the number and date of the original invoice yourself. The number is required.

Good to know:

- Enter the quantities as in the original invoice. The app shows them as negative automatically.
- The PDF has the heading "Credit note". At the top it shows "Cancels invoice" and "Invoice date". The total is called "Credit amount".
- Credit note numbers start with `ST-`. The app counts them up by itself.
- If you switched on the e-invoice, the credit note gets an XML file too. It marks the document as a correction of the type "credit note" (code 381) and refers to the original invoice. "Credit note" is the technical name in the standard. It does not make the document a Gutschrift in the sense of German VAT law.

Then write the correct invoice. The quickest way: open the old invoice under "Documents" and choose "Use as template". The app copies the recipient and items. It sets the next free invoice number and today's date. Fix the mistake and create the PDF.

#### Example

You sent invoice RE-2026-012: €1,000.00 net + €190.00 VAT = €1,190.00. The agreed price, however, was €800.00 net.

1. You cancel RE-2026-012. The credit note shows: −€1,000.00 net, −€190.00 VAT, credit amount −€1,190.00.
2. You write the new invoice RE-2026-013: €800.00 net + €152.00 VAT = €952.00.
3. You send both documents to your customer.

Your customer pays €952.00. If they have already paid €1,190.00, you refund €238.00.

#### When to ask an advisor

- You want to correct only a single detail and not write a new invoice.
- The invoice belongs to an earlier year or to a VAT return you have already filed.
- The VAT amount was too high or should not have been on the invoice at all. See [Wrong VAT on an invoice](topic:corrections-wrong-vat).
- Your customer issued a Gutschrift for your work, and you think it is wrong.

## Why you cannot change issued documents {#corrections-why-no-editing}

#### In short

What you have issued must stay traceable. That is why digitalrechnung.jetzt does not change issued documents. You make corrections with a new document.

#### What the law says

> „(4) Eine Buchung oder eine Aufzeichnung darf nicht in einer Weise verändert werden, dass der ursprüngliche Inhalt nicht mehr feststellbar ist. Auch solche Veränderungen dürfen nicht vorgenommen werden, deren Beschaffenheit es ungewiss lässt, ob sie ursprünglich oder erst später gemacht worden sind.“
>
> <cite>[§ 146 Abs. 4 AO](https://www.gesetze-im-internet.de/ao_1977/__146.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An entry or a record must not be changed in such a way that the original content can no longer be determined. Nor may changes be made whose nature leaves it uncertain whether they were made originally or only later."

#### What this means for you

Your bookkeeping must show what really happened. An invoice your customer received stays as it was. If you change it quietly, it no longer matches the document your customer has. The tax office treats this as a defect.

So the rule is: you correct mistakes with a new document that refers to the old one. You keep the old document unchanged.

#### How to do it in digitalrechnung.jetzt

As soon as you create a PDF, the app stores a fixed copy of the details under "Documents". The app does not change this copy any more. For an issued document there are only these actions:

- "Create PDF again": creates the PDF once more from the stored details.
- "Use as template": copies the details into a new draft with a new number. Not available for credit notes.
- "Issue credit note" for invoices: creates a credit note.
- "Remove from list": only removes the entry from the list in your browser. PDFs you have already downloaded stay on your computer.

If you use a number that has already been issued, the app warns you. Document numbers must be unique. More on this under [Invoice number](topic:invoice-number).

Important: the "Documents" list is a working aid. It is not an archive that meets the retention rules. More on this in the chapter [Backup and retention](chapter:backup-retention).

#### Example

You notice that the customer's house number on invoice RE-2026-020 is wrong. You open the invoice under "Documents". There is no field to edit. You choose "Issue credit note" and then "Use as template". In the new invoice you fix the house number. This way RE-2026-020, the credit note and the new invoice all stay traceable.

#### When to ask an advisor

- You changed an invoice outside the app and have already sent it.
- You are not sure whether a mistake needs a correction.

## Several credit notes for one invoice {#corrections-several-credit-notes}

You do not always have to cancel a whole invoice. If, for example, only one item was charged wrongly, you can cancel just that item.

Here is how:

1. Choose "Issue credit note" for the invoice.
2. In the credit note, delete the items that were correct.
3. Adjust the quantity of the remaining items.
4. Create the PDF.

You can create several credit notes for one invoice. Under "Documents" a label next to the invoice shows the status:

- "Credit note issued": there is at least one credit note, but it does not cover the full amount.
- "Cancelled": the credit notes together cover the full amount of the invoice.

The "Cancelled" filter shows only cancelled invoices.

Example: invoice RE-2026-030 has two items: consulting €500.00 and travel costs €100.00 net. The travel costs were not agreed. You cancel only the travel costs: −€100.00 net, −€19.00 VAT, credit amount −€119.00. The invoice then shows "Credit note issued". The invoice was for €600.00 + €114.00 VAT = €714.00. Your customer pays €714.00 − €119.00 = €595.00.

## "Gutschrift" in German VAT law {#corrections-self-billing}

#### In short

A **Gutschrift** in the sense of the German VAT Act is an invoice that your **customer** issues for your work (self-billing). You must agree on this beforehand. A credit note in this app, in contrast, corrects your own invoice.

#### What the law says

> „Unbeschadet der Verpflichtungen nach Satz 2 kann eine Rechnung von einem in Satz 2 Nummer 1 oder 2 bezeichneten Leistungsempfänger für eine Lieferung oder sonstige Leistung des Unternehmers ausgestellt werden, sofern dies vorher vereinbart wurde (Gutschrift). Die Gutschrift verliert die Wirkung einer Rechnung, sobald der Empfänger der Gutschrift dem ihm übermittelten Dokument widerspricht.“
>
> <cite>[§ 14 Abs. 2 Satz 5 und 6 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "Without prejudice to the obligations under sentence 2, an invoice for a supply or other service of the business may be issued by a recipient referred to in sentence 2 number 1 or 2, provided this was agreed beforehand (Gutschrift, self-billing). The Gutschrift loses the effect of an invoice as soon as the recipient of the Gutschrift objects to the document sent to them."

#### What this means for you

With a Gutschrift in the sense of VAT law, the customer does the billing, not the supplier. An example: a publisher bills its authors' fees every month. The authors then do not write invoices themselves. Such a document must carry the word "Gutschrift" (§ 14 (4) sentence 1 no. 10 UStG).

In everyday German, many people say "Gutschrift" when they mean a cancellation invoice. This easily leads to misunderstandings. When you correct your own invoice, it is better to speak of a credit note, cancellation invoice or invoice correction.

#### How to do it in digitalrechnung.jetzt

digitalrechnung.jetzt does **not** create Gutschriften in the sense of VAT law. The "Credit note" document type always corrects your own invoice.

Two terms in the app can be confusing:

- The total on the credit note is called "Credit amount" (German: "Gutschriftsbetrag"). It means the amount your customer gets back.
- The label "Credit note issued" (German: "Gutschrift erstellt") under "Documents" means: there is a credit note for this invoice.

If you receive a Gutschrift from a customer, check it like an invoice. If it is wrong, you can object. It then loses the effect of an invoice.

#### Example

An agency agreed with you that it bills your services itself. Every month you receive a document headed "Gutschrift" for €2,000.00 + €380.00 VAT = €2,380.00. This is a Gutschrift in the sense of VAT law. You do not write your own invoice for it. If the amount is wrong, you object.

#### When to ask an advisor

- A customer wants to bill your services by self-billing (Gutschrift).
- You objected to a Gutschrift and do not know what happens next.

## Wrong VAT on an invoice {#corrections-wrong-vat}

#### In short

If your invoice shows too much VAT, you owe that amount to the tax office. This also applies if you were not allowed to show VAT at all. Correct such invoices quickly.

#### What the law says

> „(1) Hat der Unternehmer in einer Rechnung für eine Lieferung oder sonstige Leistung einen höheren Steuerbetrag, als er nach diesem Gesetz für den Umsatz schuldet, gesondert ausgewiesen (unrichtiger Steuerausweis), schuldet er auch den Mehrbetrag. Berichtigt er den Steuerbetrag gegenüber dem Leistungsempfänger, ist § 17 Abs. 1 entsprechend anzuwenden. […]
>
> (2) Wer in einer Rechnung einen Steuerbetrag gesondert ausweist, obwohl er zum gesonderten Ausweis der Steuer nicht berechtigt ist (unberechtigter Steuerausweis), schuldet den ausgewiesenen Betrag. […]“
>
> <cite>[§ 14c Abs. 1 Satz 1 und 2, Abs. 2 Satz 1 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14c.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) If the business has shown separately in an invoice for a supply or other service a higher tax amount than it owes for the transaction under this Act (incorrect tax statement), it also owes the excess amount. If it corrects the tax amount towards the recipient, § 17 (1) applies accordingly. […] (2) Anyone who shows a tax amount separately in an invoice although they are not entitled to show the tax separately (unauthorised tax statement) owes the amount shown. […]"

#### What this means for you

There are two cases:

- **Tax amount too high:** for example, you charged 19 % although 7 % would have been correct. Then you owe the 19 % until you correct the invoice.
- **Tax without entitlement:** you were not allowed to show VAT at all. This happens, for example, if you are a small business (Kleinunternehmer) and still put VAT on the invoice. Then you owe the amount shown. In this case you must apply to the tax office in writing for the correction.

Cancel the wrong invoice and write a correct one. Get advice when you do so. The details depend on the individual case.

#### How to do it in digitalrechnung.jetzt

1. Cancel the wrong invoice with "Issue credit note" (see [Correcting an invoice with a credit note](topic:credit-note)).
2. Open the old invoice and choose "Use as template".
3. Set the VAT correctly. See [VAT per item](topic:vat-per-item) and [Small business](topic:small-business).
4. Create the new invoice.

#### Example

You sold a book and charged 19 %: €100.00 + €19.00 = €119.00. The correct rate was 7 %: €100.00 + €7.00 = €107.00.

As long as the invoice stays like this, you owe the tax office €19.00. You cancel the invoice (−€119.00) and write a new one for €107.00. Then you owe only €7.00.

#### When to ask an advisor

- Always when an invoice showed VAT that was too high or not allowed. Your tax advisor knows whether an application to the tax office is needed and when the correction takes effect.
- Your customer has already claimed the excess tax from the tax office (input tax deduction).
