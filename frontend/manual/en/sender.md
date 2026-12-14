---
title: Sender & look
description: Set up your company details, tax number, legal details, bank details, payment term, logo, design and document language in digitalrechnung.jetzt.
slug: sender
counterpart: absender
order: 2
updated: 2026-12-14
legal: true
review: true
---

In this chapter you set up your own details. These are your name, address, tax number and bank details. You also set the look of your documents: logo, design, colour and font. You enter everything only once. digitalrechnung.jetzt then uses it for every document.

You find everything in the "Sender & look" area. It is the first area in the editor. At the top you switch between "Company & bank" and "Logo & look". On the start page, the step "Enter company details" takes you straight there.

Your data stays only in the browser on your device. There is no user account. So back up your data regularly, see [Retention and backup](topic:backup-retention).

## Name and address {#sender-name-address}

In the "Company" section you enter your basic details:

- "Name": the name of your business or your own name.
- "Street / house number": for example "Musterweg 12".
- "Postcode / city": for example "40231 Düsseldorf". Write the postcode first.
- "E-mail": your e-mail address for questions.

Name, street and city are required. Without them the app creates no PDF. An invoice must show the full name and the full address of the sender. This is set out in § 14 (4) sentence 1 no. 1 UStG (German VAT Act). You find the wording in the [invoice checklist](topic:invoice-checklist).

The app shows a warning while the example "Muster GmbH" is still filled in. Replace the example data with your real data.

## Tax number or VAT ID {#tax-number-vat-id}

#### In short

Every invoice must show your tax number or your VAT identification number. One of the two is enough.

#### What the law says

> „(4) Eine Rechnung muss folgende Angaben enthalten:
> […]
> - 2\. die dem leistenden Unternehmer vom Finanzamt erteilte Steuernummer oder die ihm vom Bundeszentralamt für Steuern erteilte Umsatzsteuer-Identifikationsnummer,
>
> […]“
>
> <cite>[§ 14 Abs. 4 Satz 1 Nr. 2 UStG](https://www.gesetze-im-internet.de/ustg_1980/__14.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(4) An invoice must contain the following details: […] 2. the tax number issued to the supplier by the tax office or the VAT identification number issued to the supplier by the Federal Central Tax Office, […]"

#### What this means for you

You get the tax number (Steuernummer) from your tax office. It looks like this, for example: 133/5678/1234.

You get the VAT identification number (VAT ID, in German USt-IdNr.) from the Federal Central Tax Office. In Germany it starts with "DE" followed by nine digits. You need it mainly for business with companies in other EU countries. More at the [Federal Central Tax Office](https://www.bzst.de/).

One of the two numbers is enough for the invoice. Many people prefer the VAT ID. Then the tax number does not appear on every document.

The e-invoice has stricter rules. An e-invoice is an invoice as a file with machine-readable data. Validators often require the VAT ID there. Without it they flag the file as faulty (rule BR-CO-26). More in the section [E-invoice profile](topic:einvoice-profile).

#### How to do it in digitalrechnung.jetzt

In the "Company" section, fill in "Tax number", "VAT ID" or both. The app prints every number you fill in on the invoice.

The app checks the following:

- If both numbers are missing, it shows "Enter a tax number or VAT ID (e-invoice)".
- If only the tax number is there, it warns because of rule BR-CO-26.

#### Example

Ms Schmidt is a graphic designer. She has the tax number 133/5678/1234 and no VAT ID. She fills in only the tax number. Her invoice is complete. For the e-invoice, however, the app shows a hint. So Ms Schmidt applies for a VAT ID at the Federal Central Tax Office.

#### When to ask an advisor

Ask your tax advisor if you have just started your business and have no number yet. Also ask if you have several companies or businesses.

## Contact person for XRechnung {#xrechnung-contact}

#### In short

For invoices to public authorities you usually use the XRechnung format. For it you need a contact person, a phone number and an e-mail address.

#### What the law says

Invoices to federal bodies fall under the E-Invoicing Ordinance (ERechV):

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> - 1\. eine Leitweg-Identifikationsnummer,
> - 2\. die Bankverbindungsdaten,
> - 3\. die Zahlungsbedingungen und
> - 4\. die De-Mail-Adresse oder eine E-Mail-Adresse des Rechnungsstellers.“
>
> <cite>[§ 5 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) In addition to the invoice details required by VAT law, the electronic invoice must contain at least the following details: 1. a Leitweg identification number, 2. the bank details, 3. the terms of payment and 4. the De-Mail address or an e-mail address of the invoicing party."

The contact person and the phone number are not in the law. They come from the rules of the XRechnung standard. These rules are called "BR-DE" (business rules Germany).

#### What this means for you

XRechnung is a German format for e-invoices. Public authorities usually require it. A validator checks every XRechnung. If a required detail is missing, the authority rejects the invoice.

For XRechnung you need:

- a name as contact person (rule BR-DE-5),
- a phone number (rule BR-DE-6),
- your e-mail address,
- the authority's Leitweg ID, see [Leitweg ID](topic:leitweg-id),
- the authority's e-mail address.

#### How to do it in digitalrechnung.jetzt

In the "Company" section, fill in these fields: "Contact person", "Phone" and "E-mail". The contact person field shows the hint "Required for XRechnung (together with phone)."

Under "Logo & look", in the "E-invoice" section, choose the "Profile" "XRechnung (public authorities)". Then the app checks these fields. If something is missing, it shows an error. The phone number must have at least three digits.

#### Example

Mr Yilmaz repairs windows for a federal office. He fills in: contact person "Can Yilmaz", phone "0211 123456", e-mail `info@yilmaz-fenster.de`. Then he chooses the XRechnung profile. He enters the Leitweg ID with the recipient.

#### When to ask an advisor

Ask the authority which format it accepts. Some federal states and municipalities have their own rules. More information is available at [e-rechnung-bund.de](https://www.e-rechnung-bund.de/).

## Legal details and footer {#legal-details}

#### In short

Businesses in the commercial register must show further details on business letters. Invoices are business letters too. These details include legal form, registered office, register court and register number. A GmbH and an AG also name their management.

#### What the law says

For the registered merchant (e. K.):

> „(1) Auf allen Geschäftsbriefen des Kaufmanns gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen seine Firma, die Bezeichnung nach § 19 Abs. 1 Nr. 1, der Ort seiner Handelsniederlassung, das Registergericht und die Nummer, unter der die Firma in das Handelsregister eingetragen ist, angegeben werden.“
>
> <cite>[§ 37a Abs. 1 HGB](https://www.gesetze-im-internet.de/hgb/__37a.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) All business letters of the merchant, in whatever form, that are addressed to a specific recipient must state the merchant's business name, the designation under § 19 (1) no. 1, the place of the merchant's commercial establishment, the register court and the number under which the business name is entered in the commercial register."

The "designation under § 19 (1) no. 1" is the addition "eingetragener Kaufmann" or "e. K." (registered merchant).

For the OHG and the KG (general and limited partnerships):

> „(1) Auf allen Geschäftsbriefen der Gesellschaft, gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Firma und der Sitz der Gesellschaft, das Registergericht und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, angegeben werden. […]“
>
> <cite>[§ 125 Abs. 1 Satz 1 HGB](https://www.gesetze-im-internet.de/hgb/__125.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) All business letters of the partnership, in whatever form, that are addressed to a specific recipient must state the business name and the registered office of the partnership, the register court and the number under which the partnership is entered in the commercial register. […]"

> „§ 125 gilt auch für die Gesellschaft, bei der ein Kommanditist eine natürliche Person ist.“
>
> <cite>[§ 177a Satz 1 HGB](https://www.gesetze-im-internet.de/hgb/__177a.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "§ 125 also applies to the partnership in which a limited partner is a natural person."

For the GmbH (including the UG):

> „(1) Auf allen Geschäftsbriefen gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Rechtsform und der Sitz der Gesellschaft, das Registergericht des Sitzes der Gesellschaft und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, sowie alle Geschäftsführer und, sofern die Gesellschaft einen Aufsichtsrat gebildet und dieser einen Vorsitzenden hat, der Vorsitzende des Aufsichtsrats mit dem Familiennamen und mindestens einem ausgeschriebenen Vornamen angegeben werden. […]“
>
> <cite>[§ 35a Abs. 1 Satz 1 GmbHG](https://www.gesetze-im-internet.de/gmbhg/__35a.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) All business letters, in whatever form, that are addressed to a specific recipient must state the legal form and the registered office of the company, the register court of the company's registered office and the number under which the company is entered in the commercial register, as well as all managing directors and, if the company has formed a supervisory board and that board has a chair, the chair of the supervisory board, each with their surname and at least one first name written in full. […]"

For the stock corporation (AG):

> „(1) Auf allen Geschäftsbriefen gleichviel welcher Form, die an einen bestimmten Empfänger gerichtet werden, müssen die Rechtsform und der Sitz der Gesellschaft, das Registergericht des Sitzes der Gesellschaft und die Nummer, unter der die Gesellschaft in das Handelsregister eingetragen ist, sowie alle Vorstandsmitglieder und der Vorsitzende des Aufsichtsrats mit dem Familiennamen und mindestens einem ausgeschriebenen Vornamen angegeben werden. Der Vorsitzende des Vorstands ist als solcher zu bezeichnen. […]“
>
> <cite>[§ 80 Abs. 1 Satz 1 und 2 AktG](https://www.gesetze-im-internet.de/aktg/__80.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) All business letters, in whatever form, that are addressed to a specific recipient must state the legal form and the registered office of the company, the register court of the company's registered office and the number under which the company is entered in the commercial register, as well as all members of the management board and the chair of the supervisory board, each with their surname and at least one first name written in full. The chair of the management board must be designated as such. […]"

#### What this means for you

The German VAT Act does not require these details. Commercial and company law, however, requires them on business letters. An invoice to a specific customer is such a business letter.

What you must state depends on your legal form:

| Legal form | Required details |
| --- | --- |
| e. K. | Business name, "e. K.", place, register court, register number |
| OHG, KG | Business name, registered office, register court, register number |
| GmbH, UG | Legal form, registered office, register court, register number, all managing directors, chair of the supervisory board if any |
| AG | Legal form, registered office, register court, register number, all board members, chair of the supervisory board |

Is your business not in the commercial register? This is the case for many freelancers and small traders, for example. Then these rules usually do not apply to you.

If an OHG or KG has no natural person as a fully liable partner, further details apply. One example is the GmbH & Co. KG. Read § 125 (1) sentence 2 HGB or ask your advisor.

#### How to do it in digitalrechnung.jetzt

In the "Legal details" section, fill in what applies to you:

- "Legal form", for example "GmbH",
- "Registered office", for example "Düsseldorf",
- "Register court", for example "Amtsgericht Düsseldorf",
- "Register number", for example "HRB 12345",
- "Managing directors / board",
- "Chair of the supervisory board".

These details appear in the footer only when "Structured" is chosen there. This is how you set it:

1. Switch to "Logo & look".
2. In the "Texts" section, choose "Structured" for "Footer".
3. The app then sets contact, legal, bank and tax details in columns.

With "Free text" you write the footer yourself in the "Footer text" field. Then the app does not print the fields under "Legal details". In that case, write the required details into the text yourself.

Important: the app does not check which details are required for your legal form. It only prints what you enter.

#### Example

Muster Bau GmbH enters: legal form "GmbH", registered office "Düsseldorf", register court "Amtsgericht Düsseldorf", register number "HRB 12345", managing directors "Anna Muster, Ben Beispiel". It has no supervisory board. It chooses "Structured". The middle column of the footer now shows all details.

#### When to ask an advisor

Ask your tax advisor or a lawyer if you have a GmbH & Co. KG, a registered civil-law partnership (eGbR) or a foreign legal form. Also ask if you are not sure whether you must be in the commercial register.

## Bank details and QR code {#bank-details}

#### In short

Enter your bank details. The app prints them on every invoice. It adds a QR code for the transfer with a banking app.

#### What the law says

The German VAT Act does not require bank details on the invoice. For e-invoices to federal bodies, however, they are required:

> „(1) Die elektronische Rechnung hat neben den umsatzsteuerrechtlichen Rechnungsbestandteilen mindestens folgende Angaben zu enthalten:
>
> […]
> - 2\. die Bankverbindungsdaten,
>
> […]“
>
> <cite>[§ 5 Abs. 1 ERechV](https://www.gesetze-im-internet.de/erechv/__5.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) In addition to the invoice details required by VAT law, the electronic invoice must contain at least the following details: […] 2. the bank details, […]"

#### What this means for you

The IBAN is your international account number. In Germany it starts with "DE" and has 22 characters. The BIC is the code of your bank. For transfers in euros it is mostly no longer needed.

With bank details your customer pays faster and with fewer mistakes. The QR code helps even more. It is also called "GiroCode" or "EPC QR code". Your customer scans it with their banking app. Name, IBAN, amount and invoice number are then already filled in.

#### How to do it in digitalrechnung.jetzt

In the "Bank details" section, fill in "Bank", "IBAN" and "BIC". This section exists for invoices.

The app checks the IBAN with its check digits. If it is wrong, it shows "IBAN is invalid". With the e-invoice switched on, an IBAN is required. While the example IBAN is still filled in, the app warns you.

At the bottom of the invoice there is a payment block. It shows account holder, bank, IBAN, BIC and reference. The account holder is the name from "Company". The reference is the invoice number. Next to it the app prints the QR code. It prints it only if the IBAN is valid.

With the "Structured" footer, the bank details also appear in the right column.

#### Example

You issue an invoice for €1,190.00 with the number 2026-007. Your customer scans the QR code. Their banking app then shows: your name, your IBAN, €1,190.00 and "2026-007". They only have to confirm.

## Payment term and default {#payment-terms}

#### In short

The payment term says by when your customer should pay. If they pay late, they are in default. Default starts at the latest 30 days after the due date and receipt of the invoice. For consumers this only applies with a notice on the invoice.

#### What the law says

> „(3) Der Schuldner einer Entgeltforderung kommt spätestens in Verzug, wenn er nicht innerhalb von 30 Tagen nach Fälligkeit und Zugang einer Rechnung oder gleichwertigen Zahlungsaufstellung leistet; dies gilt gegenüber einem Schuldner, der Verbraucher ist, nur, wenn auf diese Folgen in der Rechnung oder Zahlungsaufstellung besonders hingewiesen worden ist. […]“
>
> <cite>[§ 286 Abs. 3 Satz 1 BGB](https://www.gesetze-im-internet.de/bgb/__286.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(3) The debtor of a claim for payment is in default at the latest if they do not pay within 30 days after the due date and receipt of an invoice or equivalent statement of payment; towards a debtor who is a consumer, this applies only if the invoice or statement of payment specifically pointed out these consequences. […]"

> „(1) Eine Geldschuld ist während des Verzugs zu verzinsen. Der Verzugszinssatz beträgt für das Jahr fünf Prozentpunkte über dem Basiszinssatz.
>
> (2) Bei Rechtsgeschäften, an denen ein Verbraucher nicht beteiligt ist, beträgt der Zinssatz für Entgeltforderungen neun Prozentpunkte über dem Basiszinssatz.
>
> […]
>
> (5) Der Gläubiger einer Entgeltforderung hat bei Verzug des Schuldners, wenn dieser kein Verbraucher ist, außerdem einen Anspruch auf Zahlung einer Pauschale in Höhe von 40 Euro. […]“
>
> <cite>[§ 288 Abs. 1, 2 und 5 BGB](https://www.gesetze-im-internet.de/bgb/__288.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(1) A money debt bears interest during default. The default interest rate per year is five percentage points above the base rate. (2) For transactions in which no consumer is involved, the interest rate for claims for payment is nine percentage points above the base rate. […] (5) If the debtor is in default and is not a consumer, the creditor of a claim for payment is also entitled to a flat fee of 40 euros. […]"

#### What this means for you

The "due date" is the day from which your customer must pay. "Default" means: your customer pays late, and this has consequences.

In default you may charge interest. The "base rate" is an interest rate that the Bundesbank publishes twice a year. Surcharges are added to it:

- Consumers: 5 percentage points above the base rate.
- Business customers: 9 percentage points above the base rate. A flat fee of 40 euros is added.

A consumer is a private person who does not buy for their job or business. For them the 30-day rule only applies with a special notice on the invoice.

The payment term is a request to pay by a certain date. Whether the customer is already in default on that date depends on the case. If in doubt, a reminder helps.

#### How to do it in digitalrechnung.jetzt

You set the payment term in the "Details" area:

1. Open the "Payment term" section.
2. Enter the number of days in "Payment term (days)". The default is 14 days.
3. The app calculates the "Due date": invoice date plus days.

You can also change the "Due date" yourself. Then the button "Use payment term" appears. With it, the payment term in days applies again. The due date must not be before the invoice date.

The invoice then says, for example: "Please transfer the total amount of €1,190.00 within 14 days to the account listed below." Below it, "Due by:" shows the date. Without an IBAN, the part "to the account listed below" is left out. With 0 days it says "upon receipt". For the e-invoice the payment term must be at least 1 day.

The app does not print a notice under § 286 (3) BGB for consumers. If you want one, write it in the "Closing text". You find it under "Logo & look" in the "Texts" section.

#### Example

On 1 March 2026 you write an invoice for €1,190.00. The payment term is 14 days. The app prints "Due by: 15.03.2026".

Your customer is a private person. You add to the closing text: "If you do not pay within 30 days after the due date and receipt of this invoice, you will be in default." It is best to have this text checked.

#### When to ask an advisor

Ask a lawyer or your advisor before you charge default interest or the 40-euro flat fee. Also ask about the exact wording of the consumer notice.

## Logo {#sender-logo}

A logo is your company's sign. It appears at the top of every document.

This is how you upload it:

1. Switch to "Logo & look".
2. In the "Logo" section, click "Choose logo …".
3. Choose a file in PNG, JPG or SVG format. It may be at most 300 KB.

With "Remove" you delete the logo again. The logo is not stored with the issued documents. So a new logo also appears when you create an old PDF again.

## Signature {#sender-signature}

You can upload an image of your signature. The app prints it below the closing text.

1. Switch to "Logo & look".
2. In the "Signature" section, click "Choose signature …".
3. Choose PNG, JPG, SVG or PDF. The file may be at most 300 KB.

For a PDF the app takes the first page. It cuts off the empty margin automatically.

Important: this is only an image. It is not a digital signature. An invoice needs no signature.

## Design {#sender-design}

The design decides how your documents look. The positions of the fields stay the same. In every design the address field fits a window envelope.

You find the choice under "Logo & look" in the "Design" section at "Document design". There are three designs:

| Design | What it looks like |
| --- | --- |
| Classic | Ruled table, centered footer |
| Modern Minimal | Lots of white space, large number |
| Contrast | Color band, filled table header |

The app shows a small preview image for each design. The preview on the right immediately shows your document in the new design.

### Accent colour and font {#sender-accent-font}

The "Accent color" colours headings, lines and areas. Click the colour field and choose your colour. Ideally you take the colour from your logo.

At "Font" you choose the font for the document. You can choose: Liberation Sans, Carlito, Open Sans, Roboto, Lato, DejaVu Sans, Liberation Serif, Libertinus Serif, New Computer Modern and DejaVu Sans Mono. The default is Liberation Sans.

### Introduction, closing text and footer {#sender-texts}

In the "Texts" section you set fixed texts:

- "Introduction": appears above the table of items.
- "Closing text": appears at the end, after the payment block. The default is the German text "Vielen Dank für Ihren Auftrag." (Thank you for your order.)
- "Footer": "Free text" or "Structured". More under [Legal details and footer](topic:legal-details).

## Document language {#document-language}

#### In short

Your documents can be in German or English. The document language is independent of the language of the app.

#### What the law says

The German VAT Act does not prescribe a language for invoices. The tax office may, however, ask for a translation:

> „(2) Werden bei einer Finanzbehörde in einer fremden Sprache Anträge gestellt oder Eingaben, Belege, Urkunden oder sonstige Dokumente vorgelegt, kann die Finanzbehörde verlangen, dass unverzüglich eine Übersetzung vorgelegt wird. […]“
>
> <cite>[§ 87 Abs. 2 Satz 1 AO](https://www.gesetze-im-internet.de/ao_1977/__87.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "(2) If applications are made or submissions, receipts, certificates or other documents are presented to a tax authority in a foreign language, the tax authority may demand that a translation be presented without delay. […]"

#### What this means for you

You may write an invoice in English. This is useful for customers abroad. If the tax office asks, you may have to provide a translation.

#### How to do it in digitalrechnung.jetzt

The choice is called "Document language / Dokumentsprache". It is under "Logo & look" in the "Design" section. You choose "German" or "English".

The document language changes all fixed words in the PDF. Examples are "Invoice", "Qty" and "Total amount". It does not change your own texts. You translate the introduction, the closing text and the items yourself.

One exception are the VAT notes. An example is "VAT exempt under § 4 UStG". If you have not changed these notes, the app switches them to the new language. Your own notes stay as you wrote them. More under [VAT scheme](topic:vat-scheme).

You set the language of the app itself under "More" at "Language". So you can use the app in English and write a German invoice.

#### Example

You work for a company in Ireland. You choose "English". Your PDF now shows "Invoice", "Qty" and "Total amount". You write your items in English yourself, for example "Logo design".

#### When to ask an advisor

Ask your tax advisor if you need invoices in a language other than German or English.
