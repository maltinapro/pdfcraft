---
title: E-invoice
description: What an e-invoice is, who must issue one and when, ZUGFeRD or XRechnung, the Leitweg ID and how to check e-invoices you receive.
slug: e-invoice
counterpart: e-rechnung
order: 5
updated: 2026-12-14
legal: true
review: true
---

An e-invoice is more than a PDF. It holds the invoice data in a fixed data format. A computer can read it without anyone typing it in. This chapter explains what that means, who must issue e-invoices and how you create and check them with digitalrechnung.jetzt.

The tax authorities explain the rules in detail in the [BMF letter of 15 October 2025 on the introduction of mandatory e-invoicing](https://www.bundesfinanzministerium.de/Content/DE/Downloads/BMF_Schreiben/Steuerarten/Umsatzsteuer/Umsatzsteuer-Anwendungserlass/2025-10-15-einfuehrung-obligatorische-e-rechnung.html) (in German). This chapter only sums up the most important points.

## What is an e-invoice? {#e-invoice-what-is}

#### In short

An e-invoice is an invoice in a **structured** data format. An ordinary PDF, a photo or a scan is not an e-invoice, even if you send it by e-mail.

#### What the law says

> „Eine elektronische Rechnung ist eine Rechnung, die in einem strukturierten elektronischen Format ausgestellt, übermittelt und empfangen wird und eine elektronische Verarbeitung ermöglicht. Eine sonstige Rechnung ist eine Rechnung, die in einem anderen elektronischen Format oder auf Papier übermittelt wird.“
>
> <cite>[§ 14 Abs. 1 Satz 3 und 4 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "An electronic invoice is an invoice that is issued, transmitted and received in a structured electronic format and allows electronic processing. Any other invoice is an invoice transmitted in another electronic format or on paper."

> „Das strukturierte elektronische Format einer elektronischen Rechnung
>
> 1\. muss der europäischen Norm für die elektronische Rechnungsstellung und der Liste der entsprechenden Syntaxen gemäß der Richtlinie 2014/55/EU des Europäischen Parlaments und des Rates vom 16. April 2014 über die elektronische Rechnungsstellung bei öffentlichen Aufträgen (ABl. L 133 vom 6.5.2014, S. 1) entsprechen oder
>
> 2\. kann zwischen Rechnungsaussteller und Rechnungsempfänger vereinbart werden. […]“
>
> <cite>[§ 14 Abs. 1 Satz 6 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "The structured electronic format of an electronic invoice 1. must comply with the European standard on electronic invoicing and the list of its syntaxes under Directive 2014/55/EU of the European Parliament and of the Council of 16 April 2014 on electronic invoicing in public procurement (OJ L 133, 6.5.2014, p. 1), or 2. may be agreed between the issuer and the recipient of the invoice. […]"

#### What this means for you

The law knows two kinds of invoices:

- **Electronic invoice (e-invoice):** The data is in a fixed format. Every detail has its fixed place, for example "invoice number" or "net amount". Accounting software can read the invoice directly.
- **Other invoice:** everything else. This includes paper invoices and plain PDF files.

The "European standard" in the law is called **EN 16931**. It sets out which details an e-invoice contains and what they are called in the data format. Think of it as a form that is the same all over Europe. Formats that meet this standard include **ZUGFeRD** (also called **Factur-X**) and **XRechnung**.

Experts call a format a "syntax". The data itself is in an **XML file**. XML is a text format for computers. People can read it, but only with effort.

#### How to do it in digitalrechnung.jetzt

digitalrechnung.jetzt always creates a PDF for reading. If you want, the app also puts the XML file into the PDF. The PDF is then an e-invoice under EN 16931.

This is how you turn it on:

1. In the editor, open the step "Sender & look".
2. Open the section "Logo & look".
3. Under "E-invoice", tick "Embed e-invoice (ZUGFeRD / Factur-X)".
4. Choose the "Profile". More under [ZUGFeRD or XRechnung](topic:einvoice-profile).

The setting applies to invoices and credit notes. Offers, delivery notes and letters are not invoices and get no XML file.

The preview then shows the button "ZUGFeRD XML". It shows you the XML file inside the PDF.

#### Example

You send an invoice for €1,000.00 net plus €190.00 VAT, so €1,190.00. Your customer opens the PDF and sees an ordinary invoice. Their accounting software reads the XML file in the PDF instead. It takes over the invoice number, date, amounts and your bank details without anyone typing.

## Who must issue and receive e-invoices? {#e-invoice-obligation}

#### In short

Since 1 January 2025, every business in Germany must be able to **receive** e-invoices. For **issuing** them there are transition periods until the end of 2026 and the end of 2027. The obligation only covers invoices between businesses in Germany.

#### What the law says

> „In den folgenden Fällen ist er zur Ausstellung einer Rechnung innerhalb von sechs Monaten nach Ausführung der Leistung verpflichtet, wenn der Umsatz nicht nach § 4 Nummer 8 bis 29 steuerfrei ist:
>
> 1\. für eine Leistung an einen anderen Unternehmer für dessen Unternehmen; die Rechnung ist als elektronische Rechnung nach Absatz 1 Satz 3 und 6 auszustellen, wenn der leistende Unternehmer und der Leistungsempfänger im Inland oder in einem der in § 1 Absatz 3 bezeichneten Gebiete ansässig sind;
>
> […]“
>
> <cite>[§ 14 Abs. 2 Satz 2 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "In the following cases, the business is obliged to issue an invoice within six months after the supply, unless the supply is exempt under § 4 numbers 8 to 29: 1. for a supply to another business for its business; the invoice must be issued as an electronic invoice under paragraph 1 sentences 3 and 6 if the supplier and the recipient are established in Germany or in one of the areas named in § 1 paragraph 3; […]"

> „(38) Abweichend von § 14 Absatz 1 und 2 kann eine Rechnung
>
> 1\. bis zum 31. Dezember 2026 für einen nach dem 31. Dezember 2024 und vor dem 1. Januar 2027 ausgeführten Umsatz auf Papier oder vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, übermittelt werden;
>
> 2\. bis zum 31. Dezember 2027 für einen nach dem 31. Dezember 2026 und vor dem 1. Januar 2028 ausgeführten Umsatz auf Papier oder vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, übermittelt werden, wenn der Gesamtumsatz (§ 19 Absatz 2) des die Rechnung ausstellenden Unternehmers im vorangegangenen Kalenderjahr nicht mehr als 800 000 Euro betragen hat;
>
> 3\. bis zum 31. Dezember 2027 für einen nach dem 31. Dezember 2026 und vor dem 1. Januar 2028 ausgeführten Umsatz vorbehaltlich der Zustimmung des Empfängers in einem elektronischen Format, das nicht § 14 Absatz 1 Satz 6 entspricht, ausgestellt werden, wenn diese mittels elektronischem Datenaustausch (EDI) nach Artikel 2 der Empfehlung 94/820/EG der Kommission vom 19. Oktober 1994 über die rechtlichen Aspekte des elektronischen Datenaustausches (ABl. L 338 vom 28.12.1994, S. 98) übermittelt wird.
>
> […]“
>
> <cite>[§ 27 Abs. 38 UStG](https://www.gesetze-im-internet.de/ustg_1980/__27.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(38) By way of derogation from § 14 paragraphs 1 and 2, an invoice 1. may be transmitted until 31 December 2026 for a supply made after 31 December 2024 and before 1 January 2027 on paper or, subject to the recipient's consent, in an electronic format that does not meet § 14 paragraph 1 sentence 6; 2. may be transmitted until 31 December 2027 for a supply made after 31 December 2026 and before 1 January 2028 on paper or, subject to the recipient's consent, in an electronic format that does not meet § 14 paragraph 1 sentence 6, if the total turnover (§ 19 paragraph 2) of the business issuing the invoice did not exceed 800,000 euros in the previous calendar year; 3. may be issued until 31 December 2027 for a supply made after 31 December 2026 and before 1 January 2028, subject to the recipient's consent, in an electronic format that does not meet § 14 paragraph 1 sentence 6, if it is transmitted by electronic data interchange (EDI) under Article 2 of Commission Recommendation 94/820/EC of 19 October 1994 on the legal aspects of electronic data interchange (OJ L 338, 28.12.1994, p. 98). […]"

> „Eine Rechnung nach Satz 1 kann abweichend von § 14 Absatz 2 Satz 2 des Gesetzes immer als sonstige Rechnung im Sinne von § 14 Absatz 1 Satz 4 des Gesetzes übermittelt werden.“
>
> <cite>[§ 33 Satz 4 UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__33.html) (small-amount invoices) and in the same words [§ 34a UStDV](https://www.gesetze-im-internet.de/ustdv_1980/__34a.html) (small businesses), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "By way of derogation from § 14 paragraph 2 sentence 2 of the Act, an invoice under sentence 1 may always be transmitted as another invoice within the meaning of § 14 paragraph 1 sentence 4 of the Act."

#### What this means for you

**Receiving:** Since 1 January 2025 you must be able to accept e-invoices. An e-mail inbox is enough, for example. This is how the BMF letter of 15 October 2025 explains it. It applies to every business, including small businesses.

**Issuing:** The obligation applies when **both** sides are businesses established in Germany. There are deadlines for the switch:

| Supply made | What applies |
| --- | --- |
| 2025 and 2026 | Paper or a plain PDF is still allowed. A PDF only if your customer agrees. You must send the invoice by 31 Dec 2026. |
| 2027 | Paper or PDF only if your total turnover in 2026 was at most €800,000. Send by 31 Dec 2027. Existing EDI procedures are still allowed. |
| from 2028 | E-invoice for all invoices to businesses in Germany. |

Note: The first deadline ends on **31 December 2026**. What counts is when you send the invoice. A supply from December 2026 that you only invoice in January 2027 no longer falls under number 1. Ask your tax advisor if this affects you.

**No e-invoice is needed** in these cases:

- Your customer is a private person.
- Your customer is established abroad.
- The invoice total is at most €250 (small-amount invoice).
- You are a small business under § 19 UStG. More under [Small businesses](topic:small-business).
- The supply is exempt under § 4 numbers 8 to 29 UStG, for example many medical treatments.

You may still send an e-invoice in these cases. But an electronic invoice without an obligation needs the recipient's consent (§ 14 Abs. 1 Satz 5 UStG). Private persons can open a ZUGFeRD PDF like an ordinary PDF.

#### How to do it in digitalrechnung.jetzt

Turn on "Embed e-invoice (ZUGFeRD / Factur-X)". Your invoice is then an e-invoice that you can already send today. You do not have to wait until 2027 or 2028.

digitalrechnung.jetzt does **not send** invoices. You download the PDF and send it yourself, for example by e-mail.

You can read e-invoices you receive with "Check e-invoice". More under [Checking e-invoices you receive](topic:e-invoice-check).

#### Example

You are a graphic designer in Cologne. Your turnover in 2026 was €60,000. You are not a small business. Your customers are companies in Germany.

- For jobs from 2026 you may still send an ordinary PDF if the customer agrees. You must send the invoice by 31 Dec 2026.
- For jobs from 2027 you may still do that, because your turnover in 2026 was below €800,000.
- For jobs from 2028 you must send e-invoices.

If you turn on the e-invoice now, you are ready for all three cases.

#### When to ask an advisor

- You do not know whether your total turnover was above €800,000.
- You invoice a supply from 2026 only in 2027.
- You or your customer have a seat or a branch abroad.
- You use an EDI procedure with a customer.

## ZUGFeRD or XRechnung? {#einvoice-profile}

#### In short

If in doubt, choose **ZUGFeRD**. It fits invoices to businesses. Choose **XRechnung** only if your customer is a public authority or explicitly asks for an XRechnung.

#### What the law says

The VAT Act only requires the e-invoice to meet the European standard (see [What is an e-invoice?](topic:e-invoice-what-is)). For invoices to federal authorities, the E-Invoicing Ordinance also applies:

> „Für die Ausstellung von elektronischen Rechnungen haben Rechnungssteller und Rechnungssender grundsätzlich den Datenaustauschstandard XRechnung vom 29. September 2017 (BAnz AT 10.10.2017 B1) in der jeweils aktuellen Fassung zu verwenden. Es kann auch ein anderer Datenaustauschstandard verwendet werden, wenn er den Anforderungen der europäischen Norm für die elektronische Rechnungsstellung entspricht.“
>
> <cite>[§ 4 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__4.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "To issue electronic invoices, invoice issuers and invoice senders must as a rule use the data exchange standard XRechnung of 29 September 2017 (BAnz AT 10.10.2017 B1) in its current version. Another data exchange standard may also be used if it meets the requirements of the European standard on electronic invoicing."

#### What this means for you

Both formats follow the European standard **EN 16931**. This standard describes the content of an invoice, that is, which details belong in it. The formats differ like this:

- **ZUGFeRD (Factur-X):** A PDF for reading with an XML file inside. People read the PDF, software reads the XML file. The XML file is called `factur-x.xml`. The format is common in Germany and France. digitalrechnung.jetzt uses the profile "EN 16931". A profile sets how many details the XML file holds. The EN 16931 profile holds all details of the standard.
- **XRechnung:** The German format for invoices to public authorities. It also follows EN 16931 but asks for a few more details: a contact person with phone number and e-mail address, and the authority's [Leitweg ID](topic:leitweg-id).

Both formats are allowed for businesses. Federal authorities usually ask for XRechnung. Federal states and municipalities have their own rules.

#### How to do it in digitalrechnung.jetzt

1. In the step "Sender & look", open the section "Logo & look".
2. Under "E-invoice", tick "Embed e-invoice (ZUGFeRD / Factur-X)".
3. Under "Profile", choose:
   - "ZUGFeRD / Factur-X (EN 16931, businesses)" for business customers, or
   - "XRechnung (public authorities)" for public authorities.

With "ZUGFeRD" the PDF contains the file `factur-x.xml`. With "XRechnung" the PDF contains the file `xrechnung.xml`. In both cases the PDF is a PDF/A-3. This is a kind of PDF for long-term storage that allows embedded files.

For XRechnung the app needs extra details. They are listed under [Contact person and phone for XRechnung](topic:xrechnung-contact). If something is missing, the app shows a note. Tap the note and the app jumps to the right field.

Some invoice portals of public authorities only accept the XML file and no PDF. digitalrechnung.jetzt has no button to save the XML file on its own. But many PDF programs show embedded files as attachments. You can save `xrechnung.xml` from there. Ask the authority which way it accepts.

#### Example

- You deliver office supplies to a tax firm. Choose "ZUGFeRD / Factur-X (EN 16931, businesses)".
- You repair the heating in a federal building. The authority gives you a Leitweg ID. Choose "XRechnung (public authorities)" and enter the Leitweg ID.

#### When to ask an advisor

- Your customer asks for a different format or version.
- Your customer is an authority of a federal state or a municipality. Ask the authority which format and which transmission channel it accepts.

## Leitweg ID for public authorities {#leitweg-id}

#### In short

The Leitweg ID is the "postal address" for invoices to a public authority. You get it from the authority, usually with the order. Without the Leitweg ID the authority cannot route your XRechnung.

#### What the law says

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> 1\. eine Leitweg-Identifikationsnummer,
>
> 2\. die Bankverbindungsdaten,
>
> 3\. die Zahlungsbedingungen und
>
> 4\. die De-Mail-Adresse oder eine E-Mail-Adresse des Rechnungsstellers.
>
> (2) Die elektronische Rechnung hat zusätzlich zu den Angaben nach Absatz 1 folgende Angaben zu enthalten, wenn diese dem Rechnungssteller bereits bei Beauftragung übermittelt wurden:
>
> 1\. die Lieferantennummer,
>
> 2\. eine Bestellnummer.“
>
> <cite>[§ 5 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) Besides the invoice details required by VAT law, the electronic invoice must contain at least: 1. a Leitweg identification number, 2. the bank details, 3. the payment terms and 4. the De-Mail address or an e-mail address of the invoice issuer. (2) In addition to the details under paragraph 1, the electronic invoice must contain the following details if they were given to the invoice issuer with the order: 1. the supplier number, 2. an order number."

#### What this means for you

The E-Invoicing Ordinance applies to invoices to **federal** authorities. Besides the usual invoice details, four things are mandatory there:

1. the authority's Leitweg ID,
2. your bank details,
3. your payment terms, for example "payable within 14 days",
4. your e-mail address.

The Leitweg ID is a combination of digits and letters with hyphens. It tells the invoice portal which office receives the invoice. Never make up a Leitweg ID. Ask the authority for it.

If the authority gave you a supplier number or an order number, it also belongs in the invoice.

Federal states and municipalities have their own rules. Many of them also ask for a Leitweg ID.

#### How to do it in digitalrechnung.jetzt

1. Choose the profile "XRechnung (public authorities)" (see [ZUGFeRD or XRechnung?](topic:einvoice-profile)).
2. Open the step "Recipient".
3. Enter the number in the field "Leitweg ID / buyer reference".

In the PDF the number appears as "Buyer reference". In the XML file it is in the buyer reference field. For invoices to businesses, leave the field empty.

You enter the other mandatory details in the step "Sender & look":

- Bank details and payment term: see [Payment terms](topic:payment-terms).
- E-mail address, contact person and phone: see [Contact person and phone for XRechnung](topic:xrechnung-contact).

digitalrechnung.jetzt has **no field** for a supplier number or an order number. These numbers are therefore not in the XML file. If the authority gave you such a number, ask them whether the invoice is accepted this way.

digitalrechnung.jetzt does not send the invoice to the authority. For federal authorities you upload the invoice yourself to their invoice portal. You need a user account there. Information is available at [e-rechnung-bund.de](https://www.e-rechnung-bund.de/).

#### Example

A federal office books a training course from you for €2,000.00 net. With the order you receive the authority's Leitweg ID.

1. You choose "XRechnung (public authorities)".
2. You enter the Leitweg ID under "Leitweg ID / buyer reference".
3. You check bank details, payment term, e-mail, contact person and phone.
4. The invoice is for €2,000.00 + €380.00 VAT = €2,380.00.
5. You download the PDF and submit the invoice through the portal.

#### When to ask an advisor

- You did not get a Leitweg ID. Ask the authority.
- The authority gave you a supplier number or an order number.
- The authority rejects your invoice. The rejection usually states the reason.

## Why is the file called "invoice-draft.xml"? {#e-invoice-draft-xml}

Sometimes details that an e-invoice needs are missing. digitalrechnung.jetzt then puts the XML file into the PDF under the name `invoice-draft.xml`.

Important: **A PDF with `invoice-draft.xml` is not a valid e-invoice.** It is an ordinary PDF invoice with a data draft inside. Software on the recipient's side does not recognise the file as an e-invoice. You see nothing of this in the PDF itself.

Typical reasons:

- Both tax number and VAT ID are missing. You need one of them. See [Tax number and VAT ID](topic:tax-number-vat-id).
- A line is VAT-exempt, but the reason for the exemption is missing.
- With reverse charge, your VAT ID or your customer's is missing. See [Reverse charge](topic:reverse-charge) and [Customer VAT ID](topic:customer-vat-id).
- The IBAN or the BIC is invalid.
- A unit price is negative.
- XRechnung only: IBAN, contact person, phone, your e-mail address, the Leitweg ID, the customer's e-mail address or VAT ID, or a postcode is missing.

How to avoid it:

1. In the editor, watch the list of notes at the top, for example "2 notes".
2. Tap a note. The app jumps to the right field.
3. Add or correct the detail.
4. Create the PDF only when no e-invoice notes are left.

These notes do not stop you from creating the PDF. The app creates the PDF anyway. So you have to check this yourself.

You can check whether a PDF contains a proper e-invoice: open the PDF under "Check e-invoice". The app shows which attachment it read, for example `factur-x.xml`. If it says `invoice-draft.xml`, correct the details and create the invoice again.

If you have already sent such an invoice, do not create a second invoice with a new number. Ask your tax advisor how to correct the invoice. See also [Cancelling and correcting](chapter:corrections).

## Checking e-invoices you receive {#e-invoice-check}

With "Check e-invoice" you read e-invoices you have received. The app shows the XML data as an easy-to-read invoice.

Where to find it:

- in the app on the home page under "Check e-invoice",
- in the app under "More" → "Check e-invoice",
- without the app at [/zugferd-xrechnung-pruefen/](/zugferd-xrechnung-pruefen/).

How it works:

1. Drop the file into the box or tap "Choose a file …".
2. Allowed are PDF files up to 20 MB (ZUGFeRD, Factur-X, XRechnung) and XML files up to 5 MB (XRechnung as CII or UBL).
3. Switch between the views "Invoice", "Check" and "XML".
4. Use "Print" to print the readable invoice.

**Your file stays with you.** The app reads the file only in your browser. It is not uploaded.

The "Check" view shows simple checks. Each check has a status: "nothing unusual", "notice", "finding" or "not checked". For example, the app checks whether the totals add up and whether the IBAN has a valid check digit. It also checks a selection of EN 16931 and XRechnung rules.

What the check **cannot** do:

- It is not a full check against the official rules. These are the XML schemas (XSD) and the rule sets of the standard (Schematron). The app only checks a selection of them.
- It does not check whether the PDF is a correct PDF/A-3 and whether the PDF and the XML have the same content.
- It does not check whether the invoice is genuine, whether the VAT ID is correct, whether the tax rate fits or whether the bank account belongs to the sender.
- It cannot read older files in the ZUGFeRD 1.x format.

That is why the app says: "This is not a validation of the invoice." For a full check it names official validators: the KoSIT validator for XRechnung and Mustang for ZUGFeRD.

If a PDF contains no XML file, the app reports that it is an ordinary PDF invoice and not an e-invoice.

Also check the content of invoices you receive: are the service, amount and bank details right? If in doubt, ask the sender before you pay.
