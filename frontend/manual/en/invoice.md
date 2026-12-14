---
title: Writing an invoice
description: The mandatory details of an invoice under § 14 UStG as a checklist, plus invoice number, dates, service date, recipient, items and small invoices.
slug: invoice
counterpart: rechnung
order: 3
updated: 2026-12-14
legal: true
review: true
---

In this chapter you write an invoice. You learn which details belong on every invoice. And you see where you enter these details in digitalrechnung.jetzt.

You enter your own details only once. The chapter [Sender & look](chapter:sender) explains this. VAT is explained in the chapter on VAT, for example in the section [VAT rates](topic:vat-per-item).

## Creating an invoice step by step {#invoice-step-by-step}

Open the app at [/app/](/app/). On the start page, choose "Invoice". The editor has four areas:

1. "Sender & look": your company details, bank, logo and design.
2. "Recipient": your customer.
3. "Details": invoice number, date, service date and payment term.
4. "Items": what you sold or did.

On the right you see a preview of the PDF. It changes while you type. Click an area in the preview. The app then jumps to the matching form.

If something is missing, the app shows a list of hints. A click on a hint takes you to the field. Finally you click "Create PDF". The app then saves the invoice under "Documents".

In the free version the PDFs carry the watermark "Draft". With a purchased access it goes away.

## Checklist: what belongs on every invoice {#invoice-checklist}

#### In short

The German VAT Act (UStG) lists ten mandatory details for invoices. If one of them is missing, your customer may have problems with the input tax deduction. "Input tax deduction" means: your customer gets the VAT on your invoice back from the tax office.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
>
> - 1\. den vollständigen Namen und die vollständige Anschrift des leistenden Unternehmers und des Leistungsempfängers,
> - 2\. die dem leistenden Unternehmer vom Finanzamt erteilte Steuernummer oder die ihm vom Bundeszentralamt für Steuern erteilte Umsatzsteuer-Identifikationsnummer,
> - 3\. das Ausstellungsdatum,
> - 4\. eine fortlaufende Nummer mit einer oder mehreren Zahlenreihen, die zur Identifizierung der Rechnung vom Rechnungsaussteller einmalig vergeben wird (Rechnungsnummer),
> - 5\. die Menge und die Art (handelsübliche Bezeichnung) der gelieferten Gegenstände oder den Umfang und die Art der sonstigen Leistung,
> - 6\. den Zeitpunkt der Lieferung oder sonstigen Leistung; in den Fällen des Absatzes 5 Satz 1 den Zeitpunkt der Vereinnahmung des Entgelts oder eines Teils des Entgelts, sofern der Zeitpunkt der Vereinnahmung feststeht und nicht mit dem Ausstellungsdatum der Rechnung übereinstimmt,
> - 7\. das nach Steuersätzen und einzelnen Steuerbefreiungen aufgeschlüsselte Entgelt für die Lieferung oder sonstige Leistung (§ 10) sowie jede im Voraus vereinbarte Minderung des Entgelts, sofern sie nicht bereits im Entgelt berücksichtigt ist,
> - 8\. den anzuwendenden Steuersatz sowie den auf das Entgelt entfallenden Steuerbetrag oder im Fall einer Steuerbefreiung einen Hinweis darauf, dass für die Lieferung oder sonstige Leistung eine Steuerbefreiung gilt,
> - 9\. in den Fällen des § 14b Abs. 1 Satz 5 einen Hinweis auf die Aufbewahrungspflicht des Leistungsempfängers und
> - 10\. in den Fällen der Ausstellung der Rechnung durch den Leistungsempfänger oder durch einen von ihm beauftragten Dritten gemäß Absatz 2 Satz 5 die Angabe „Gutschrift”.
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: 1. the full name and the full address of the supplier and of the recipient of the service; 2. the tax number issued to the supplier by the tax office or the VAT identification number issued to the supplier by the Federal Central Tax Office; 3. the date of issue; 4. a consecutive number with one or more series of numbers that the issuer assigns once to identify the invoice (invoice number); 5. the quantity and the type (customary trade name) of the goods supplied or the scope and the type of the other service; 6. the date of the supply or other service; in the cases of paragraph 5 sentence 1, the date on which the payment or part of the payment is received, if that date is known and differs from the date of issue of the invoice; 7. the payment for the supply or other service (§ 10), broken down by tax rates and individual tax exemptions, and any reduction of the payment agreed in advance, unless it is already included in the payment; 8. the applicable tax rate and the tax amount on the payment or, in the case of a tax exemption, a note that a tax exemption applies to the supply or other service; 9. in the cases of § 14b (1) sentence 5, a note on the recipient's obligation to keep the invoice; and 10. where the invoice is issued by the recipient of the service or by a third party commissioned by the recipient under paragraph 2 sentence 5, the word 'Gutschrift' (self-billing). […]"

#### What this means for you

The list sounds long. But the app fills in most points for you. This table shows where you find each detail:

| No. | Detail | In the app |
| --- | --- | --- |
| 1 | Name and address of you and your customer | "Company" and "Recipient": Name, Street, Postcode / city |
| 2 | Tax number or VAT ID | "Company": "Tax number" or "VAT ID" |
| 3 | Date of issue | "Details": "Invoice date" |
| 4 | Invoice number | "Details": "Invoice number" |
| 5 | Quantity and type of the service | "Items": "Description", "Quantity", "Unit" |
| 6 | Date of the service | "Details": "Date of service" or "Service period" |
| 7 | Payment broken down by tax rates | "Items": "Unit price (net)" and "VAT"; the app calculates the totals |
| 8 | Tax rate and tax amount, or a note on the tax exemption | "Items": "VAT"; the app prints rate, amount or note |
| 9 | Note on the customer's obligation to keep the invoice | only in special cases; write it into the "Closing text" yourself |
| 10 | The word "Gutschrift" | only if your customer issues the invoice; the app does not offer this |

Some points need an explanation:

- **No. 6, second part:** This concerns invoices for a down payment before the service. The app has no field of its own for this. In this case, ask your tax advisor.
- **No. 7, reduction:** Did you agree on a cash discount (Skonto) or a rebate in advance? Then it must be on the invoice. The app has no field of its own for it. Write it into the "Closing text", for example "2 % cash discount for payment within 7 days".
- **No. 9:** This applies to work on a property for private persons. Examples are trade work on a house. Then the invoice must say: the customer must keep it for two years. Write this into the "Closing text".
- **No. 10:** "Gutschrift" here means: your customer writes the invoice for you. A cancellation invoice is something else. More under [Cancellation invoice](topic:credit-note).

For tax rates, tax exemptions and reverse charge, read [VAT rates](topic:vat-per-item), [Tax-exempt sales](topic:tax-exempt) and [Reverse charge](topic:reverse-charge).

#### How to do it in digitalrechnung.jetzt

The app helps you with the mandatory details:

- Without your name, your street and your city it creates no PDF.
- Without the customer's name, street and city it creates no PDF.
- Without at least one item it creates no PDF.
- It calculates net amount, VAT and total amount.
- It reports an error if both tax number and VAT ID are missing.

What the app does not check: whether your descriptions are precise enough. And whether a special case like no. 9 applies to you.

#### Example

You design a website for Kunde AG. Your invoice shows:

- at the top your name and your address, in the address field Kunde AG,
- your VAT ID DE123456789,
- invoice date 31.03.2026, invoice number 2026-007,
- period of service 01.03.2026 – 31.03.2026,
- the item "Website design, 1 flat rate, €1,000.00",
- "Total net" €1,000.00, "plus VAT 19 %" €190.00, "Total amount" €1,190.00.

With this, all mandatory details are covered.

#### When to ask an advisor

Ask your tax advisor about down payments, work on a property for private persons and self-billing (Gutschrift). Also ask if your customer rejects an invoice because of missing details.

## Invoice number {#invoice-number}

#### In short

Every invoice needs its own number. It may appear only once. The numbers should be consecutive.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 4\. eine fortlaufende Nummer mit einer oder mehreren Zahlenreihen, die zur Identifizierung der Rechnung vom Rechnungsaussteller einmalig vergeben wird (Rechnungsnummer),
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 4 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: […] 4. a consecutive number with one or more series of numbers that the issuer assigns once to identify the invoice (invoice number), […]"

#### What this means for you

"Assigns once" means: no number may appear twice. This is the most important rule.

"Consecutive" means: the numbers follow a fixed series. For example 2026-001, 2026-002, 2026-003.

"One or more series of numbers" means: you may have several number ranges. For example one per year or one per branch. Letters are allowed too, such as "RE-2026-001".

Gaps in the series are not automatically a mistake. The law says nothing about this explicitly. But you should be able to explain a gap. For example, if you skipped a number by accident. In such a case, write down the reason.

#### How to do it in digitalrechnung.jetzt

The number is in the "Details" area in the "Invoice number" field. At the start the app suggests "2026-001", that is the year and a running number.

After "Create PDF" the app increases the number in the draft by one. 2026-007 becomes 2026-008. Leading zeros stay. If your number does not end in digits, the app does not count up. Then you change the number yourself.

Each document type has its own number range. Offers, for example, start with "AN-", cancellation invoices with "ST-". Invoices have no letters before the year.

Have you already used a number for an invoice? Then the app warns: "Number 2026-007 was already issued – document numbers must be unique".

The app does not detect the new year on its own. In January, change the number yourself, for example to "2027-001".

**Use as template:** You can use an issued invoice as the template for a new one. This saves time for customers who get the same thing every month.

1. Open "Documents".
2. Open the menu of the invoice or the invoice itself.
3. Choose "Use as template".

The app takes over the recipient and the items. It sets today's date. It resets the service date and the due date. As the number it takes the next free number: the highest issued number plus one. A message with the new number appears at the bottom. With "Undo" you get your old draft back. Cancellation invoices cannot be used as a template.

#### Example

Your last invoice had the number 2026-011. On invoice 2026-004 you choose "Use as template". The new invoice gets the number 2026-012.

#### When to ask an advisor

Ask your tax advisor if you have gaps in your numbers and do not know why. Also ask if you write invoices with several programs. Then numbers can be duplicated.

## Invoice date {#invoice-date}

#### In short

Every invoice needs the date on which you issue it.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 3\. das Ausstellungsdatum,
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 3 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: […] 3. the date of issue, […]"

#### What this means for you

The date of issue is the day on which you write the invoice. It is not the day of your service. The service date is a separate detail, see [Service date](topic:service-date).

The due date also depends on the invoice date. More under [Payment term and default](topic:payment-terms).

#### How to do it in digitalrechnung.jetzt

The "Invoice date" field is in the "Details" area. For a new invoice it shows today's date. Still check it before "Create PDF". An old draft can have an old date.

#### Example

You work for a customer in March. On 2 April you write the invoice. The invoice date is 02.04.2026. The period of service is March.

## Service date or service period {#service-date}

#### In short

The invoice must say when you delivered or performed the service. This can be one day or a period. The month is enough too.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 6\. den Zeitpunkt der Lieferung oder sonstigen Leistung; […]
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 6 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: […] 6. the date of the supply or other service; […]"

> „(4) Als Zeitpunkt der Lieferung oder sonstigen Leistung (§ 14 Abs. 4 Satz 1 Nr. 6 des Gesetzes) kann der Kalendermonat angegeben werden, in dem die Leistung ausgeführt wird.“
>
> <cite>[§ 31 Abs. 4 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__31.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) As the date of the supply or other service (§ 14 (4) sentence 1 no. 6 of the Act), the calendar month in which the service is performed may be stated."

#### What this means for you

"Supply" (Lieferung) means: you sell goods. "Other service" (sonstige Leistung) means: you provide a service, for example consulting.

The service date must be on the invoice even if it is the same as the invoice date. For work over several days, state a period. Instead of a date, the calendar month is enough too.

#### How to do it in digitalrechnung.jetzt

In the "Details" area, at "Service date or period", you choose:

- "Single service date": then you enter a "Date of service". If you leave it empty, the app uses the invoice date.
- "Service period": then you enter "Service period from" and "Service period to". Both fields are needed. The end must not be before the start.

On the invoice, both appear under the heading "Period of service".

There is no field of its own for a whole month. Choose "Service period" and enter the first and the last day of the month.

#### Example

In March 2026 you look after a customer's website. You choose "Service period" from 01.03.2026 to 31.03.2026. The invoice shows "Period of service 01.03.2026 – 31.03.2026".

#### When to ask an advisor

Ask your tax advisor about down payments before the service. Special rules for the date apply then.

## Name and address of the recipient {#recipient-address}

#### In short

The invoice must show the full name and the full address of your customer.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
>
> - 1\. den vollständigen Namen und die vollständige Anschrift des leistenden Unternehmers und des Leistungsempfängers,
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 1 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: 1. the full name and the full address of the supplier and of the recipient of the service, […]"

> „(2) Den Anforderungen des § 14 Abs. 4 Satz 1 Nr. 1 des Gesetzes ist genügt, wenn sich auf Grund der in die Rechnung aufgenommenen Bezeichnungen der Name und die Anschrift sowohl des leistenden Unternehmers als auch des Leistungsempfängers eindeutig feststellen lassen.“
>
> <cite>[§ 31 Abs. 2 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__31.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(2) The requirements of § 14 (4) sentence 1 no. 1 of the Act are met if the name and the address of both the supplier and the recipient of the service can be clearly determined from the designations included in the invoice."

#### What this means for you

The "recipient of the service" (Leistungsempfänger) is your customer. Write their name exactly as it is officially. For companies the legal form belongs to it, for example "Kunde AG".

The address must make the customer clearly identifiable. Street, house number, postcode and city belong to it.

#### How to do it in digitalrechnung.jetzt

In the "Recipient" area you enter:

- "Name",
- "Street / house number",
- "Postcode / city", for example "54321 Kundenstadt",
- "Country", see [Country of the recipient](topic:recipient-country).

Name, street and city are required. "E-mail", "VAT ID" and "Leitweg ID / buyer reference" are optional. You need the customer's VAT ID for reverse charge, for example, see [Customer's VAT ID](topic:customer-vat-id). You need the Leitweg ID only for public authorities, see [Leitweg ID](topic:leitweg-id).

Do you often write to the same customer? Then click "Save recipient". Next time you pick them with "Choose saved recipient …". You also find your saved customers on the "Customers" page.

The address appears in the address field of the PDF. It fits a window envelope.

#### Example

Name: "Kunde AG", Street: "Kundenweg 5", Postcode / city: "54321 Kundenstadt". The country stays "Germany (DE)".

#### When to ask an advisor

Ask your tax advisor if you only have a PO box address or a c/o address of your customer.

## Country of the recipient {#recipient-country}

#### In short

If your customer is abroad, choose their country. The country is part of the full address. It also matters for VAT and for the e-invoice.

#### What the law says

An invoice needs the full address of the customer. This is set out in § 14 (4) sentence 1 no. 1 UStG, see [Name and address of the recipient](topic:recipient-address). For customers abroad, the country is part of the address.

#### What this means for you

The country helps decide how you treat VAT:

- Customer in Germany: usually 19 % or 7 %.
- Business customer in another EU country: often a tax-exempt intra-community supply or reverse charge.
- Customer outside the EU (third country): for goods often a tax-exempt export supply.

Which rule applies depends on the case. More under [Tax-exempt sales](topic:tax-exempt) and [Reverse charge](topic:reverse-charge).

#### How to do it in digitalrechnung.jetzt

The "Country" field is in the "Recipient" area. The default is "Germany (DE)". Type the name of the country to filter the list. You can choose the EU countries as well as Switzerland, the United Kingdom, Norway and the USA.

This is what happens with the country:

- In the PDF the name of the country appears below the city. For Germany no country is shown.
- The name appears in the document language, for example "Österreich" or "Austria".
- The e-invoice contains the country code, for example "AT".

The app checks the country for these VAT types:

- "0 % intra-community supply (§ 4 No. 1b UStG)": the country must be another EU state. Otherwise the app shows an error.
- "0 % export supply (§ 4 No. 1a UStG)": if the country is in the EU, the app warns.

There is no "Country" field for your own address. The app assumes that your business is based in Germany.

#### Example

You deliver goods to a company in Vienna. You choose "Austria (AT)". In the PDF the line "Austria" appears below "1010 Wien". The e-invoice contains the code "AT".

#### When to ask an advisor

Ask your tax advisor about every customer abroad. The rules for goods and services differ there.

## Items: quantity and type of service {#items}

#### In short

Describe exactly what you delivered or did. State the quantity too.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 5\. die Menge und die Art (handelsübliche Bezeichnung) der gelieferten Gegenstände oder den Umfang und die Art der sonstigen Leistung,
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 5 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: […] 5. the quantity and the type (customary trade name) of the goods supplied or the scope and the type of the other service, […]"

> „(3) Für die in § 14 Abs. 4 Satz 1 Nr. 1 und 5 des Gesetzes vorgeschriebenen Angaben können Abkürzungen, Buchstaben, Zahlen oder Symbole verwendet werden, wenn ihre Bedeutung in der Rechnung oder in anderen Unterlagen eindeutig festgelegt ist. Die erforderlichen anderen Unterlagen müssen sowohl beim Aussteller als auch beim Empfänger der Rechnung vorhanden sein.“
>
> <cite>[§ 31 Abs. 3 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__31.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(3) For the details required by § 14 (4) sentence 1 nos. 1 and 5 of the Act, abbreviations, letters, numbers or symbols may be used if their meaning is clearly defined in the invoice or in other documents. The other documents required must be available both to the issuer and to the recipient of the invoice."

#### What this means for you

The "customary trade name" (handelsübliche Bezeichnung) is the name under which the goods are known in trade. So write "Office chair model Comfort, black". General collective terms such as "goods" or "material" are usually not enough.

For services, describe the type and the scope. For example "Bookkeeping consulting, 4 hours".

Abbreviations and article numbers are allowed. But their meaning must be clearly defined. For example in a catalogue that your customer has too.

#### How to do it in digitalrechnung.jetzt

In the "Items" area every line has these fields:

- "Description": what you delivered or did. Required.
- "Quantity": for example 4. At 0 or less the app warns.
- "Unit": Pieces, Hours, Days, Months, Years, Flat rate, kg, m, km, m² or Litres.
- "Unit price (net)": the price per unit without VAT.
- "VAT": the tax rate, see [VAT rates](topic:vat-per-item).

With "+ Add item" you add a line. With the arrows or by dragging you change the order. With "Remove" you delete a line. At least one item is needed.

Do you often sell the same thing? Click "Save as article" on a line. Next time you get it with "+ Article from list".

Below the items the app shows the totals: "Subtotal net", the VAT per rate and "Total".

#### Example

| Description | Quantity | Unit price (net) |
| --- | --- | --- |
| Bookkeeping consulting | 4 hours | €150.00 |
| Travel costs | 1 flat rate | €400.00 |

The subtotal net is €1,000.00. 19 % VAT is added, that is €190.00. The total amount is €1,190.00.

#### When to ask an advisor

Ask your tax advisor if you want to use only article numbers or your own abbreviations.

## Small invoices up to 250 euros {#invoice-small-invoices}

#### In short

Invoices up to 250 euros gross need fewer mandatory details. You may also always send such invoices as a normal PDF or on paper.

#### What the law says

> „Eine Rechnung, deren Gesamtbetrag 250 Euro nicht übersteigt, muss mindestens folgende Angaben enthalten:
>
> - 1\. den vollständigen Namen und die vollständige Anschrift des leistenden Unternehmers,
> - 2\. das Ausstellungsdatum,
> - 3\. die Menge und die Art der gelieferten Gegenstände oder den Umfang und die Art der sonstigen Leistung und
> - 4\. das Entgelt und den darauf entfallenden Steuerbetrag für die Lieferung oder sonstige Leistung in einer Summe sowie den anzuwendenden Steuersatz oder im Fall einer Steuerbefreiung einen Hinweis darauf, dass für die Lieferung oder sonstige Leistung eine Steuerbefreiung gilt.
>
> Die §§ 31 und 32 sind entsprechend anzuwenden. Die Sätze 1 und 2 gelten nicht für Rechnungen über Leistungen im Sinne der §§ 3c, 6a und 13b des Gesetzes. Eine Rechnung nach Satz 1 kann abweichend von § 14 Absatz 2 Satz 2 des Gesetzes immer als sonstige Rechnung im Sinne von § 14 Absatz 1 Satz 4 des Gesetzes übermittelt werden.“
>
> <cite>[§ 33 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__33.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "An invoice whose total amount does not exceed 250 euros must contain at least the following details: 1. the full name and the full address of the supplier, 2. the date of issue, 3. the quantity and the type of the goods supplied or the scope and the type of the other service and 4. the payment and the tax amount on it for the supply or other service in one sum, as well as the applicable tax rate or, in the case of a tax exemption, a note that a tax exemption applies to the supply or other service. §§ 31 and 32 apply accordingly. Sentences 1 and 2 do not apply to invoices for services within the meaning of §§ 3c, 6a and 13b of the Act. Notwithstanding § 14 (2) sentence 2 of the Act, an invoice under sentence 1 may always be transmitted as an other invoice within the meaning of § 14 (1) sentence 4 of the Act."

#### What this means for you

The "total amount" is the amount including VAT. Up to 250 euros the invoice may leave out:

- the customer's name and address,
- your tax number or VAT ID,
- the invoice number,
- the service date,
- the tax amount as a separate figure. The gross amount and the tax rate are enough.

"Other invoice" (sonstige Rechnung) means: an invoice that is not an e-invoice. So paper or a simple PDF. Small invoices therefore never have to be e-invoices.

The relief does not apply in three cases: distance sales to other EU countries (§ 3c), intra-community supplies (§ 6a) and reverse charge (§ 13b). Then you need all details.

#### How to do it in digitalrechnung.jetzt

The app has no special form for small invoices. It always creates a complete invoice. This is allowed. More details than needed do no harm.

Still enter the customer's name and address in the app. Without them the app creates no PDF.

Do you not want to embed an e-invoice? Then, under "Logo & look" in the "E-invoice" section, untick "Embed e-invoice (ZUGFeRD / Factur-X)". More under [E-invoice profile](topic:einvoice-profile).

#### Example

You sell a book for €100.00 net. 7 % VAT is added, that is €7.00. The total amount is €107.00. This is a small invoice. You may send it as a simple PDF.

A second example: you charge €200.00 net plus 19 % VAT. That is €38.00 tax, together €238.00. This is still a small invoice too.

#### When to ask an advisor

Ask your tax advisor if you bill many small amounts to customers in other EU countries.
