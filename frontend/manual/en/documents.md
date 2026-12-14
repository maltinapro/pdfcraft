---
title: Other documents and the Documents list
description: Create offers, order confirmations, delivery notes and letters, use follow-up documents and templates, and work with the Documents list.
slug: documents
counterpart: belege
order: 7
updated: 2026-12-14
legal: true
---

Besides invoices, digitalrechnung.jetzt creates other documents. This chapter explains them. It also shows how to turn one document into the next and how to use the Documents list.

## The other document types {#documents-types}

On the home page you choose the document type under "What would you like to create?". Each document type has its own draft. So you can work on an offer and an invoice at the same time.

The editor works the same way for all document types: "Sender & look", "Recipient", "Details" and "Items". Your company details, your logo and your design apply to all documents. You enter them only once.

The app suggests a number for every document type that has a number. For offers, order confirmations and delivery notes it consists of a prefix, the year and a running number, for example AN-2026-001. After every finished PDF the app counts the number up.

### Offer {#documents-offer}

With an offer you tell a customer your prices before they order. The offer contains items with prices and VAT, just like an invoice.

Under "Details" you find:

- "Offer number" (suggestion: AN-2026-001)
- "Offer date"
- "Your enquiry (optional)": for example the date or reference of your customer's enquiry
- "Valid until": until when your offer applies (see [Validity of an offer](topic:offer-validity))
- "Introduction": the text above the items

You find the "Closing text" below the items in the "Items" step under "Texts".

### Order confirmation {#documents-order}

With an order confirmation you confirm an order from your customer. It contains items with prices and VAT.

Under "Details" you find:

- "Order number" (suggestion: AB-2026-001)
- "Date"
- "Your order / offer (optional)": for example your customer's order number or your offer number
- "Expected delivery": when you expect to deliver (see [Delivery dates](topic:delivery-date))
- "Introduction"

### Delivery note {#documents-delivery-note}

A delivery note goes with a delivery. It shows only quantities, no prices. At the bottom of the delivery note there is a line for the recipient's signature.

Under "Details" you find:

- "Delivery note number" (suggestion: LS-2026-001)
- "Issue date"
- "Your order (optional)"
- "Delivery date"
- "Introduction"

In the "Items" step you only enter description, quantity and unit.

### Letter {#documents-letter}

A letter is a business letter with your letterhead, the address field, a subject and free text. The page follows the German standard DIN 5008. The address field fits a window envelope.

A letter has no number and no items. Under "Details" you find "Date" and "Your reference (optional)". Here the fourth step is called "Text". There you enter "Subject", "Text" and "Closing phrase".

You can also add a postage stamp to a letter. The chapter [Postage stamp](chapter:postage) explains how.

## Validity of an offer {#offer-validity}

#### In short

An offer usually binds you. With "Valid until" you set until when your customer can accept it. If you do not want to be bound, say so clearly in the offer.

#### What the law says

> „Wer einem anderen die Schließung eines Vertrags anträgt, ist an den Antrag gebunden, es sei denn, dass er die Gebundenheit ausgeschlossen hat.“
>
> <cite>[§ 145 BGB](https://www.gesetze-im-internet.de/bgb/__145.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "Whoever offers to another to enter into a contract is bound by the offer, unless they have excluded being bound."

> „Hat der Antragende für die Annahme des Antrags eine Frist bestimmt, so kann die Annahme nur innerhalb der Frist erfolgen.“
>
> <cite>[§ 148 BGB](https://www.gesetze-im-internet.de/bgb/__148.html), retrieved 14 Dec 2026</cite>

*Unofficial translation:* "If the offeror has set a period for accepting the offer, it can only be accepted within that period."

#### What this means for you

The law calls an offer an "Antrag". If you send a specific customer an offer with a service and a price, this is usually such an offer in the legal sense. If the customer says "yes", the contract is made. You then have to deliver at that price.

With a date under "Valid until" you set a deadline. The customer can only accept until that day. After that you are no longer bound.

If you set no date, your offer does not apply forever. It applies as long as you can normally expect an answer (§ 147 BGB). But how long that is is often unclear. A fixed date makes it clear.

If you do not want to be bound at all, write that in the offer. Common German words are „freibleibend“ or „unverbindlich“ (non-binding). Then your customer's order is the offer in the legal sense. You can accept or decline it, for example with an order confirmation.

#### How to do it in digitalrechnung.jetzt

1. On the home page, open "Offer".
2. In the "Details" step, enter the last valid day under "Valid until". The date then appears in the header of the offer.
3. If the offer should be non-binding, write that in the "Introduction" ("Details" step) or in the "Closing text" ("Items" step, under "Texts"). For example: "This offer is non-binding."

The app does not check the date. Make sure yourself that "Valid until" is after the offer date.

#### Example

On 2 March 2026 you send offer AN-2026-001. It lists 10 hours at €80.00 net each. That is €800.00 net plus €152.00 VAT (19 %), €952.00 in total. "Valid until" says 31 March 2026.

- Your customer accepts on 20 March. The contract is made. You have to work the 10 hours at this price.
- Your customer only replies on 10 April. The deadline has passed. You are no longer bound to the price. You can send a new offer.

#### When to ask an advisor

Ask a legal advisor if large amounts are involved, if your customer sends their own terms, or if it is unclear whether a contract has been made.

## Delivery dates {#delivery-date}

Two document types have a field for the delivery:

| Document type | Field | Meaning |
| --- | --- | --- |
| Order confirmation | "Expected delivery" | When you expect to deliver |
| Delivery note | "Delivery date" | When you delivered |

Both fields are optional. On the order confirmation the line "Expected delivery" only appears if you enter a date. A delivery note always shows a delivery date. If you leave the field empty, the app prints the issue date.

Important for the invoice later: an invoice needs its own service date. The delivery date of the delivery note is not copied into the invoice. Enter it in the invoice yourself. The section [Service date](topic:service-date) explains this.

Example: on 15 April 2026 you deliver four shelves. In delivery note LS-2026-004 you enter 15/04/2026 under "Delivery date". In the invoice for it you also enter 15/04/2026 as the service date.

## Follow-up documents: turning one document into the next {#documents-follow-ups}

Often one document follows another: first the offer, then the order confirmation, then delivery note and invoice. You do not have to type everything in again.

To do this, open the finished document in the Documents list. In the menu and on the document's page you find these actions:

| Finished document | Action |
| --- | --- |
| Offer | "Order confirmation from this offer", "Invoice from this offer" |
| Order confirmation | "Delivery note from this order confirmation", "Invoice from this order confirmation" |
| Delivery note | "Invoice from this delivery note" |
| Invoice | "Issue credit note" |

Right after you download a PDF, the editor shows the same actions.

This is what happens with a follow-up document:

- The app opens the draft of the new document type.
- It copies the recipient and the items. It replaces the recipient and items that were in the draft before.
- For order confirmations and delivery notes it enters the number of the source document as the reference. For example, offer AN-2026-001 becomes an order confirmation with "Your order / offer: AN-2026-001" in the header.
- It does not copy the number and date. The draft keeps the number it suggests.

Check all details afterwards. A delivery note has no prices. So if you turn a delivery note into an invoice, check the prices and the VAT of every item.

"Issue credit note" creates a credit note for an invoice. The chapter [Corrections](chapter:corrections) explains this.

## Use as template {#documents-templates}

Do you often write similar documents? Then use a finished document as a template. This works well, for example, for a monthly invoice to the same customer.

How to do it:

1. Open "Documents".
2. Open the menu of the document you want. Or tap the document.
3. Choose "Use as template".

The app opens the editor with a new draft of the same document type.

The app copies:

- the recipient
- the items
- the texts: introduction, closing text, and for letters the subject and text

The app sets anew:

- Number: the next free number. The app looks for the highest number already issued for this document type with the same prefix and adds one.
- Date: today.
- Service date, due date, reference, "Valid until", delivery date and reason for cancellation are empty. Enter them again.

The app takes your company details and your design from the current settings, not from the old document. It never copies a postage stamp of the old document. A stamp is valid for one letter only.

A message appears at the bottom, for example: "Template from Invoice 2026-007 loaded – new number 2026-012, today's date." With "Undo" you get your previous draft back. The message stays for about 10 seconds.

You cannot use credit notes as a template.

## The Documents list {#documents-list}

Every PDF you download with "Create PDF" is listed by the app under "Documents". For every document the list shows the type and number, the recipient, the date and the gross amount.

Small labels in the row show the status:

- "Cancelled": credit notes for this invoice cover the whole amount.
- "Credit note issued": there is a credit note for this invoice, but only for part of the amount.
- "with postage stamp": the document has a postage stamp.

### Search and filter {#documents-search}

At the top there is a search field: "Search number, customer or type …". Below it there are filters, for example for one document type, "This month", "This year" or "Cancelled". If the app finds nothing, "Reset filters" helps.

### Opening a document {#documents-detail}

Tap a row. The document's page shows:

- "Document": type, number, date, recipient, gross, "Issued on" and design
- "Postage stamp": only if the document has one
- "Actions": for example "Use as template", "Create PDF again" and the follow-up documents
- a preview of the PDF

"Back to Documents" takes you back to the list.

### Create PDF again {#documents-create-again}

Did you lose a PDF? With "Create PDF again" the app downloads it once more. For this the app uses the company details and the design from the day of issue. It takes the logo and the signature from the current settings. If the document has a postage stamp, the app prints it again.

### Several documents as a ZIP {#documents-zip}

Tap "Select". Then tap the documents you want. On a phone you can also press and hold a row. With "ZIP" the app downloads all selected PDFs in one ZIP file. Select documents of only one document type for this.

### Removing from the list {#documents-remove}

With "Remove from list" you delete a document from the list. In selection mode, "Remove" does this for several documents. PDFs you already downloaded stay on your computer.

### Not an archive under the GoBD {#documents-not-an-archive}

The list is a working aid in your browser. It is not a legally compliant archive under the GoBD. The GoBD are the German tax authority's rules for bookkeeping on computers.

You must keep invoices and credit notes yourself in a way that cannot be changed, usually for 8 years. So also file the PDFs in your accounting or archive system. More in the section [Retention](topic:backup-retention).
